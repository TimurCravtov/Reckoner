mod apps;
mod files;
mod places;
mod sizes;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(sizes::Counts::default())
        .invoke_handler(tauri::generate_handler![
            apps::default_app,
            files::list_dir,
            files::create_folder,
            files::rename_entry,
            files::delete_entry,
            files::open_file,
            files::open_link,
            places::places,
            places::drive_space,
            sizes::folder_size,
            sizes::stop_folder_size,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Reckoner");
}
