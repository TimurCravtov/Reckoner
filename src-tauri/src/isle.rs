//! The island: a small window at the edge of the screen, above all others, with the music that plays and some apps.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindowBuilder, ipc::Response};

pub const LABEL: &str = "isle";

/// The part of the window that is there, in the page's own units.
#[derive(Deserialize, Clone, Copy)]
pub struct Room {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// That part of a screen: the page works out the rest.
#[derive(Serialize)]
pub struct Area {
    /// What Windows calls the screen.
    screen: String,
    width: f64,
    height: f64,
    /// Where the pointer is, from the corner of the area.
    pointer: (f64, f64),
}

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Reckoner island")
        // Next to nothing, until the page knows where it belongs.
        .inner_size(1.0, 1.0)
        .position(0.0, 0.0)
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
    #[cfg(windows)]
    {
        // Only the thread a window belongs to can do this.
        let same = window.clone();
        window.run_on_main_thread(move || {
            if let Ok(handle) = same.hwnd() {
                bare::keep(windows::Win32::Foundation::HWND(handle.0));
            }
        })?;
    }
    #[cfg(not(windows))]
    let _ = window;
    Ok(())
}

const SETTINGS: &str = "isle-settings";

/// The screen the island is on, and its place there.
static LAST: Mutex<Option<(String, Room)>> = Mutex::new(None);

/// Where the settings go on a screen of this size, so that the island does not cover them while it is open, however big.
fn beside(isle: Option<Room>, width: f64, height: f64) -> Room {
    /// Of the largest island, with a little air.
    const TALL: f64 = 290.0;
    const EDGE: f64 = 24.0;
    let own = Room { x: 0.0, y: 0.0, width: 420.0, height: 720f64.min(height - 2.0 * EDGE) };
    let middle = Room { x: (width - own.width) / 2.0, y: (height - own.height) / 2.0, ..own };
    let Some(isle) = isle.filter(|room| room.width < width - 1.0) else { return middle };
    let low = 720f64.min(height - TALL - EDGE).max(320.0);
    if isle.y < 1.0 {
        Room { y: height - low - EDGE, height: low, ..middle }
    } else if isle.y + isle.height > height - 1.0 {
        Room { y: EDGE, height: low, ..middle }
    } else if isle.x < 1.0 {
        Room { x: width - own.width - 2.0 * EDGE, ..middle }
    } else {
        Room { x: 2.0 * EDGE, ..middle }
    }
}

/// The window with the island's settings: brought to the front, or made.
pub fn open_settings(app: &AppHandle) {
    let app = app.clone();
    // Windows gets stuck if a window is made while it waits for an answer to an event.
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(SETTINGS) {
            let _ = window.unminimize();
            let _ = window.set_focus();
            return;
        }
        let made = WebviewWindowBuilder::new(&app, SETTINGS, WebviewUrl::default())
            .title("Island settings")
            // Windows would take the drags of its tabs.
            .disable_drag_drop_handler()
            .inner_size(420.0, 720.0)
            .min_inner_size(340.0, 320.0)
            .decorations(false)
            .shadow(true)
            .maximizable(false)
            .visible(false)
            .build();
        let window = match made {
            Ok(window) => window,
            Err(e) => return eprintln!("Cannot open the island's settings: {e}"),
        };
        let last = LAST.lock().unwrap().clone().filter(|_| app.get_webview_window(LABEL).is_some());
        let (name, room) = last.map_or((String::new(), None), |(name, room)| (name, Some(room)));
        if let Some(screen) = screen(&app, &name) {
            let (area, scale) = (screen.work_area(), screen.scale_factor());
            let to = beside(room, area.size.width as f64 / scale, area.size.height as f64 / scale);
            let px = |units: f64| (units * scale).round() as i32;
            let _ = window.set_position(tauri::PhysicalPosition::new(area.position.x + px(to.x), area.position.y + px(to.y)));
            let _ = window.set_size(tauri::PhysicalSize::new(px(to.width), px(to.height)));
        }
        let _ = window.show();
        let _ = window.set_focus();
    });
}

#[tauri::command]
pub fn isle_settings(app: AppHandle) {
    open_settings(&app);
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
}

/// The screen of that name, or the main one if it is not there any more.
fn screen(app: &AppHandle, name: &str) -> Option<Monitor> {
    let named = app.available_monitors().ok()?.into_iter().find(|m| m.name().is_some_and(|n| n == name));
    named.or_else(|| app.primary_monitor().ok()?)
}

/// Of the screen of that name; without one, of the screen the pointer is on.
#[tauri::command(async)]
pub fn isle_area(app: AppHandle, name: Option<String>) -> Option<Area> {
    let pointer = app.cursor_position().unwrap_or_default();
    let screen = match name {
        Some(name) => screen(&app, &name)?,
        None => app.monitor_from_point(pointer.x, pointer.y).ok()??,
    };
    // Every screen can have a scale of its own.
    let (area, scale) = (screen.work_area(), screen.scale_factor());
    Some(Area {
        screen: screen.name().cloned().unwrap_or_default(),
        width: area.size.width as f64 / scale,
        height: area.size.height as f64 / scale,
        pointer: ((pointer.x - area.position.x as f64) / scale, (pointer.y - area.position.y as f64) / scale),
    })
}

/// The window always has all of a screen but the taskbar, as one that grew would show its last picture in the wrong place
/// for a moment. Only `room` of it is there, though: everywhere else clicks go to what is behind.
#[tauri::command(async)]
pub fn isle_room(app: AppHandle, name: String, room: Room) {
    *LAST.lock().unwrap() = Some((name.clone(), room));
    let (Some(window), Some(screen)) = (app.get_webview_window(LABEL), screen(&app, &name)) else { return };
    let area = screen.work_area();
    let (x, y, width, height) = (area.position.x, area.position.y, area.size.width as i32, area.size.height as i32);
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, RGN_DIFF, RGN_OR, SetWindowRgn};
        use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, HWND_TOPMOST, SWP_NOACTIVATE, SetWindowPos};
        let handle = HWND(handle.0);
        let px = |units: f64| (units * screen.scale_factor()).round() as i32;
        let (left, top, right, bottom) = (px(room.x), px(room.y), px(room.x + room.width), px(room.y + room.height));
        // SAFETY: plain calls. If the window has just gone, they fail. Windows takes the region over if it is used.
        unsafe {
            let there = CreateRectRgn(left, top, right, bottom);
            // Browsers stop drawing when a window covers them, and take this one for such a window unless it is of an odd
            // shape. So one pixel in a corner is added, or left out if it would be in.
            let odd = CreateRectRgn(width - 1, height - 1, width, height);
            CombineRgn(Some(there), Some(there), Some(odd), if right >= width && bottom >= height { RGN_DIFF } else { RGN_OR });
            let _ = DeleteObject(odd.into());
            if SetWindowRgn(handle, Some(there), true) == 0 {
                let _ = DeleteObject(there.into());
            }
            // A window that comes to a screen with another scale is given another size on the way, so then it is told again.
            for _ in 0..3 {
                let mut now = Default::default();
                if GetWindowRect(handle, &mut now).is_err() || (now.left, now.top, now.right - now.left, now.bottom - now.top) == (x, y, width, height) {
                    break;
                }
                let _ = SetWindowPos(handle, Some(HWND_TOPMOST), x, y, width, height, SWP_NOACTIVATE);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = room;
        let _ = window.set_size(tauri::PhysicalSize::new(width, height));
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

/// A window without a title bar still has one, only hidden, and Windows draws it, in blue, on a window of an odd shape.
/// Taking it away once is not enough, as it is given back with every other change. So the window itself refuses it.
#[cfg(windows)]
mod bare {
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, STYLESTRUCT, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos,
        WM_NCACTIVATE, WM_NCDESTROY, WM_NCPAINT, WM_STYLECHANGING, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
    };

    const ID: usize = 1;

    fn without_bar(style: u32) -> u32 {
        style & !(WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 | WS_POPUP.0
    }

    unsafe extern "system" fn answer(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        // SAFETY: Windows calls this with what belongs to each message.
        unsafe {
            match message {
                WM_STYLECHANGING if w.0 as i32 == GWL_STYLE.0 => {
                    let result = DefSubclassProc(window, message, w, l);
                    let style = &mut *(l.0 as *mut STYLESTRUCT);
                    style.styleNew = without_bar(style.styleNew);
                    result
                }
                WM_NCPAINT => LRESULT(0),
                // With -1 the bar is not drawn anew.
                WM_NCACTIVATE => DefSubclassProc(window, message, w, LPARAM(-1)),
                WM_NCDESTROY => {
                    let _ = RemoveWindowSubclass(window, Some(answer), ID);
                    DefSubclassProc(window, message, w, l)
                }
                _ => DefSubclassProc(window, message, w, l),
            }
        }
    }

    /// Has to be called on the window's own thread.
    pub fn keep(window: HWND) {
        // SAFETY: plain calls. If the window has just gone, they fail.
        unsafe {
            let _ = SetWindowSubclass(window, Some(answer), ID, 0);
            // It goes through `answer`, which takes the bar away.
            SetWindowLongPtrW(window, GWL_STYLE, GetWindowLongPtrW(window, GWL_STYLE));
            let _ = SetWindowPos(window, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        }
    }

    #[cfg(test)]
    mod tests {
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW};
        use windows::core::w;

        use super::*;

        #[test]
        fn a_title_bar_cannot_come_back() {
            // SAFETY: a window of the test's own, which is never shown.
            unsafe {
                let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WS_OVERLAPPEDWINDOW, 0, 0, 50, 50, None, None, None, None).unwrap();
                let has_bar = || GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0;
                assert!(has_bar());
                keep(window);
                assert!(!has_bar());
                SetWindowLongPtrW(window, GWL_STYLE, WS_OVERLAPPEDWINDOW.0 as isize);
                assert!(!has_bar());
                DestroyWindow(window).unwrap();
            }
        }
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

/// Shows the island, or removes it until it is asked for again.
#[tauri::command]
pub fn isle_turn(app: AppHandle, on: bool) {
    crate::ready::turn_isle(&app, on);
}

#[tauri::command]
pub fn isle_is_on(app: AppHandle) -> bool {
    crate::ready::isle_wanted(&app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_are_clear_of_the_open_island() {
        // The largest there is: 488 by 196 at 140%.
        let (w, h) = (684.0, 275.0);
        for (width, height) in [(1920.0, 1032.0), (1536.0, 816.0), (1280.0, 672.0)] {
            let (x, y) = ((width - w) / 2.0, (height - h) / 2.0);
            for (x, y) in [(x, 0.0), (x, height - h), (0.0, y), (width - w, y)] {
                let to = beside(Some(Room { x, y, width: w, height: h }), width, height);
                assert!(to.x >= 0.0 && to.y >= 0.0 && to.x + to.width <= width && to.y + to.height <= height);
                let apart = to.x >= x + w || to.x + to.width <= x || to.y >= y + h || to.y + to.height <= y;
                assert!(apart, "{width} {height} {x} {y}");
            }
        }
    }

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
