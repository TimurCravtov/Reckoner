//! How much room a folder takes, with everything in it. A count can be long, so it can be called off.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::stops::Stops;

#[derive(Serialize, Default, Debug, PartialEq)]
pub struct FolderSize {
    pub bytes: u64,
    pub files: u64,
    /// Folders that could not be read, so that the rest is "at least".
    pub skipped: u64,
}

/// A file that is only in the cloud (OneDrive) has a size but takes no room here.
fn on_this_disk(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const OFFLINE: u32 = 0x1000;
        const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
        meta.file_attributes() & (OFFLINE | RECALL_ON_DATA_ACCESS) == 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        true
    }
}

/// None if it was called off. Links are not followed: what they lead to is counted where it is, and they may go round.
fn count(folder: PathBuf, stop: &AtomicBool) -> Option<FolderSize> {
    let mut size = FolderSize::default();
    let mut left = vec![folder];
    while let Some(dir) = left.pop() {
        let Ok(found) = fs::read_dir(&dir) else {
            size.skipped += 1;
            continue;
        };
        for entry in found.flatten() {
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            // On Windows this comes with the listing and does not open the file.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                left.push(entry.path());
            } else if meta.is_file() {
                size.files += 1;
                if on_this_disk(&meta) {
                    size.bytes += meta.len();
                }
            }
        }
    }
    Some(size)
}

#[tauri::command]
pub async fn folder_size(stops: tauri::State<'_, Stops>, id: u32, path: PathBuf) -> Result<Option<FolderSize>, String> {
    let size = move |stop: &AtomicBool| match crate::zips::split(&path) {
        Some((zip, inner)) => crate::zips::size(&zip, &inner).map(Some),
        None => Ok(count(path, stop)),
    };
    stops.run(id, size).await?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_everything_inside_and_can_be_called_off() {
        let dir = std::env::temp_dir().join(format!("reckoner-sizes-{}", std::process::id()));
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::write(dir.join("one"), [0; 10]).unwrap();
        fs::write(dir.join("a/two"), [0; 20]).unwrap();
        fs::write(dir.join("a/b/three"), [0; 30]).unwrap();
        let counted = count(dir.clone(), &AtomicBool::new(false));
        let stopped = count(dir.clone(), &AtomicBool::new(true));
        let missing = count(dir.join("missing"), &AtomicBool::new(false));
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(counted, Some(FolderSize { bytes: 60, files: 3, skipped: 0 }));
        assert_eq!(stopped, None);
        assert_eq!(missing.unwrap().skipped, 1);
    }
}
