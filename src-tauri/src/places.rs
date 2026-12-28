//! The shortcuts in the sidebar: the person's usual folders and the drives.

use serde::Serialize;

#[derive(Serialize)]
pub struct Place {
    name: String,
    path: String,
    /// Kept in step with a service such as Google Drive by that service's own app.
    cloud: bool,
}

fn place(name: impl Into<String>, path: impl Into<std::path::PathBuf>) -> Option<Place> {
    let path = path.into();
    path.is_dir().then(|| Place { name: name.into(), path: path.to_string_lossy().into_owned(), cloud: false })
}

/// The name a drive was given, such as "Google Drive".
#[cfg(windows)]
fn label(root: &str) -> Option<String> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    let root: Vec<u16> = root.encode_utf16().chain([0]).collect();
    let mut name = [0u16; 261];
    // SAFETY: `root` ends in a zero, `name` is as long as is said, and what may be null is.
    let ok = unsafe {
        GetVolumeInformationW(root.as_ptr(), name.as_mut_ptr(), name.len() as u32, null_mut(), null_mut(), null_mut(), null_mut(), 0)
    };
    (ok != 0).then(|| String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(0)]))
}

/// Google Drive makes a drive of its own. It goes by its name, not its letter.
#[cfg(windows)]
fn drive(letter: char) -> Option<Place> {
    let root = format!("{letter}:\\");
    let found = place(format!("{letter}:"), &root)?;
    match label(&root) {
        Some(name) if name.contains("Google Drive") => Some(Place { name, cloud: true, ..found }),
        _ => Some(found),
    }
}

/// The services that keep a plain folder. OneDrive says where; a person can have a private one and one from work.
#[cfg(desktop)]
fn cloud_folders(home: &std::path::Path) -> Vec<Place> {
    let one_drives = ["OneDriveConsumer", "OneDriveCommercial", "OneDrive"].into_iter().filter_map(std::env::var_os).map(Into::into);
    let others = ["Dropbox", "iCloudDrive"].map(|name| home.join(name));
    let mut found: Vec<Place> = Vec::new();
    for path in one_drives.chain(others) {
        let path: std::path::PathBuf = path;
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else { continue };
        let Some(cloud) = place(name, path) else { continue };
        if found.iter().all(|other| other.path != cloud.path) {
            found.push(Place { cloud: true, ..cloud });
        }
    }
    found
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
    found.extend(('A'..='Z').filter_map(drive));
    #[cfg(not(windows))]
    found.extend(place("Computer", "/"));
    if let Ok(home) = paths.home_dir() {
        found.extend(cloud_folders(&home));
    }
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
    #[cfg(desktop)]
    fn cloud_folders_are_found_once_and_only_if_there() {
        let home = std::env::temp_dir().join(format!("reckoner-cloud-{}", std::process::id()));
        std::fs::create_dir_all(home.join("Dropbox")).unwrap();
        let found = super::cloud_folders(&home);
        std::fs::remove_dir_all(&home).unwrap();
        assert!(found.iter().all(|p| p.cloud));
        assert_eq!(found.iter().filter(|p| p.name == "Dropbox").count(), 1);
        assert!(!found.iter().any(|p| p.name == "iCloudDrive"));
        let mut paths: Vec<_> = found.iter().map(|p| &p.path).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), found.len());
    }

    #[test]
    fn a_drive_has_no_more_free_than_in_all() {
        let space = super::space(&std::env::temp_dir().to_string_lossy()).unwrap();
        assert!(space.total > 0 && space.free <= space.total);
    }
}
