//! Finding files by name in whole trees of folders.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::ipc::Channel;

use crate::files::{entry, is_hidden, Entry};
use crate::stops::Stops;

/// Nobody reads more than this; a longer search needs a better word.
const MOST: usize = 1000;
/// What is found is told this often, so that the list does not jump at every file.
const EVERY: Duration = Duration::from_millis(150);

/// Goes level by level, so that what is near the top comes first. Folders that programs fill for themselves
/// (hidden ones, unless asked for, and `node_modules`) are passed over, and links are not followed.
fn search(roots: Vec<PathBuf>, query: &str, hidden: bool, stop: &AtomicBool, tell: &mut dyn FnMut(Vec<Entry>)) {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return;
    }
    // One of these can be inside another, as Documents is in the home folder: it is gone through only once.
    let mut starts = HashSet::new();
    let mut left: VecDeque<PathBuf> = roots.into_iter().filter(|root| starts.insert(root.clone())).collect();
    let mut batch = Vec::new();
    let mut count = 0;
    let mut told = Instant::now();
    'all: while let Some(dir) = left.pop_front() {
        let Ok(found) = fs::read_dir(&dir) else { continue };
        for item in found.flatten() {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let name = item.file_name().to_string_lossy().into_owned();
            // On Windows both come with the listing and do not open the file.
            let meta = item.metadata().ok();
            if !hidden && is_hidden(&name, meta.as_ref()) {
                continue;
            }
            let lower = name.to_lowercase();
            if words.iter().all(|word| lower.contains(word)) {
                batch.push(entry(&item));
                count += 1;
                if count == MOST {
                    break 'all;
                }
            }
            if meta.is_some_and(|m| m.is_dir()) && name != "node_modules" && !starts.contains(&item.path()) {
                left.push_back(item.path());
            }
        }
        if !batch.is_empty() && told.elapsed() > EVERY {
            tell(std::mem::take(&mut batch));
            told = Instant::now();
        }
    }
    if !batch.is_empty() {
        tell(batch);
    }
}

/// Is done when everything has been told through `found`, or when it is called off.
#[tauri::command]
pub async fn search_files(stops: tauri::State<'_, Stops>, id: u32, roots: Vec<PathBuf>, query: String, hidden: bool, found: Channel<Vec<Entry>>) -> Result<(), String> {
    stops.run(id, move |stop| search(roots, &query, hidden, stop, &mut |batch| drop(found.send(batch)))).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_match_once_and_passes_over_what_it_should() {
        let dir = std::env::temp_dir().join(format!("reckoner-search-{}", std::process::id()));
        for folder in ["a/b", ".secret", "node_modules/tax", "Tax"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        for file in ["a/b/TAX report 2026.pdf", "a/tax.txt", "a/other.txt", ".secret/tax.txt", "node_modules/tax/x"] {
            fs::write(dir.join(file), "").unwrap();
        }
        let find = |query: &str, hidden: bool, stop: bool| {
            let mut names = Vec::new();
            // The second is inside the first.
            search(vec![dir.clone(), dir.join("a")], query, hidden, &AtomicBool::new(stop), &mut |batch| names.extend(batch.into_iter().map(|e| e.name)));
            names.sort();
            names
        };
        let (tax, both, secret, none, stopped) = (find("tax", false, false), find("report  tax", false, false), find("tax", true, false), find(" ", false, false), find("tax", false, true));
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(tax, ["TAX report 2026.pdf", "Tax", "tax.txt"]);
        assert_eq!(both, ["TAX report 2026.pdf"]);
        assert_eq!(secret.len(), 4);
        assert!(none.is_empty() && stopped.is_empty());
    }
}
