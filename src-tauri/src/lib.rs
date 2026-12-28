mod apps;
mod files;
mod places;
mod search;
mod sizes;
mod stops;
mod zips;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(stops::Stops::default())
        .setup(|_| {
            std::thread::spawn(zips::clean);
            Ok(())
        })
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
            search::search_files,
            sizes::folder_size,
            stops::stop_work,
            zips::file_on_disk,
            zips::extract_zip,
            zips::compress_files,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Reckoner");
}
