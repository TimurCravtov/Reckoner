//! Finding files by name in whole trees of folders.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use tauri::ipc::Channel;

use crate::files::{entry, is_hidden, Entry};
use crate::stops::Stops;

/// Nobody reads more than this; a longer search needs a better word.
const MOST: usize = 1000;
/// What is found is told this often, so that the list does not jump at every file.
const EVERY: Duration = Duration::from_millis(150);

/// Folders that programs fill for themselves. The second has most of all the folders on a Windows drive: spare copies
/// of its own files.
const PASSED_OVER: [&str; 2] = ["node_modules", "WinSxS"];

/// The folders of one group still to go through.
#[derive(Default)]
struct Left {
    dirs: VecDeque<PathBuf>,
    /// How many are being read right now, and may have more folders in them.
    reading: usize,
}

struct Search<'a> {
    words: Vec<String>,
    hidden: bool,
    /// One of these can be inside another, as Documents is on a drive: it is gone through only once.
    starts: HashSet<PathBuf>,
    left: Mutex<Left>,
    more: Condvar,
    stop: &'a AtomicBool,
    /// Whether enough was found.
    full: AtomicBool,
}

impl Search<'_> {
    fn over(&self) -> bool {
        self.stop.load(Ordering::Relaxed) || self.full.load(Ordering::Relaxed)
    }

    /// The folder to read next. None: there are none left, or it is over.
    fn next(&self) -> Option<PathBuf> {
        let mut left = self.left.lock().unwrap();
        loop {
            if self.over() {
                return None;
            }
            if let Some(dir) = left.dirs.pop_front() {
                left.reading += 1;
                return Some(dir);
            }
            if left.reading == 0 {
                return None;
            }
            left = self.more.wait(left).unwrap();
        }
    }

    /// What matches in this folder, and the folders in it to go on with.
    fn read(&self, dir: &Path) -> (Vec<Entry>, Vec<PathBuf>) {
        let (mut matches, mut dirs) = (Vec::new(), Vec::new());
        let Ok(found) = fs::read_dir(dir) else { return (matches, dirs) };
        for item in found.flatten() {
            if self.over() {
                break;
            }
            let name = item.file_name().to_string_lossy().into_owned();
            // On Windows both come with the listing and do not open the file.
            let meta = item.metadata().ok();
            if !self.hidden && is_hidden(&name, meta.as_ref()) {
                continue;
            }
            let lower = name.to_lowercase();
            if self.words.iter().all(|word| lower.contains(word)) {
                matches.push(entry(&item));
            }
            if meta.is_some_and(|m| m.is_dir()) && (self.hidden || !PASSED_OVER.contains(&name.as_str())) && !self.starts.contains(&item.path()) {
                dirs.push(item.path());
            }
        }
        (matches, dirs)
    }

    fn work(&self, found: &Sender<Vec<Entry>>) {
        while let Some(dir) = self.next() {
            let (matches, dirs) = self.read(&dir);
            if !matches.is_empty() {
                let _ = found.send(matches);
            }
            let mut left = self.left.lock().unwrap();
            left.dirs.extend(dirs);
            left.reading -= 1;
            self.more.notify_all();
        }
    }
}

/// One group of folders after the other, and each of them level by level, so that what is near the top comes first.
/// Hidden folders and those in `PASSED_OVER` are left out unless hidden ones are asked for, and links are not followed.
fn search(groups: Vec<Vec<PathBuf>>, query: &str, hidden: bool, stop: &AtomicBool, tell: &mut dyn FnMut(Vec<Entry>)) {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return;
    }
    let mut starts = HashSet::new();
    let groups: Vec<VecDeque<PathBuf>> = groups.into_iter().map(|group| group.into_iter().filter(|root| starts.insert(root.clone())).collect()).collect();
    let search = Search { words, hidden, starts, left: Mutex::default(), more: Condvar::new(), stop, full: AtomicBool::new(false) };
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 8));
    let mut count = 0;
    for dirs in groups {
        if search.over() {
            return;
        }
        search.left.lock().unwrap().dirs = dirs;
        std::thread::scope(|scope| {
            let (sender, found) = mpsc::channel();
            for _ in 0..workers {
                let (sender, search) = (sender.clone(), &search);
                scope.spawn(move || search.work(&sender));
            }
            drop(sender);
            let mut batch = Vec::new();
            let mut told = Instant::now();
            loop {
                match found.recv_timeout(EVERY) {
                    Ok(matches) => batch.extend(matches),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                if count + batch.len() >= MOST {
                    search.full.store(true, Ordering::Relaxed);
                    batch.truncate(MOST - count);
                    break;
                }
                if !batch.is_empty() && told.elapsed() > EVERY {
                    count += batch.len();
                    tell(std::mem::take(&mut batch));
                    told = Instant::now();
                }
            }
            count += batch.len();
            if !batch.is_empty() && !stop.load(Ordering::Relaxed) {
                tell(batch);
            }
        });
    }
}

/// Is done when everything has been told through `found`, or when it is called off.
#[tauri::command]
pub async fn search_files(stops: tauri::State<'_, Stops>, id: u32, groups: Vec<Vec<PathBuf>>, query: String, hidden: bool, found: Channel<Vec<Entry>>) -> Result<(), String> {
    stops.run(id, move |stop| search(groups, &query, hidden, stop, &mut |batch| drop(found.send(batch)))).await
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
            // The first is inside the second.
            search(vec![vec![dir.join("a")], vec![dir.clone()]], query, hidden, &AtomicBool::new(stop), &mut |batch| names.extend(batch.into_iter().map(|e| e.name)));
            names.sort();
            names
        };
        let (tax, both, secret, none, stopped) = (find("tax", false, false), find("report  tax", false, false), find("tax", true, false), find(" ", false, false), find("tax", false, true));
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(tax, ["TAX report 2026.pdf", "Tax", "tax.txt"]);
        assert_eq!(both, ["TAX report 2026.pdf"]);
        assert_eq!(secret.len(), 5);
        assert!(none.is_empty() && stopped.is_empty());
    }

    #[test]
    fn ends_at_the_most_it_tells() {
        let dir = std::env::temp_dir().join(format!("reckoner-search-most-{}", std::process::id()));
        for folder in 0..12 {
            let folder = dir.join(folder.to_string());
            fs::create_dir_all(&folder).unwrap();
            for file in 0..100 {
                fs::write(folder.join(format!("tax {file}")), "").unwrap();
            }
        }
        let mut count = 0;
        search(vec![vec![dir.clone()]], "tax", false, &AtomicBool::new(false), &mut |batch| count += batch.len());
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(count, MOST);
    }

    /// How long all of a drive takes: `cargo test --lib whole_drive -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn goes_through_a_whole_drive() {
        for hidden in [false, true] {
            let start = Instant::now();
            let mut first = None;
            let mut count = 0;
            search(vec![vec![PathBuf::from("C:\\")]], "reckoner.exe", hidden, &AtomicBool::new(false), &mut |batch| {
                first.get_or_insert(start.elapsed());
                count += batch.len();
            });
            println!("hidden {hidden}: {count} found, the first after {first:?}, all after {:?}", start.elapsed());
        }
    }
}
