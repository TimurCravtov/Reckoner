//! The island: a small window at the top of the screen, above all others, with the music that plays and some apps.

use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, ipc::Response};

pub const LABEL: &str = "isle";

/// How much room the page last asked for, in its own units.
pub struct Room(Mutex<(f64, f64)>);

impl Default for Room {
    fn default() -> Self {
        Self(Mutex::new((160.0, 44.0)))
    }
}

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (width, height) = *app.state::<Room>().0.lock().unwrap();
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Reckoner island")
        .inner_size(width, height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // A click on it leaves the keyboard with the app that has it.
        .focusable(false)
        .focused(false)
        .build()?;
    place(&window, (width, height));
    Ok(())
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
}

/// Puts the window at the top, in the middle, of the main screen. Size and place change in one go, or it would jump.
fn place(window: &WebviewWindow, (width, height): (f64, f64)) {
    let Ok(Some(screen)) = window.primary_monitor() else { return };
    let scale = screen.scale_factor();
    let (width, height) = ((width * scale).round() as i32, (height * scale).round() as i32);
    let x = screen.position().x + (screen.size().width as i32 - width) / 2;
    let y = screen.position().y;
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_NOACTIVATE, SetWindowPos};
        // SAFETY: a plain call. If the window has just gone, it fails.
        let _ = unsafe { SetWindowPos(HWND(handle.0), Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE) };
    }
    #[cfg(not(windows))]
    {
        let _ = window.set_size(tauri::PhysicalSize::new(width, height));
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

/// The page is about to need this much room, or no longer needs more. What it does not draw on still takes clicks.
#[tauri::command(async)]
pub fn isle_room(app: AppHandle, room: tauri::State<'_, Room>, width: f64, height: f64) {
    let size = (width.clamp(20.0, 800.0), height.clamp(20.0, 800.0));
    *room.0.lock().unwrap() = size;
    if let Some(window) = app.get_webview_window(LABEL) {
        place(&window, size);
    }
}

#[derive(Serialize, Default)]
pub struct Music {
    title: String,
    artist: String,
    /// What Windows calls the app that plays it.
    app: String,
    playing: bool,
    /// Both in seconds. A length of 0: it has none, as with a radio.
    position: f64,
    length: f64,
    next: bool,
    previous: bool,
    seek: bool,
}

/// What plays now, if anything does. Also makes way for a film or a game that fills the screen.
#[tauri::command(async)]
pub fn isle_look(app: AppHandle) -> Option<Music> {
    #[cfg(windows)]
    {
        if let Some(window) = app.get_webview_window(LABEL) {
            media::make_way(&window);
        }
        media::now().ok()
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        None
    }
}

/// The cover of what plays now, as a picture file. Empty if there is none.
#[tauri::command(async)]
pub fn isle_cover() -> Response {
    #[cfg(windows)]
    let cover = media::cover().unwrap_or_default();
    #[cfg(not(windows))]
    let cover = Vec::new();
    Response::new(cover)
}

/// `what` is "toggle", "next", "previous" or "seek", which goes `to` that second.
#[tauri::command(async)]
pub fn isle_music(what: String, to: Option<f64>) {
    #[cfg(windows)]
    let _ = media::control(&what, to);
    #[cfg(not(windows))]
    let _ = (what, to);
}

#[cfg(windows)]
mod media {
    use std::time::{SystemTime, UNIX_EPOCH};

    use tauri::WebviewWindow;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Sessions,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
    use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow};
    use windows::core::Result;

    /// Windows counts time in steps of 100 nanoseconds, from 1601.
    const SECOND: f64 = 10_000_000.0;
    const FROM_1601_TO_1970: f64 = 11_644_473_600.0;

    /// The one Windows' own media keys go to.
    fn session() -> Result<Session> {
        Sessions::RequestAsync()?.join()?.GetCurrentSession()
    }

    pub fn now() -> Result<super::Music> {
        let session = session()?;
        let about = session.TryGetMediaPropertiesAsync()?.join()?;
        let state = session.GetPlaybackInfo()?;
        let controls = state.Controls()?;
        let time = session.GetTimelineProperties()?;
        let playing = state.PlaybackStatus()? == Status::Playing;
        let length = (time.EndTime()?.Duration - time.StartTime()?.Duration) as f64 / SECOND;
        let mut position = time.Position()?.Duration as f64 / SECOND;
        // Apps say where they are now and then, not all the time.
        let said = time.LastUpdatedTime()?.UniversalTime as f64 / SECOND - FROM_1601_TO_1970;
        if playing && said > 0.0 {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(said, |t| t.as_secs_f64());
            position += (now - said).max(0.0);
        }
        Ok(super::Music {
            title: about.Title()?.to_string(),
            artist: about.Artist()?.to_string(),
            app: session.SourceAppUserModelId()?.to_string(),
            playing,
            position: position.clamp(0.0, length.max(0.0)),
            length: length.max(0.0),
            next: controls.IsNextEnabled()?,
            previous: controls.IsPreviousEnabled()?,
            seek: controls.IsPlaybackPositionEnabled()?,
        })
    }

    pub fn cover() -> Result<Vec<u8>> {
        const MOST: u64 = 8 * 1024 * 1024;
        let stream = session()?.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?.OpenReadAsync()?.join()?;
        let size = stream.Size()?.min(MOST) as u32;
        let read = stream.ReadAsync(&Buffer::Create(size)?, size, InputStreamOptions::None)?.join()?;
        let mut bytes = vec![0; read.Length()? as usize];
        DataReader::FromBuffer(&read)?.ReadBytes(&mut bytes)?;
        Ok(bytes)
    }

    pub fn control(what: &str, to: Option<f64>) -> Result<()> {
        let session = session()?;
        match what {
            "toggle" => session.TryTogglePlayPauseAsync()?.join()?,
            "next" => session.TrySkipNextAsync()?.join()?,
            "previous" => session.TrySkipPreviousAsync()?.join()?,
            "seek" => {
                let start = session.GetTimelineProperties()?.StartTime()?.Duration;
                session.TryChangePlaybackPositionAsync(start + (to.unwrap_or(0.0).max(0.0) * SECOND) as i64)?.join()?
            }
            _ => false,
        };
        Ok(())
    }

    pub fn make_way(window: &WebviewWindow) {
        let Ok(handle) = window.hwnd() else { return };
        let handle = HWND(handle.0);
        // SAFETY: plain calls. If the window has just gone, they do nothing.
        unsafe {
            let filled = SHQueryUserNotificationState().is_ok_and(|s| [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&s));
            if filled == IsWindowVisible(handle).as_bool() {
                let _ = ShowWindow(handle, if filled { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
        }
    }
}

#[derive(Serialize)]
pub struct Shortcut {
    name: String,
    path: String,
}

#[derive(Serialize)]
pub struct Shortcuts {
    /// What is pinned to the taskbar: what the island starts with.
    pinned: Vec<Shortcut>,
    /// All of the start menu.
    all: Vec<Shortcut>,
}

fn shortcuts(dir: &Path, found: &mut Vec<Shortcut>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            shortcuts(&path, found);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            if !name.to_lowercase().contains("uninstall") {
                found.push(Shortcut { name, path: path.to_string_lossy().into_owned() });
            }
        }
    }
}

#[tauri::command(async)]
pub fn isle_apps(app: AppHandle) -> Shortcuts {
    let (mut pinned, mut all) = (Vec::new(), Vec::new());
    if let Ok(own) = app.path().data_dir() {
        shortcuts(&own.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"), &mut pinned);
        shortcuts(&own.join(r"Microsoft\Windows\Start Menu\Programs"), &mut all);
    }
    if let Some(shared) = std::env::var_os("ProgramData") {
        shortcuts(&Path::new(&shared).join(r"Microsoft\Windows\Start Menu\Programs"), &mut all);
    }
    all.sort_by_cached_key(|s| s.name.to_lowercase());
    all.dedup_by_key(|s| s.name.to_lowercase());
    Shortcuts { pinned, all }
}

/// Opens Reckoner's own window.
#[tauri::command]
pub fn isle_reckoner(app: AppHandle) {
    crate::ready::show(&app);
}

/// Hides the island for good. The tray brings it back.
#[tauri::command]
pub fn isle_off(app: AppHandle) {
    crate::ready::turn_isle(&app, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shortcuts_in_folders_but_none_that_uninstall() {
        let dir = std::env::temp_dir().join(format!("reckoner-isle-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Tools")).unwrap();
        for name in ["Music.lnk", "Tools/Editor.LNK", "Tools/Uninstall Editor.lnk", "readme.txt"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        let mut found = Vec::new();
        shortcuts(&dir, &mut found);
        std::fs::remove_dir_all(&dir).unwrap();
        let mut names: Vec<_> = found.into_iter().map(|s| s.name).collect();
        names.sort();
        assert_eq!(names, ["Editor", "Music"]);
    }
}
