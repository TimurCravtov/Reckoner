mod files;
mod places;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            files::list_dir,
            files::create_folder,
            files::rename_entry,
            files::delete_entry,
            files::open_file,
            places::places,
            places::drive_space,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Reckoner");
}
