//! Reading and changing folders. Every command takes full paths and answers with a message a person can read.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub hidden: bool,
    pub size: u64,
    /// Milliseconds since 1970, if the system says.
    pub modified: Option<u64>,
}

pub fn is_hidden(name: &str, meta: Option<&fs::Metadata>) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const HIDDEN: u32 = 0x2;
        if meta.is_some_and(|m| m.file_attributes() & HIDDEN != 0) {
            return true;
        }
    }
    #[cfg(not(windows))]
    let _ = meta;
    name.starts_with('.')
}

pub fn entry(found: &fs::DirEntry) -> Entry {
    let name = found.file_name().to_string_lossy().into_owned();
    let path = found.path();
    // Follows links, so a link to a folder opens as a folder. A broken link still shows up.
    let meta = fs::metadata(&path).ok();
    Entry {
        hidden: is_hidden(&name, found.metadata().ok().as_ref()),
        is_dir: meta.as_ref().is_some_and(|m| m.is_dir()),
        size: meta.as_ref().filter(|m| m.is_file()).map_or(0, |m| m.len()),
        modified: meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64),
        path: path.to_string_lossy().into_owned(),
        name,
    }
}

/// A folder's contents: folders first, then by name.
fn list(dir: &Path) -> Result<Vec<Entry>, String> {
    let found = fs::read_dir(dir).map_err(|e| format!("Cannot open this folder: {e}"))?;
    let mut entries: Vec<Entry> = found.filter_map(Result::ok).map(|e| entry(&e)).collect();
    entries.sort_by_cached_key(|e| (!e.is_dir, e.name.to_lowercase()));
    Ok(entries)
}

/// The path of `name` inside `dir`, if `name` is a single file name and not a way out of the folder.
fn child(dir: &Path, name: &str) -> Result<PathBuf, String> {
    if name.trim().is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return Err("That is not a valid name.".into());
    }
    Ok(dir.join(name))
}

fn new_folder(dir: &Path, name: &str) -> Result<(), String> {
    fs::create_dir(child(dir, name)?).map_err(|e| format!("Cannot create the folder: {e}"))
}

fn rename(path: &Path, name: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("This cannot be renamed.")?;
    let to = child(dir, name)?;
    // `fs::rename` replaces a file that is already there. The exception is a change of capitals only, on a file system
    // that does not tell them apart: there the "other" file is this one.
    if to.symlink_metadata().is_ok() && fs::canonicalize(&to).ok() != fs::canonicalize(path).ok() {
        return Err("Something with that name is already there.".into());
    }
    fs::rename(path, to).map_err(|e| format!("Cannot rename: {e}"))
}

#[cfg(desktop)]
fn delete(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| format!("Cannot move to the recycle bin: {e}"))
}

/// Phones have no recycle bin, so a folder is only deleted once it is empty.
#[cfg(mobile)]
fn delete(path: &Path) -> Result<(), String> {
    let is_dir = path.symlink_metadata().map_err(|e| e.to_string())?.is_dir();
    if is_dir { fs::remove_dir(path) } else { fs::remove_file(path) }.map_err(|e| format!("Cannot delete: {e}"))
}

#[derive(Serialize)]
pub struct Listing {
    entries: Vec<Entry>,
    /// The ZIP file this is inside of, where files can only be read.
    zip: Option<PathBuf>,
}

#[tauri::command(async)]
pub fn list_dir(path: PathBuf) -> Result<Listing, String> {
    Ok(match crate::zips::split(&path) {
        Some((zip, inner)) => Listing { entries: crate::zips::list(&zip, &inner)?, zip: Some(zip) },
        None => Listing { entries: list(&path)?, zip: None },
    })
}

#[tauri::command(async)]
pub fn create_folder(dir: String, name: String) -> Result<(), String> {
    new_folder(Path::new(&dir), &name)
}

#[tauri::command(async)]
pub fn rename_entry(path: String, name: String) -> Result<(), String> {
    rename(Path::new(&path), &name)
}

#[tauri::command(async)]
pub fn delete_entry(path: String) -> Result<(), String> {
    delete(Path::new(&path))
}

/// Opens a file in the app the system has for it. Android does this in MainActivity.kt.
#[tauri::command(async)]
pub fn open_file(app: tauri::AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_path(crate::zips::on_disk(path)?, None::<&str>).map_err(|e| format!("Cannot open the file: {e}"))
}

/// The first bytes of a file, for a preview.
#[tauri::command(async)]
pub fn read_start(path: PathBuf, most: u64) -> Result<tauri::ipc::Response, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    fs::File::open(path).and_then(|file| file.take(most).read_to_end(&mut bytes)).map_err(|e| format!("Cannot read the file: {e}"))?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Links come from inside documents, so only those that open in a browser or a mail app are let through.
fn is_safe_link(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    ["https://", "http://", "mailto:"].iter().any(|start| url.starts_with(start))
}

#[tauri::command(async)]
pub fn open_link(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !is_safe_link(&url) {
        return Err(format!("Not a web link: {url}"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| format!("Cannot open the link: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_in_a_document_cannot_start_a_program() {
        assert!(is_safe_link("HTTPS://example.com"));
        assert!(is_safe_link("mailto:a@example.com"));
        for url in ["file:///C:/Windows/System32/calc.exe", "C:\\a.exe", "ms-settings:", "javascript:alert(1)", ""] {
            assert!(!is_safe_link(url), "{url}");
        }
    }

    /// An empty folder of the test's own, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("reckoner-{test}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        list(dir).unwrap().into_iter().map(|e| e.name).collect()
    }

    #[test]
    fn folders_come_first_then_names() {
        let dir = Scratch::new("order");
        fs::write(dir.0.join("b.txt"), "hello").unwrap();
        fs::write(dir.0.join("A.txt"), "").unwrap();
        new_folder(&dir.0, "zebra").unwrap();
        assert_eq!(names(&dir.0), ["zebra", "A.txt", "b.txt"]);
        assert_eq!(list(&dir.0).unwrap()[2].size, 5);
    }

    #[test]
    fn a_name_cannot_leave_the_folder() {
        let dir = Scratch::new("names");
        for name in ["", "  ", ".", "..", "a/b", r"a\b"] {
            assert!(new_folder(&dir.0, name).is_err(), "{name:?} was accepted");
        }
    }

    #[test]
    fn renaming_does_not_replace_another_file() {
        let dir = Scratch::new("rename");
        fs::write(dir.0.join("one"), "1").unwrap();
        fs::write(dir.0.join("two"), "2").unwrap();
        assert!(rename(&dir.0.join("one"), "two").is_err());
        assert_eq!(fs::read_to_string(dir.0.join("two")).unwrap(), "2");
        rename(&dir.0.join("one"), "three").unwrap();
        assert_eq!(names(&dir.0), ["three", "two"]);
    }

    #[test]
    fn renaming_can_change_only_the_capitals() {
        let dir = Scratch::new("capitals");
        fs::write(dir.0.join("notes"), "").unwrap();
        rename(&dir.0.join("notes"), "Notes").unwrap();
        assert_eq!(names(&dir.0), ["Notes"]);
    }
}
