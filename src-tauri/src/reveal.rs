//! "Show in folder" in another app opens Explorer. If the person wants that, the file comes up here instead: a new
//! Explorer window is made invisible before it is shown, asked what it has selected, and closed. One that turns out to be
//! for something else is given back.

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

/// The file another app wants to show, until the page takes it.
#[derive(Default)]
pub struct Asked(Mutex<Option<String>>);

/// This file is there if it is turned on.
fn on_file(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("reveal-on"))
}

/// Whether to stay in the tray for it.
pub fn stays(app: &AppHandle) -> bool {
    cfg!(windows) && on_file(app).is_some_and(|file| file.exists())
}

pub fn set_up(app: &AppHandle) {
    if stays(app) {
        start(app);
    }
}

fn start(app: &AppHandle) {
    #[cfg(windows)]
    {
        use tauri::Emitter;
        let app = app.clone();
        windows_side::start(move |path| {
            *app.state::<Asked>().0.lock().unwrap() = Some(path);
            crate::ready::show(&app);
            // For a page that is there already. A new one asks by itself.
            let _ = app.emit_to("main", "reveal", ());
        });
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Leaves no window invisible.
pub fn stop() {
    #[cfg(windows)]
    windows_side::stop();
}

/// None where there is no Explorer.
#[tauri::command]
pub fn reveal_is_on(app: AppHandle) -> Option<bool> {
    cfg!(windows).then(|| stays(&app))
}

#[tauri::command(async)]
pub fn reveal_turn(app: AppHandle, on: bool) -> Result<(), String> {
    let file = on_file(&app).ok_or("There is no place to remember this.")?;
    let done = if on { file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&file, "")) } else { std::fs::remove_file(&file) };
    done.map_err(|e| format!("Cannot remember this: {e}"))?;
    if on {
        start(&app);
    } else {
        stop();
    }
    Ok(())
}

#[tauri::command]
pub fn reveal_take(app: AppHandle) -> Option<String> {
    app.state::<Asked>().0.lock().unwrap().take()
}

#[cfg(windows)]
mod windows_side {
    use std::cell::RefCell;
    use std::sync::{mpsc, Mutex};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use windows::core::{Interface, Result, BOOL, PWSTR};
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, WPARAM};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IServiceProvider, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId, INFINITE};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
    use windows::Win32::UI::Shell::{
        IFolderView, IPersistFolder2, IShellBrowser, IShellItemArray, IShellWindows, ITaskbarList, SHGetNameFromIDList, SID_STopLevelBrowser, ShellWindows, TaskbarList, SIGDN_FILESYSPATH,
        SVGIO_SELECTION,
    };
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// A new Explorer window, of which it is not known yet what it is for.
    #[derive(Clone, Copy)]
    struct Held {
        window: HWND,
        /// Whether it was made invisible.
        away: bool,
        since: Instant,
        /// When it first said which folder it shows.
        placed: Option<Instant>,
        /// When it was told to close.
        closing: Option<Instant>,
    }

    #[derive(Default)]
    struct State {
        /// The program that has the taskbar, the desktop and the folder windows.
        shell: u32,
        /// Whether what was last in front is Explorer's or this app's. A folder window opened then is
        /// likely the person's own, and is not kept from them meanwhile.
        own: bool,
        /// Every folder window seen so far.
        known: Vec<isize>,
        held: Vec<Held>,
    }

    thread_local!(static STATE: RefCell<State> = RefCell::default());

    static RUNNING: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);

    pub fn start(tell: impl Fn(String) + Send + 'static) {
        let mut running = RUNNING.lock().unwrap();
        if running.is_some() {
            return;
        }
        let (ready, wait) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            // SAFETY: COM is set up for this thread alone, and all that uses it is gone when `watch` ends.
            unsafe {
                if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() {
                    if let Err(e) = watch(&tell, &ready) {
                        eprintln!("Cannot watch for Explorer windows: {e}");
                    }
                    CoUninitialize();
                }
            }
        });
        // It fails if the thread ended early.
        if let Ok(id) = wait.recv() {
            *running = Some((id, thread));
        }
    }

    pub fn stop() {
        if let Some((id, thread)) = RUNNING.lock().unwrap().take() {
            // SAFETY: a plain call. The thread has a queue, as it said so itself.
            let _ = unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let _ = thread.join();
        }
    }

    fn is_folder_window(window: HWND) -> bool {
        let mut name = [0; 32];
        // SAFETY: the buffer is as long as it says.
        let length = unsafe { GetClassNameW(window, &mut name) } as usize;
        String::from_utf16_lossy(&name[..length]) == "CabinetWClass"
    }

    fn process_of(window: HWND) -> u32 {
        let mut process = 0;
        // SAFETY: a plain call. Of no window, it is 0.
        unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
        process
    }

    /// Neither on the screen, nor in the taskbar or Alt + Tab, which leave out tool windows.
    const AWAY: isize = (WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0) as isize;

    unsafe fn put_away(window: HWND) {
        SetWindowLongPtrW(window, GWL_EXSTYLE, GetWindowLongPtrW(window, GWL_EXSTYLE) | AWAY);
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 0, LWA_ALPHA);
    }

    unsafe fn give_back(window: HWND) {
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
        SetWindowLongPtrW(window, GWL_EXSTYLE, GetWindowLongPtrW(window, GWL_EXSTYLE) & !AWAY);
        // The taskbar does not look again by itself.
        let taskbar: Result<ITaskbarList> = CoCreateInstance(&TaskbarList, None, CLSCTX_ALL);
        if let (Ok(taskbar), true) = (taskbar, IsWindowVisible(window).as_bool()) {
            let _ = taskbar.HrInit().and_then(|()| taskbar.AddTab(window));
        }
    }

    /// Those there before are left alone, but for one made invisible by a Reckoner that then crashed.
    unsafe extern "system" fn meet(window: HWND, _: LPARAM) -> BOOL {
        if is_folder_window(window) {
            let mut alpha = 255;
            if GetLayeredWindowAttributes(window, None, Some(&mut alpha), None).is_ok() && alpha == 0 {
                give_back(window);
            }
            STATE.with_borrow_mut(|state| state.known.push(window.0 as isize));
        }
        true.into()
    }

    /// The desktop, the taskbar, a folder window, or Reckoner.
    fn is_own(window: HWND, shell: u32) -> bool {
        // SAFETY: a plain call.
        [0, shell, unsafe { GetCurrentProcessId() }].contains(&process_of(window)) || is_folder_window(window)
    }

    /// Something happened to a window. A new folder window comes to the front, or at least moves to its place, well before
    /// it is shown. It may belong to an Explorer of its own.
    unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, child: i32, _: u32, _: u32) {
        if object != OBJID_WINDOW.0 || child != 0 {
            return;
        }
        let id = window.0 as isize;
        if event == EVENT_OBJECT_DESTROY {
            // Its number may be given to another.
            STATE.with_borrow_mut(|state| state.known.retain(|known| *known != id));
            return;
        }
        let visible = IsWindowVisible(window).as_bool();
        if event == EVENT_SYSTEM_FOREGROUND && visible {
            STATE.with_borrow_mut(|state| state.own = is_own(window, state.shell));
        }
        if ![EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_CREATE, EVENT_OBJECT_SHOW, EVENT_OBJECT_LOCATIONCHANGE].contains(&event) || !is_folder_window(window) {
            return;
        }
        let away = STATE.with_borrow_mut(|state| {
            let new = !state.known.contains(&id);
            if new {
                state.known.push(id);
            }
            (new && !visible).then_some(!state.own)
        });
        let Some(away) = away else { return };
        if away {
            put_away(window);
        }
        STATE.with_borrow_mut(|state| state.held.push(Held { window, away, since: Instant::now(), placed: None, closing: None }));
    }

    #[derive(Debug, PartialEq)]
    pub enum Shows {
        NothingYet,
        /// Home, This PC and the like.
        NoFolder,
        /// With the first file selected.
        Folder(Option<String>),
    }

    unsafe fn text(name: PWSTR) -> Option<String> {
        let text = name.to_string().ok();
        CoTaskMemFree(Some(name.0.cast()));
        text
    }

    unsafe fn look(all: &IShellWindows, window: HWND) -> Shows {
        let one = |at: i32| -> Result<Option<Shows>> {
            let browser: IShellBrowser = all.Item(&VARIANT::from(at))?.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
            if GetAncestor(browser.GetWindow()?, GA_ROOT) != window {
                return Ok(None);
            }
            let view: IFolderView = browser.QueryActiveShellView()?.cast()?;
            let folder = view.GetFolder::<IPersistFolder2>()?.GetCurFolder()?;
            let name = SHGetNameFromIDList(folder, SIGDN_FILESYSPATH);
            CoTaskMemFree(Some(folder.cast()));
            let Ok(name) = name else { return Ok(Some(Shows::NoFolder)) };
            let _ = text(name);
            // It fails while nothing is selected.
            let file = view.Items::<IShellItemArray>(SVGIO_SELECTION).and_then(|all| all.GetItemAt(0)).and_then(|item| item.GetDisplayName(SIGDN_FILESYSPATH));
            Ok(Some(Shows::Folder(file.ok().and_then(|name| text(name)))))
        };
        (0..all.Count().unwrap_or(0)).find_map(|at| one(at).ok().flatten()).unwrap_or(Shows::NothingYet)
    }

    #[derive(Debug, PartialEq)]
    pub enum Next {
        Wait,
        GiveBack,
        Take(String),
    }

    /// A file is selected about half a second after the folder is there. Whatever happens, no window stays away for long.
    pub fn decide(shows: Shows, held: Duration, placed: Option<Duration>) -> Next {
        match shows {
            Shows::Folder(Some(file)) => Next::Take(file),
            Shows::NoFolder => Next::GiveBack,
            _ if held > Duration::from_millis(2000) || placed.is_some_and(|time| time > Duration::from_millis(800)) => Next::GiveBack,
            _ => Next::Wait,
        }
    }

    /// What becomes of a new window now. None: it is left alone from here on.
    unsafe fn go_on(all: &IShellWindows, mut held: Held, tell: &impl Fn(String)) -> Option<Held> {
        if !IsWindow(Some(held.window)).as_bool() {
            return None;
        }
        if let Some(asked) = held.closing {
            if asked.elapsed() < Duration::from_secs(2) {
                return Some(held);
            }
            give_back(held.window);
            return None;
        }
        let shows = look(all, held.window);
        if matches!(shows, Shows::Folder(_)) {
            held.placed.get_or_insert_with(Instant::now);
        }
        match decide(shows, held.since.elapsed(), held.placed.map(|at| at.elapsed())) {
            Next::Wait => Some(held),
            Next::GiveBack => {
                if held.away {
                    give_back(held.window);
                }
                None
            }
            Next::Take(file) => {
                tell(file);
                if !held.away {
                    put_away(held.window);
                    held.away = true;
                }
                let _ = PostMessageW(Some(held.window), WM_CLOSE, WPARAM(0), LPARAM(0));
                held.closing = Some(Instant::now());
                Some(held)
            }
        }
    }

    /// All that happens to the windows of one program. Of every program it would be too much: the pointer counts as well.
    unsafe fn listen(shell: u32) -> HWINEVENTHOOK {
        SetWinEventHook(EVENT_OBJECT_CREATE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(heard), shell, 0, WINEVENT_OUTOFCONTEXT)
    }

    unsafe fn watch(tell: &impl Fn(String), ready: &mpsc::Sender<u32>) -> Result<()> {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut shell = process_of(GetShellWindow());
        STATE.set(State { shell, own: is_own(GetForegroundWindow(), shell), ..State::default() });
        let _ = EnumWindows(Some(meet), LPARAM(0));
        let mut hook = listen(shell);
        let fronts = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT);
        // Explorer may be started anew, and is another program then.
        let timer = SetTimer(None, 0, 5000, None);
        // Asking for messages also makes the queue that `stop` needs.
        let mut message = MSG::default();
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        let _ = ready.send(GetCurrentThreadId());
        loop {
            let waiting = STATE.with_borrow(|state| !state.held.is_empty());
            MsgWaitForMultipleObjects(None, false, if waiting { 15 } else { INFINITE }, QS_ALLINPUT);
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT {
                    let _ = UnhookWinEvent(hook);
                    let _ = UnhookWinEvent(fronts);
                    let _ = KillTimer(None, timer);
                    for held in STATE.take().held.into_iter().filter(|held| held.away) {
                        give_back(held.window);
                    }
                    return Ok(());
                }
                if message.message == WM_TIMER {
                    // The end of a window of another Explorer is not heard.
                    STATE.with_borrow_mut(|state| state.known.retain(|id| IsWindow(Some(HWND(*id as _))).as_bool()));
                    let now = process_of(GetShellWindow());
                    if now != 0 && now != shell {
                        let _ = UnhookWinEvent(hook);
                        shell = now;
                        STATE.with_borrow_mut(|state| state.shell = now);
                        hook = listen(shell);
                    }
                }
                DispatchMessageW(&message);
            }
            // More may be added while these are asked, so the list is not held on to meanwhile.
            for held in STATE.with_borrow(|state| state.held.clone()) {
                let after = go_on(&all, held, tell);
                STATE.with_borrow_mut(|state| match after {
                    Some(after) => state.held.iter_mut().filter(|h| h.window == held.window).for_each(|h| *h = after),
                    None => state.held.retain(|h| h.window != held.window),
                });
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows::core::HSTRING;
        use windows::Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems};

        #[test]
        fn takes_only_a_window_with_a_file_selected_and_keeps_none_for_long() {
            let ms = Duration::from_millis;
            assert_eq!(decide(Shows::Folder(Some("a".into())), ms(900), Some(ms(500))), Next::Take("a".into()));
            assert_eq!(decide(Shows::NoFolder, ms(500), None), Next::GiveBack);
            assert_eq!(decide(Shows::Folder(None), ms(900), Some(ms(500))), Next::Wait);
            assert_eq!(decide(Shows::Folder(None), ms(1300), Some(ms(801))), Next::GiveBack);
            assert_eq!(decide(Shows::NothingYet, ms(1900), None), Next::Wait);
            assert_eq!(decide(Shows::NothingYet, ms(2001), None), Next::GiveBack);
        }

        /// Opens a real Explorer window, so it is only run when asked for: cargo test takes_a_real -- --ignored
        /// Neither Explorer nor the desktop may be in front.
        #[test]
        #[ignore]
        fn takes_a_real_window_over() {
            let dir = std::env::temp_dir().join(format!("reckoner reveal {}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("wanted.txt");
            std::fs::write(&file, "").unwrap();
            let (tell, told) = mpsc::channel();
            start(move |path| tell.send(path).unwrap());
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
                let item = ILCreateFromPathW(&HSTRING::from(file.as_path()));
                SHOpenFolderAndSelectItems(item, None, 0).unwrap();
                ILFree(Some(item));
            }
            let path = told.recv_timeout(Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(1000));
            stop();
            std::fs::remove_dir_all(&dir).unwrap();
            assert_eq!(path.unwrap(), file.to_string_lossy());
        }
    }
}
