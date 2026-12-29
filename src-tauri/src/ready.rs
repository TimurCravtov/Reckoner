//! Being there at Win + Alt + E. A shortcut works only while the program that owns it runs, so closing the window leaves
//! Reckoner in the tray, without a window and the memory that takes.

use std::fs;
use std::path::PathBuf;

use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// How Windows starts it at sign-in: in the tray only.
pub const QUIET: &str = "--in-tray";

fn shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::SUPER | Modifiers::ALT), Code::KeyE)
}

pub fn plugin() -> tauri::plugin::TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed {
                show(app);
            }
        })
        .build()
}

/// Brings the window to the front, or makes a new one.
pub fn show(app: &AppHandle) {
    let app = app.clone();
    // Windows gets stuck if a window is made while it waits for an answer to an event.
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        } else if let Err(e) = crate::open_window(&app) {
            eprintln!("Cannot open a window: {e}");
        }
    });
}

const KEY: &str = "shortcut";
const ISLE: &str = "island";

/// This file is there if the shortcut or the island was turned off.
fn off_file(app: &AppHandle, what: &str) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join(format!("{what}-off")))
}

fn wanted(app: &AppHandle, what: &str) -> bool {
    !off_file(app, what).is_some_and(|file| file.exists())
}

/// Whether to stay when the last window closes.
pub fn stays(app: &AppHandle) -> bool {
    app.global_shortcut().is_registered(shortcut())
}

fn turn(app: &AppHandle, on: bool) {
    let shortcuts = app.global_shortcut();
    // It fails if another program has the shortcut. The tick in the menu then stays away.
    let done = if on { shortcuts.register(shortcut()) } else { shortcuts.unregister(shortcut()) };
    if let Err(e) = done {
        eprintln!("Win + Alt + E: {e}");
    }
}

/// The line about the island in the tray's menu.
struct IsleTick(CheckMenuItem<Wry>);

pub fn isle_wanted(app: &AppHandle) -> bool {
    wanted(app, ISLE)
}

/// Shows the island or takes it away, and keeps it so.
pub fn turn_isle(app: &AppHandle, on: bool) {
    remember(app, ISLE, on);
    let app = app.clone();
    // As in `show`.
    std::thread::spawn(move || {
        if !on {
            crate::isle::close(&app);
        } else if let Err(e) = crate::isle::open(&app) {
            eprintln!("Cannot show the island: {e}");
        }
        let _ = app.state::<IsleTick>().0.set_checked(on);
        // For the button in Reckoner's own window.
        let _ = app.emit("isle", on);
    });
}

fn remember(app: &AppHandle, what: &str, on: bool) {
    let Some(file) = off_file(app, what) else { return };
    let _ = if on { fs::remove_file(file) } else { file.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(file, "")) };
}

pub fn set_up(app: &AppHandle) -> tauri::Result<()> {
    if wanted(app, KEY) {
        turn(app, true);
    }
    if wanted(app, ISLE) {
        crate::isle::open(app)?;
    }
    let open = MenuItem::with_id(app, "open", "Open Reckoner", true, None::<&str>)?;
    let key = CheckMenuItem::with_id(app, "key", "Open with Win + Alt + E", true, stays(app), None::<&str>)?;
    let isle = CheckMenuItem::with_id(app, "isle", "Island", true, wanted(app, ISLE), None::<&str>)?;
    let look = MenuItem::with_id(app, "look", "Island settings", true, None::<&str>)?;
    app.manage(IsleTick(isle.clone()));
    // The dev app is nothing without its dev server, so it cannot start by itself.
    let starts = CheckMenuItem::with_id(app, "start", "Start with Windows", !cfg!(debug_assertions), app.autolaunch().is_enabled().unwrap_or(false), None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &isle, &look, &key, &starts, &quit])?;
    let mut tray = TrayIconBuilder::new().tooltip("Reckoner").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(move |app, event| match event.id().as_ref() {
        "open" => show(app),
        "look" => crate::isle::open_settings(app),
        "isle" => turn_isle(app, !wanted(app, ISLE)),
        "key" => {
            let on = !stays(app);
            turn(app, on);
            remember(app, KEY, on);
            let _ = key.set_checked(stays(app));
        }
        "start" => {
            let launch = app.autolaunch();
            let on = launch.is_enabled().unwrap_or(false);
            if let Err(e) = if on { launch.disable() } else { launch.enable() } {
                eprintln!("Start with Windows: {e}");
            }
            let _ = starts.set_checked(launch.is_enabled().unwrap_or(false));
        }
        "quit" => app.exit(0),
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
            show(tray.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}
