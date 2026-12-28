//! The shortcuts in the sidebar: the person's usual folders and the drives.

use serde::Serialize;

#[derive(Serialize)]
pub struct Place {
    name: String,
    path: String,
}

fn place(name: impl Into<String>, path: impl Into<std::path::PathBuf>) -> Option<Place> {
    let path = path.into();
    path.is_dir().then(|| Place { name: name.into(), path: path.to_string_lossy().into_owned() })
}

#[cfg(desktop)]
#[tauri::command(async)]
pub fn places(app: tauri::AppHandle) -> Vec<Place> {
    use tauri::Manager;
    let paths = app.path();
    let folders = [
        ("Home", paths.home_dir()),
        ("Desktop", paths.desktop_dir()),
        ("Documents", paths.document_dir()),
        ("Downloads", paths.download_dir()),
        ("Pictures", paths.picture_dir()),
    ];
    let mut found: Vec<Place> = folders.into_iter().filter_map(|(name, path)| place(name, path.ok()?)).collect();
    #[cfg(windows)]
    found.extend(('A'..='Z').filter_map(|letter| place(format!("{letter}:"), format!("{letter}:\\"))));
    #[cfg(not(windows))]
    found.extend(place("Computer", "/"));
    found
}

/// Android's shared storage, which needs "All files access" (MainActivity.kt).
#[cfg(mobile)]
#[tauri::command(async)]
pub fn places() -> Vec<Place> {
    const ROOT: &str = "/storage/emulated/0";
    let folders = [
        ("Phone", ""),
        ("Downloads", "Download"),
        ("Documents", "Documents"),
        ("Camera", "DCIM"),
        ("Pictures", "Pictures"),
    ];
    folders.into_iter().filter_map(|(name, folder)| place(name, std::path::Path::new(ROOT).join(folder))).collect()
}

#[derive(Serialize)]
pub struct Space {
    total: u64,
    /// What this person can still use of it.
    free: u64,
}

fn space(path: &str) -> std::io::Result<Space> {
    Ok(Space { total: fs4::total_space(path)?, free: fs4::available_space(path)? })
}

#[tauri::command(async)]
pub fn drive_space(path: String) -> Result<Space, String> {
    space(&path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_drive_has_no_more_free_than_in_all() {
        let space = super::space(&std::env::temp_dir().to_string_lossy()).unwrap();
        assert!(space.total > 0 && space.free <= space.total);
    }
}
