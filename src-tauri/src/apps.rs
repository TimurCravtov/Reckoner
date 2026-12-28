//! Which app opens a kind of file, and that app's icon.

use serde::Serialize;

#[derive(Serialize)]
pub struct App {
    name: String,
    /// A PNG.
    icon: Vec<u8>,
}

/// The app for files that end in `.{ending}`, if one is set.
#[tauri::command(async)]
pub fn default_app(ending: String) -> Option<App> {
    #[cfg(windows)]
    {
        // The shell wants a thread set up its own way, which those of Tauri may not be.
        std::thread::spawn(move || windows_shell::app(&ending)).join().ok().flatten()
    }
    #[cfg(not(windows))]
    {
        let _ = ending;
        None
    }
}

#[cfg(windows)]
mod windows_shell {
    use windows::core::{HSTRING, PWSTR};
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HBITMAP,
    };
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        AssocQueryStringW, IShellItemImageFactory, SHCreateItemFromParsingName, ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR, ASSOCSTR_APPID,
        ASSOCSTR_EXECUTABLE, ASSOCSTR_FRIENDLYAPPNAME, SIIGBF_ICONONLY,
    };

    /// Enough for a badge on a large icon.
    const SIDE: i32 = 64;

    pub fn app(ending: &str) -> Option<super::App> {
        // SAFETY: undone below, on the same thread, after everything made in between is gone.
        if unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_err() {
            return None;
        }
        let found = find(ending);
        unsafe { CoUninitialize() };
        found
    }

    fn find(ending: &str) -> Option<super::App> {
        let ending = HSTRING::from(format!(".{ending}"));
        let name = ask(&ending, ASSOCSTR_FRIENDLYAPPNAME)?;
        // Apps from the Store are known by an id; the others by their program.
        let icon = ask(&ending, ASSOCSTR_APPID)
            .and_then(|id| icon(&format!("shell:AppsFolder\\{id}")))
            .or_else(|| ask(&ending, ASSOCSTR_EXECUTABLE).filter(|path| std::path::Path::new(path).is_file()).and_then(|path| icon(&path)))?;
        Some(super::App { name, icon })
    }

    fn ask(ending: &HSTRING, what: ASSOCSTR) -> Option<String> {
        let mut text = [0u16; 1024];
        let mut len = text.len() as u32;
        // SAFETY: `text` is as long as `len` says.
        let ok = unsafe { AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, what, ending, None, Some(PWSTR(text.as_mut_ptr())), &mut len) };
        let end = text.iter().position(|c| *c == 0)?;
        (ok.is_ok() && end > 0).then(|| String::from_utf16_lossy(&text[..end]))
    }

    fn icon(item: &str) -> Option<Vec<u8>> {
        // SAFETY: plain calls; the picture is given back once it is read.
        unsafe {
            let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(item), None).ok()?;
            let bitmap = item.GetImage(SIZE { cx: SIDE, cy: SIDE }, SIIGBF_ICONONLY).ok()?;
            let png = png_of(bitmap);
            let _ = DeleteObject(bitmap.into());
            png
        }
    }

    fn png_of(bitmap: HBITMAP) -> Option<Vec<u8>> {
        let mut about = BITMAP::default();
        // SAFETY: `about` is what this fills for a bitmap, and has the size given.
        if unsafe { GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some((&raw mut about).cast())) } == 0 {
            return None;
        }
        let (width, height) = (about.bmWidth, about.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative: the top line first.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        // SAFETY: `pixels` has room for `height` lines of `width` pixels of 32 bits, as `info` says.
        let lines = unsafe {
            let screen = GetDC(None);
            let lines = GetDIBits(screen, bitmap, 0, height as u32, Some(pixels.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            ReleaseDC(None, screen);
            lines
        };
        if lines == 0 {
            return None;
        }
        super::to_rgba(&mut pixels);
        let mut png = Vec::new();
        let mut encoder = png::Encoder::new(&mut png, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(&pixels).ok()?;
        Some(png)
    }
}

/// From what Windows draws with (blue first, colours already dimmed by how see-through they are) to what a PNG holds.
#[cfg(any(windows, test))]
fn to_rgba(pixels: &mut [u8]) {
    // Old icons have no see-through part, and say so with zeros.
    let solid = pixels.chunks_exact(4).all(|p| p[3] == 0);
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
        if solid {
            p[3] = 255;
        } else if p[3] > 0 {
            let alpha = p[3] as u32;
            for colour in &mut p[..3] {
                *colour = (*colour as u32 * 255 / alpha).min(255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn colours_are_put_in_order_and_undimmed() {
        let mut pixels = [10, 20, 30, 255, 0, 64, 128, 128, 0, 0, 0, 0];
        super::to_rgba(&mut pixels);
        assert_eq!(pixels, [30, 20, 10, 255, 255, 127, 0, 128, 0, 0, 0, 0]);
        let mut old = [1, 2, 3, 0];
        super::to_rgba(&mut old);
        assert_eq!(old, [3, 2, 1, 255]);
    }

    #[test]
    fn an_app_comes_with_a_name_and_a_picture_and_nonsense_with_none() {
        if let Some(app) = super::default_app("txt".into()) {
            assert!(!app.name.is_empty() && app.icon.starts_with(b"\x89PNG"));
        }
        assert!(super::default_app("no-such-ending-reckoner".into()).is_none());
    }
}
