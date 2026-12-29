//! Word, PowerPoint and Excel files in the preview, drawn by those apps themselves. They bring previewers for Explorer,
//! which draw into a window that they are given: here one that lies over the page, where the page has left room for it.

use serde::Deserialize;

/// Where the page has room, in pixels of the screen, from the corner of the window.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Spot {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

/// Shows the file until it is closed or another one is shown. Each has a higher number than those before it. False if
/// something newer came first. `back` is the colour around it: red, green, blue.
#[tauri::command]
pub async fn office_show(window: tauri::WebviewWindow, id: u64, path: String, spot: Option<Spot>, back: [u8; 3]) -> Result<bool, String> {
    #[cfg(windows)]
    {
        let parent = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
        let answer = windows_side::show(id, path, parent, spot, back);
        let done = tauri::async_runtime::spawn_blocking(move || answer.recv()).await.map_err(|e| e.to_string())?;
        // Nobody answers for one that was given up.
        let Ok(done) = done else { return Ok(false) };
        if done? {
            let _ = window.set_focus();
        }
        Ok(true)
    }
    #[cfg(not(windows))]
    Err(format!("Cannot show {path} here ({id}, {spot:?}, {back:?}, {}).", window.label()))
}

/// Moves it, or hides it while there is no room.
#[tauri::command]
pub fn office_place(id: u64, spot: Option<Spot>) {
    #[cfg(windows)]
    windows_side::place(id, spot);
    #[cfg(not(windows))]
    let _ = (id, spot);
}

#[tauri::command]
pub fn office_close(id: u64) {
    #[cfg(windows)]
    windows_side::close(id);
    #[cfg(not(windows))]
    let _ = id;
}

/// Before Reckoner quits, so that no app is left with a file that nobody looks at.
#[cfg(desktop)]
pub fn stop() {
    #[cfg(windows)]
    windows_side::stop();
}

#[cfg(windows)]
mod windows_side {
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::{Mutex, MutexGuard, Once, OnceLock};
    use std::time::{Duration, Instant};

    use windows::core::{w, Interface, GUID, HSTRING, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::System::Com::{CLSIDFromString, CoCreateInstance, CoInitializeEx, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, STGM_READ, STGM_SHARE_DENY_NONE};
    use windows::Win32::System::Threading::{CreateEventW, SetEvent};
    use windows::Win32::UI::Shell::PropertiesSystem::{IInitializeWithFile, IInitializeWithStream};
    use windows::Win32::UI::Shell::{AssocQueryStringW, IPreviewHandler, IPreviewHandlerVisuals, SHCreateStreamOnFileEx, ASSOCF_NONE, ASSOCSTR_SHELLEXTENSION};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, IsChild, IsWindow,
        MsgWaitForMultipleObjects, PeekMessageW, RegisterClassW, SetWindowPos, ShowWindow, TranslateMessage, GUITHREADINFO, HWND_TOP, MSG, PM_REMOVE,
        QS_ALLINPUT, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_NOPARENTNOTIFY,
    };

    use super::Spot;

    /// Whether the previewer took the keyboard, or why there is none.
    type Answer = Result<bool, String>;

    struct Want {
        id: u64,
        path: String,
        parent: isize,
        spot: Option<Spot>,
        back: [u8; 3],
        /// Until it is begun.
        answer: Option<Sender<Answer>>,
    }

    /// What the page wants to see. The thread with the previewers keeps to it.
    #[derive(Default)]
    pub struct Desk {
        want: Option<Want>,
        /// All up to this number are done with. A command may come in after the one that was called later.
        closed: u64,
    }

    impl Desk {
        fn show(&mut self, want: Want) {
            if want.id > self.closed && self.want.as_ref().is_none_or(|w| w.id < want.id) {
                self.want = Some(want);
            }
        }

        fn place(&mut self, id: u64, spot: Option<Spot>) {
            if let Some(want) = self.want.as_mut().filter(|w| w.id == id) {
                want.spot = spot;
            }
        }

        fn close(&mut self, id: u64) {
            self.closed = self.closed.max(id);
            self.want.take_if(|w| w.id <= id);
        }
    }

    static DESK: Mutex<Desk> = Mutex::new(Desk { want: None, closed: 0 });
    /// Rung when something on the desk has changed.
    static BELL: OnceLock<isize> = OnceLock::new();
    /// Whether anything is shown, for the one who waits for the end.
    static SHOWN: Mutex<bool> = Mutex::new(false);

    fn desk() -> MutexGuard<'static, Desk> {
        DESK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ring() {
        static START: Once = Once::new();
        START.call_once(|| {
            if let Ok(bell) = unsafe { CreateEventW(None, false, false, None) } {
                let _ = BELL.set(bell.0 as isize);
                std::thread::spawn(move || unsafe { work(*BELL.get().unwrap()) });
            }
        });
        if let Some(bell) = BELL.get() {
            let _ = unsafe { SetEvent(HANDLE(*bell as _)) };
        }
    }

    pub fn show(id: u64, path: String, parent: isize, spot: Option<Spot>, back: [u8; 3]) -> Receiver<Answer> {
        let (answer, done) = channel();
        desk().show(Want { id, path, parent, spot, back, answer: Some(answer) });
        ring();
        done
    }

    pub fn place(id: u64, spot: Option<Spot>) {
        desk().place(id, spot);
        ring();
    }

    pub fn close(id: u64) {
        desk().close(id);
        ring();
    }

    pub fn stop() {
        if BELL.get().is_none() {
            return;
        }
        close(u64::MAX);
        let start = Instant::now();
        while *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) && start.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The previewers' own thread: an app that takes its time does not hold up Reckoner.
    unsafe fn work(bell: isize) {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut shown: Option<Shown> = None;
        loop {
            // The desk is free again before anything slow.
            let (id, begin, spot) = {
                let mut desk = desk();
                match desk.want.as_mut() {
                    Some(want) => {
                        let begin = want.answer.take().map(|answer| (answer, want.path.clone(), want.parent, want.back));
                        (Some(want.id), begin, want.spot)
                    }
                    None => (None, None, None),
                }
            };
            // The window over it may have been closed, and the one in it went along.
            if shown.as_ref().is_some_and(|s| Some(s.id) != id || !IsWindow(Some(s.host)).as_bool()) {
                shown = None;
            }
            if let Some((answer, path, parent, back)) = begin {
                *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = true;
                let done = Shown::new(id.unwrap(), Path::new(&path), HWND(parent as _), spot, back).map(|new| {
                    let took = new.has_keyboard();
                    shown = Some(new);
                    took
                });
                let _ = answer.send(done);
                // It may have been moved or closed in the meantime.
                continue;
            }
            if let Some(shown) = &mut shown {
                shown.place(spot);
            }
            *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = shown.is_some();
            MsgWaitForMultipleObjects(Some(&[HANDLE(bell as _)]), false, if shown.is_some() { 1000 } else { u32::MAX }, QS_ALLINPUT);
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    /// A copy to look at. The app keeps its file open, and the real one could not be renamed or deleted meanwhile.
    struct Copy(PathBuf);

    impl Copy {
        fn new(id: u64, path: &Path) -> std::io::Result<Self> {
            let dir = std::env::temp_dir().join("reckoner").join(format!("preview-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&dir)?;
            let copy = Self(dir.join("preview").with_extension(path.extension().unwrap_or_default()));
            // Also copies the mark of a file from the internet, which the apps are careful with.
            std::fs::copy(path, &copy.0)?;
            // One that is read only could not be deleted.
            let mut rights = std::fs::metadata(&copy.0)?.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            rights.set_readonly(false);
            std::fs::set_permissions(&copy.0, rights)?;
            Ok(copy)
        }
    }

    impl Drop for Copy {
        fn drop(&mut self) {
            // The app may need a moment to let go of it. What is left after all goes with the other old copies.
            let dir = self.0.parent().unwrap().to_owned();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if std::fs::remove_dir_all(&dir).is_ok() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
            });
        }
    }

    struct Shown {
        id: u64,
        handler: IPreviewHandler,
        host: HWND,
        spot: Option<Spot>,
        _copy: Copy,
    }

    unsafe extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        DefWindowProcW(window, message, w, l)
    }

    /// The previewer that an app has for files like this one.
    unsafe fn previewer(path: &Path) -> Option<GUID> {
        let ending = HSTRING::from(format!(".{}", path.extension()?.to_string_lossy()));
        let mut id = [0u16; 64];
        let mut length = id.len() as u32;
        // The kind of extension that previewers are.
        let kind = w!("{8895b1c6-b41f-4c1c-a562-0d564250836f}");
        AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_SHELLEXTENSION, &ending, kind, Some(PWSTR(id.as_mut_ptr())), &mut length).ok().ok()?;
        CLSIDFromString(PCWSTR(id.as_ptr())).ok()
    }

    /// Whether Windows has marked it as coming from the internet.
    fn from_internet(path: &Path) -> bool {
        let mut mark = path.as_os_str().to_owned();
        mark.push(":Zone.Identifier");
        std::fs::read(mark).is_ok_and(|mark| {
            let mark = String::from_utf8_lossy(&mark);
            mark.lines().any(|line| matches!(line.trim(), "ZoneId=3" | "ZoneId=4"))
        })
    }

    fn rect(spot: Option<Spot>) -> RECT {
        RECT { left: 0, top: 0, right: spot.map_or(400, |s| s.width.max(1)), bottom: spot.map_or(500, |s| s.height.max(1)) }
    }

    impl Shown {
        unsafe fn new(id: u64, path: &Path, parent: HWND, spot: Option<Spot>, back: [u8; 3]) -> Result<Self, String> {
            static CLASS: Once = Once::new();
            let class = w!("ReckonerPreview");
            CLASS.call_once(|| {
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(on_message), lpszClassName: class, ..Default::default() });
            });
            let previewer = previewer(path).ok_or("No app on this PC can show this file here. Microsoft Office can, if it is installed.")?;
            let copy = Copy::new(id, path).map_err(|e| format!("Cannot read the file: {e}"))?;
            let failed = |e: windows::core::Error| match from_internet(path) {
                true => "This file is from the internet, so Office will not show it here. If you trust it, right-click it, choose Properties and tick Unblock.".to_string(),
                false => format!("The app for this file could not show it: {}", e.message()),
            };
            let handler: IPreviewHandler = CoCreateInstance(&previewer, None, CLSCTX_LOCAL_SERVER).map_err(failed)?;
            let place = HSTRING::from(copy.0.as_path());
            if let Ok(with) = handler.cast::<IInitializeWithFile>() {
                with.Initialize(&place, STGM_READ.0).map_err(failed)?;
            } else {
                let stream = SHCreateStreamOnFileEx(&place, STGM_READ.0 | STGM_SHARE_DENY_NONE.0, 0, false, None).map_err(failed)?;
                handler.cast::<IInitializeWithStream>().and_then(|with| with.Initialize(&stream, STGM_READ.0)).map_err(failed)?;
            }
            let area = rect(spot);
            let style = WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS;
            let host = CreateWindowExW(WS_EX_NOPARENTNOTIFY, class, w!(""), style, 0, 0, area.right, area.bottom, Some(parent), None, None, None).map_err(failed)?;
            // From here on it is cleaned up whatever happens.
            let mut shown = Self { id, handler, host, spot: None, _copy: copy };
            if let Ok(visuals) = shown.handler.cast::<IPreviewHandlerVisuals>() {
                let _ = visuals.SetBackgroundColor(COLORREF(u32::from_le_bytes([back[0], back[1], back[2], 0])));
            }
            shown.handler.SetWindow(host, &area).map_err(failed)?;
            let _ = shown.handler.SetRect(&area);
            shown.handler.DoPreview().map_err(failed)?;
            shown.place(spot);
            Ok(shown)
        }

        unsafe fn place(&mut self, spot: Option<Spot>) {
            if self.spot == spot {
                return;
            }
            match spot {
                Some(Spot { x, y, width, height }) => {
                    let _ = SetWindowPos(self.host, Some(HWND_TOP), x, y, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    let _ = self.handler.SetRect(&rect(spot));
                }
                None => {
                    let _ = ShowWindow(self.host, SW_HIDE);
                }
            }
            self.spot = spot;
        }

        /// The arrow keys are for the list of files, but some previewers take the keyboard when they start.
        unsafe fn has_keyboard(&self) -> bool {
            let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
            GetGUIThreadInfo(front, &mut info).is_ok() && (info.hwndFocus == self.host || IsChild(self.host, info.hwndFocus).as_bool())
        }
    }

    impl Drop for Shown {
        fn drop(&mut self) {
            unsafe {
                let _ = self.handler.Unload();
                let _ = DestroyWindow(self.host);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClientRect, IsWindowVisible, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE};

        fn want(id: u64) -> (Want, Receiver<Answer>) {
            let (answer, done) = channel();
            (Want { id, path: String::new(), parent: 0, spot: None, back: [0; 3], answer: Some(answer) }, done)
        }

        #[test]
        fn the_newest_is_shown_in_whatever_order_they_come() {
            let mut desk = Desk::default();
            let ((two, _second), (one, first)) = (want(2), want(1));
            desk.show(two);
            desk.show(one);
            assert_eq!(desk.want.as_ref().unwrap().id, 2);
            // The other one hears that nothing comes.
            assert!(first.recv().is_err());
            desk.close(1);
            assert!(desk.want.is_some());
            desk.close(3);
            assert!(desk.want.is_none());
            // Closed before it came.
            desk.show(want(3).0);
            assert!(desk.want.is_none());
            desk.show(want(4).0);
            let spot = Some(Spot { x: 1, y: 2, width: 3, height: 4 });
            desk.place(3, None);
            desk.place(4, spot);
            assert_eq!(desk.want.unwrap().spot, spot);
        }

        #[test]
        fn a_file_from_the_internet_is_known() {
            let dir = std::env::temp_dir().join(format!("reckoner-office-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("a.docx");
            std::fs::write(&file, "x").unwrap();
            assert!(!from_internet(&file));
            std::fs::write(dir.join("a.docx:Zone.Identifier"), "[ZoneTransfer]\r\nZoneId=3\r\n").unwrap();
            assert!(from_internet(&file));
            // The copy is one too, and goes away by itself.
            let copy = Copy::new(1, &file).unwrap();
            let place = copy.0.clone();
            assert!(from_internet(&place));
            drop(copy);
            std::thread::sleep(Duration::from_millis(200));
            assert!(!place.exists());
            std::fs::remove_dir_all(&dir).unwrap();
        }

        unsafe extern "system" fn count(window: HWND, seen: LPARAM) -> windows::core::BOOL {
            if IsWindowVisible(window).as_bool() {
                let mut area = RECT::default();
                let _ = GetClientRect(window, &mut area);
                (*(seen.0 as *mut Vec<(i32, i32)>)).push((area.right, area.bottom));
            }
            true.into()
        }

        /// Needs Office, and RECKONER_OFFICE, a folder made for this, with letter.docx, slides.pptx, sheet.xlsx and
        /// net.docx, which is marked as from the internet.
        #[test]
        #[ignore]
        fn office_draws_its_files() {
            let folder = PathBuf::from(std::env::var("RECKONER_OFFICE").unwrap());
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
                let quiet = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
                let parent = CreateWindowExW(quiet, w!("Static"), w!(""), WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN, -4000, 0, 900, 700, None, None, None, None).unwrap();
                let wait = |until: &mut dyn FnMut() -> bool| {
                    let start = Instant::now();
                    while !until() {
                        assert!(start.elapsed() < Duration::from_secs(25));
                        let mut message = MSG::default();
                        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                            DispatchMessageW(&message);
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                };
                let seen = || {
                    let mut seen: Vec<(i32, i32)> = Vec::new();
                    let _ = EnumChildWindows(Some(parent), Some(count), LPARAM(&mut seen as *mut _ as isize));
                    seen
                };
                let spot = |width| Some(Spot { x: 10, y: 20, width, height: 500 });
                for (i, name) in ["letter.docx", "slides.pptx", "sheet.xlsx", "letter.docx"].into_iter().enumerate() {
                    let (id, start) = (i as u64 + 1, Instant::now());
                    let file = folder.join(name);
                    let answer = show(id, file.to_string_lossy().into_owned(), parent.0 as isize, spot(400), [20; 3]);
                    let mut done = None;
                    wait(&mut || answer.try_recv().map(|a| done = Some(a)).is_ok());
                    println!("{name}: {done:?} after {:?}, {:?}", start.elapsed(), seen());
                    assert_eq!(done, Some(Ok(false)));
                    assert_eq!(seen()[0], (400, 500));
                    assert!(seen().len() > 1, "nothing in it");
                    // The file itself is free.
                    let other = folder.join(format!("moved-{name}"));
                    std::fs::rename(&file, &other).unwrap();
                    std::fs::rename(&other, &file).unwrap();
                    place(id, spot(300));
                    wait(&mut || seen().first() == Some(&(300, 500)));
                    place(id, None);
                    wait(&mut || seen().is_empty());
                }
                let answer = show(9, folder.join("net.docx").to_string_lossy().into_owned(), parent.0 as isize, spot(400), [20; 3]);
                let mut done = None;
                wait(&mut || answer.try_recv().map(|a| done = Some(a)).is_ok());
                assert!(done.unwrap().unwrap_err().contains("internet"));
                assert!(seen().is_empty());
                // Its window goes while it is shown.
                let answer = show(10, folder.join("letter.docx").to_string_lossy().into_owned(), parent.0 as isize, spot(400), [20; 3]);
                wait(&mut || answer.try_recv().is_ok());
                DestroyWindow(parent).unwrap();
                wait(&mut || !*SHOWN.lock().unwrap());
                stop();
            }
        }
    }
}
