mod apps;
#[cfg(desktop)]
mod device;
mod files;
#[cfg(desktop)]
mod isle;
mod office;
#[cfg(desktop)]
mod pick;
mod places;
#[cfg(desktop)]
mod ready;
#[cfg(desktop)]
mod reveal;
#[cfg(desktop)]
mod scripts;
mod search;
mod shell;
mod sizes;
mod stops;
mod tasks;
mod zips;

use tauri::{AppHandle, Wry};

/// Made here and not by Tauri itself, as at sign-in it starts without one.
fn open_window(app: &AppHandle) -> tauri::Result<()> {
    let config = &app.config().app.windows[0];
    tauri::WebviewWindowBuilder::from_config(app, config)?.build()?;
    Ok(())
}

#[cfg(desktop)]
fn plugins(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    let launcher = tauri_plugin_autostart::MacosLauncher::LaunchAgent;
    // Started a second time, it shows the one that is running. This has to come before the others.
    builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| ready::show(app)))
        .plugin(tauri_plugin_autostart::init(launcher, Some(vec![ready::QUIET])))
        .plugin(ready::plugin())
}

#[cfg(mobile)]
fn plugins(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    builder
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    plugins(tauri::Builder::default())
        .plugin(tauri_plugin_opener::init())
        .manage(stops::Stops::default())
        .manage(tasks::Watch::default())
        .manage(tasks::LoadWatch::default())
        .setup(|app| {
            std::thread::spawn(zips::clean);
            #[cfg(desktop)]
            {
                ready::set_up(app.handle())?;
                tauri::Manager::manage(app, reveal::Asked::default());
                reveal::set_up(app.handle());
                if std::env::args().any(|arg| arg == ready::QUIET) {
                    return Ok(());
                }
            }
            Ok(open_window(app.handle())?)
        })
        .invoke_handler(tauri::generate_handler![
            apps::default_app,
            apps::program,
            files::list_dir,
            files::create_folder,
            files::rename_entry,
            files::delete_entry,
            files::open_file,
            files::read_start,
            files::open_link,
            #[cfg(desktop)]
            device::device_look,
            #[cfg(desktop)]
            device::device_set,
            #[cfg(desktop)]
            device::device_output,
            #[cfg(desktop)]
            device::device_settings,
            #[cfg(desktop)]
            isle::isle_area,
            #[cfg(desktop)]
            isle::isle_room,
            #[cfg(desktop)]
            isle::isle_look,
            #[cfg(desktop)]
            isle::isle_cover,
            #[cfg(desktop)]
            isle::isle_music,
            #[cfg(desktop)]
            isle::isle_apps,
            #[cfg(desktop)]
            isle::isle_reckoner,
            #[cfg(desktop)]
            isle::isle_settings,
            #[cfg(desktop)]
            isle::isle_turn,
            #[cfg(desktop)]
            isle::isle_is_on,
            office::office_show,
            office::office_place,
            office::office_close,
            #[cfg(desktop)]
            pick::pick,
            #[cfg(desktop)]
            scripts::script_run,
            #[cfg(desktop)]
            reveal::reveal_is_on,
            #[cfg(desktop)]
            reveal::reveal_turn,
            #[cfg(desktop)]
            reveal::reveal_take,
            places::places,
            places::drive_space,
            search::search_files,
            shell::open_with_apps,
            shell::open_with,
            shell::shell_do,
            shell::shell_paste,
            shell::shell_menu,
            sizes::folder_size,
            stops::stop_work,
            tasks::tasks,
            tasks::load,
            tasks::end_tasks,
            zips::file_on_disk,
            zips::extract_zip,
            zips::compress_files,
        ])
        .build(tauri::generate_context!())
        .expect("error while starting Reckoner")
        .run(|_app, _event| {
            #[cfg(desktop)]
            if let tauri::RunEvent::Exit = _event {
                reveal::stop();
                office::stop();
            }
            // No code: the last window was closed, and nobody asked to quit.
            #[cfg(desktop)]
            if let tauri::RunEvent::ExitRequested { code: None, api, .. } = _event {
                if ready::stays(_app) || reveal::stays(_app) {
                    api.prevent_exit();
                }
            }
        });
}
