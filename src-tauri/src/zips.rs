//! ZIP files: looking inside as if they were folders, unpacking, and making new ones. Nothing that is already on the
//! disk is ever replaced.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone, Timelike};
use tauri::ipc::Channel;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::files::Entry;
use crate::sizes::FolderSize;
use crate::stops::Stops;

/// Why something was not done.
#[derive(Debug)]
enum Fail {
    /// Called off by the person.
    Stopped,
    Said(String),
}

impl From<String> for Fail {
    fn from(said: String) -> Self {
        Fail::Said(said)
    }
}

fn said(what: &str) -> impl Fn(io::Error) -> Fail + '_ {
    move |e| Fail::Said(format!("{what}: {e}"))
}

/// The ZIP file on the way to `path`, and where in it `path` leads. None for anything on the disk itself.
pub fn split(path: &Path) -> Option<(PathBuf, Vec<String>)> {
    let zip = path.ancestors().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")) && p.is_file())?;
    let inner = path.strip_prefix(zip).ok()?.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    Some((zip.to_path_buf(), inner))
}

struct Item {
    index: usize,
    /// Its path in the ZIP, made safe for this disk.
    parts: Vec<String>,
    is_dir: bool,
    size: u64,
    modified: Option<DateTime<Local>>,
    locked: bool,
}

/// A name in a ZIP can be anything. This is one that a file can have, and that leads nowhere else.
fn safe(name: &str) -> String {
    let name: String = name.chars().map(|c| if c.is_control() || r#"<>:"|?*"#.contains(c) { '_' } else { c }).collect();
    let name = name.trim_end_matches(['.', ' ']);
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if name.is_empty() || device { format!("_{name}") } else { name.into() }
}

/// None for a path that would climb out with "..".
fn parts(name: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = name.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".").collect();
    (!parts.is_empty() && !parts.contains(&"..")).then(|| parts.into_iter().map(safe).collect())
}

fn local(time: zip::DateTime) -> Option<DateTime<Local>> {
    let day = NaiveDate::from_ymd_opt(time.year().into(), time.month().into(), time.day().into())?;
    Local.from_local_datetime(&day.and_hms_opt(time.hour().into(), time.minute().into(), time.second().into())?).earliest()
}

fn read(zip: &Path) -> Result<(ZipArchive<BufReader<File>>, Vec<Item>), String> {
    let file = File::open(zip).map_err(|e| format!("Cannot open this ZIP: {e}"))?;
    let mut archive = ZipArchive::new(BufReader::new(file)).map_err(|e| format!("Cannot read this ZIP: {e}"))?;
    let mut items = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let file = archive.by_index_raw(index).map_err(|e| format!("Cannot read this ZIP: {e}"))?;
        // Links could lead anywhere, so they are left out.
        if file.is_symlink() {
            continue;
        }
        let Some(parts) = file.name().ok().and_then(|name| parts(&name)) else { continue };
        items.push(Item {
            index,
            parts,
            is_dir: file.is_dir(),
            size: file.size(),
            modified: file.last_modified().and_then(local),
            locked: file.encrypted(),
        });
    }
    Ok((archive, items))
}

/// What is right inside one folder of a ZIP. A ZIP need not mention its folders, only the files in them.
pub fn list(zip: &Path, inner: &[String]) -> Result<Vec<Entry>, String> {
    let (_, items) = read(zip)?;
    let here = zip.join(inner.iter().collect::<PathBuf>());
    let mut found: BTreeMap<&str, Entry> = BTreeMap::new();
    let mut exists = inner.is_empty();
    for item in items.iter().filter(|i| i.parts.starts_with(inner)) {
        exists = true;
        let Some(name) = item.parts.get(inner.len()) else { continue };
        let is_dir = item.is_dir || item.parts.len() > inner.len() + 1;
        let entry = found.entry(name).or_insert_with(|| Entry {
            name: name.clone(),
            path: here.join(name).to_string_lossy().into_owned(),
            is_dir,
            hidden: name.starts_with('.'),
            size: 0,
            modified: None,
        });
        entry.is_dir |= is_dir;
        if item.parts.len() == inner.len() + 1 {
            entry.modified = item.modified.and_then(|m| u64::try_from(m.timestamp_millis()).ok());
            entry.size = if item.is_dir { 0 } else { item.size };
        }
    }
    if !exists {
        return Err("That folder is not in the ZIP.".into());
    }
    let mut entries: Vec<Entry> = found.into_values().collect();
    entries.sort_by_cached_key(|e| (!e.is_dir, e.name.to_lowercase()));
    Ok(entries)
}

pub fn size(zip: &Path, inner: &[String]) -> Result<FolderSize, String> {
    let (_, items) = read(zip)?;
    let files = items.iter().filter(|i| !i.is_dir && i.parts.starts_with(inner));
    Ok(files.fold(FolderSize::default(), |sum, item| FolderSize { bytes: sum.bytes + item.size, files: sum.files + 1, ..sum }))
}

/// Copies, tells how far it is, and stops when asked.
struct Progress<'a> {
    stop: &'a AtomicBool,
    tell: &'a dyn Fn(u32),
    done: u64,
    total: u64,
    told: u32,
}

impl<'a> Progress<'a> {
    fn new(total: u64, stop: &'a AtomicBool, tell: &'a dyn Fn(u32)) -> Self {
        Self { stop, tell, done: 0, total, told: 0 }
    }

    fn check(&self) -> Result<(), Fail> {
        if self.stop.load(Ordering::Relaxed) { Err(Fail::Stopped) } else { Ok(()) }
    }

    fn copy(&mut self, from: &mut impl Read, to: &mut impl Write, what: &str) -> Result<u64, Fail> {
        let mut buffer = vec![0; 256 * 1024];
        let mut copied = 0;
        loop {
            self.check()?;
            let n = from.read(&mut buffer).map_err(said(what))?;
            if n == 0 {
                return Ok(copied);
            }
            to.write_all(&buffer[..n]).map_err(said(what))?;
            copied += n as u64;
            self.done += n as u64;
            let percent = (self.done * 100 / self.total.max(1)).min(100) as u32;
            if percent != self.told {
                self.told = percent;
                (self.tell)(percent);
            }
        }
    }
}

/// A folder to work in, next to where the result goes. It is gone at the end, whatever happened.
struct Workshop(PathBuf);

impl Workshop {
    fn new(dir: &Path) -> Result<Self, Fail> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let path = dir.join(format!(".reckoner-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).map_err(said("Cannot write to this folder"))?;
        Ok(Self(path))
    }
}

impl Drop for Workshop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `name` in `dir`, or "name (2)" and so on if that is taken.
fn free(dir: &Path, name: &str, is_dir: bool) -> PathBuf {
    let (stem, ending) = match name.rfind('.') {
        Some(dot) if dot > 0 && !is_dir => name.split_at(dot),
        _ => (name, ""),
    };
    let numbered = (2..).map(|n| dir.join(format!("{stem} ({n}){ending}")));
    std::iter::once(dir.join(name)).chain(numbered).find(|path| path.symlink_metadata().is_err()).unwrap()
}

/// Moves something finished to where it belongs. A virus scanner may still be looking at it, so it is tried a few times.
fn settle(from: &Path, dir: &Path, name: &str) -> Result<PathBuf, Fail> {
    let is_dir = from.is_dir();
    let mut tries = 0;
    loop {
        let to = free(dir, name, is_dir);
        match fs::rename(from, &to) {
            Ok(()) => return Ok(to),
            Err(_) if tries < 20 => tries += 1,
            Err(e) => return Err(said("Cannot put the files in place")(e)),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Windows notes on a file that it came from the internet, and warns before a program among them runs. What is unpacked
/// from such a ZIP has to carry the note on.
#[cfg(windows)]
mod origin {
    use std::path::{Path, PathBuf};

    fn note(path: &Path) -> PathBuf {
        let mut note = path.as_os_str().to_owned();
        note.push(":Zone.Identifier");
        note.into()
    }

    pub fn of(path: &Path) -> Option<Vec<u8>> {
        std::fs::read(note(path)).ok()
    }

    pub fn put(path: &Path, origin: &Option<Vec<u8>>) {
        if let Some(origin) = origin {
            // Not every disk can hold it.
            let _ = std::fs::write(note(path), origin);
        }
    }
}

#[cfg(not(windows))]
mod origin {
    pub fn of(_: &std::path::Path) -> Option<Vec<u8>> {
        None
    }
    pub fn put(_: &std::path::Path, _: &Option<Vec<u8>>) {}
}

fn write_item(archive: &mut ZipArchive<BufReader<File>>, item: &Item, to: &Path, origin: &Option<Vec<u8>>, progress: &mut Progress) -> Result<(), Fail> {
    let name = item.parts.join("/");
    if item.locked {
        return Err(Fail::Said("This ZIP is locked with a password.".into()));
    }
    let from = archive.by_index(item.index).map_err(|e| Fail::Said(format!("Cannot unpack {name}: {e}")))?;
    let mut file = File::create(to).map_err(said(&format!("Cannot write {name}")))?;
    // No more than it says it holds: a ZIP made to fill the disk says little and holds a lot.
    let copied = progress.copy(&mut from.take(item.size + 1), &mut file, &format!("Cannot unpack {name}"))?;
    if copied != item.size {
        return Err(Fail::Said(format!("This ZIP is damaged: {name} is not as long as it should be.")));
    }
    if let Some(modified) = item.modified {
        let _ = file.set_modified(modified.into());
    }
    drop(file);
    origin::put(to, origin);
    Ok(())
}

/// Unpacks what is picked (everything, if nothing is) next to the ZIP. Gives back what is there now.
fn extract(zip: &Path, picked: &[Vec<String>], own_folder: bool, stop: &AtomicBool, tell: &dyn Fn(u32)) -> Result<Vec<PathBuf>, Fail> {
    let (mut archive, items) = read(zip)?;
    let items: Vec<Item> = items.into_iter().filter(|i| picked.is_empty() || picked.iter().any(|p| i.parts.starts_with(p))).collect();
    if items.is_empty() {
        return Err(Fail::Said("There is nothing in this ZIP.".into()));
    }
    let dir = zip.parent().ok_or_else(|| Fail::Said("Cannot unpack here.".into()))?;
    let total = items.iter().map(|i| i.size).fold(0, u64::saturating_add);
    if fs4::available_space(dir).is_ok_and(|free| free < total) {
        return Err(Fail::Said("There is not enough room on this drive to unpack it.".into()));
    }
    // Something picked deep inside comes out by itself, without the folders it was in.
    let above = picked.first().map_or(0, |p| p.len() - 1);
    let origin = origin::of(zip);
    let workshop = Workshop::new(dir)?;
    let mut progress = Progress::new(total, stop, tell);
    for item in &items {
        progress.check()?;
        let to = workshop.0.join(item.parts[above..].iter().collect::<PathBuf>());
        let folder = if item.is_dir { &to } else { to.parent().unwrap() };
        fs::create_dir_all(folder).map_err(said("Cannot make a folder"))?;
        if !item.is_dir {
            write_item(&mut archive, item, &to, &origin, &mut progress)?;
        }
    }

    let mut tops: Vec<PathBuf> = fs::read_dir(&workshop.0).map_err(said("Cannot unpack"))?.flatten().map(|e| e.path()).collect();
    tops.sort();
    let name = zip.file_stem().map_or("Files".into(), |s| safe(&s.to_string_lossy()));
    // Not "photos" in "photos", if that is how it was packed.
    let has_own = tops.len() == 1 && tops[0].is_dir() && tops[0].file_name().is_some_and(|n| n.eq_ignore_ascii_case(&name));
    if own_folder && !has_own {
        return Ok(vec![settle(&workshop.0, dir, &name)?]);
    }
    tops.iter().map(|top| settle(top, dir, &top.file_name().unwrap().to_string_lossy())).collect()
}

/// Puts files and folders, all from one folder, in a new ZIP next to them.
fn compress(paths: &[PathBuf], stop: &AtomicBool, tell: &dyn Fn(u32)) -> Result<PathBuf, Fail> {
    let first = paths.first().ok_or_else(|| Fail::Said("Nothing is selected.".into()))?;
    let dir = first.parent().ok_or_else(|| Fail::Said("A whole drive cannot be put in a ZIP.".into()))?;
    if paths.iter().any(|path| path.parent() != Some(dir)) {
        return Err(Fail::Said("These are in different folders. Only files from one folder can go in a ZIP together.".into()));
    }
    let name = match paths {
        [one] if one.is_dir() => one.file_name(),
        [one] => one.file_stem(),
        _ => dir.file_name(),
    };
    let name = format!("{}.zip", name.map_or("Files".into(), |n| n.to_string_lossy()));

    let mut found = Vec::new();
    let mut total = 0u64;
    let mut left: Vec<PathBuf> = paths.iter().rev().cloned().collect();
    while let Some(path) = left.pop() {
        if stop.load(Ordering::Relaxed) {
            return Err(Fail::Stopped);
        }
        let what = format!("Cannot read {}", path.display());
        let meta = path.symlink_metadata().map_err(said(&what))?;
        if meta.is_dir() {
            for entry in fs::read_dir(&path).map_err(said(&what))? {
                left.push(entry.map_err(said(&what))?.path());
            }
        } else if !meta.is_file() {
            // Links could lead round in a circle.
            continue;
        }
        total += if meta.is_file() { meta.len() } else { 0 };
        found.push((path, meta));
    }

    let workshop = Workshop::new(dir)?;
    let made = workshop.0.join("new.zip");
    let bad = |e: zip::result::ZipError| Fail::Said(format!("Cannot write the ZIP: {e}"));
    let mut zip = ZipWriter::new(BufWriter::new(File::create(&made).map_err(said("Cannot write the ZIP"))?));
    let mut progress = Progress::new(total, stop, tell);
    for (path, meta) in found {
        progress.check()?;
        let inner = path.strip_prefix(dir).unwrap().components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        // The sizes of files this big need another way of writing them down.
        let mut options = SimpleFileOptions::default().large_file(meta.len() >= 0xF000_0000);
        if let Some(time) = meta.modified().ok().and_then(packed) {
            options = options.last_modified_time(time);
        }
        if meta.is_dir() {
            zip.add_directory(inner, options).map_err(bad)?;
        } else {
            let what = format!("Cannot read {}", path.display());
            let mut file = File::open(&path).map_err(said(&what))?;
            zip.start_file(inner, options).map_err(bad)?;
            progress.copy(&mut file, &mut zip, &what)?;
        }
    }
    zip.finish().map_err(bad)?.flush().map_err(said("Cannot write the ZIP"))?;
    settle(&made, dir, &name)
}

fn packed(time: SystemTime) -> Option<zip::DateTime> {
    let t: DateTime<Local> = time.into();
    zip::DateTime::from_date_and_time(t.year().try_into().ok()?, t.month() as u8, t.day() as u8, t.hour() as u8, t.minute() as u8, t.second() as u8).ok()
}

fn temp() -> PathBuf {
    std::env::temp_dir().join("reckoner")
}

/// A file from a ZIP, unpacked for looking at. It is read only: what is changed in it would not get into the ZIP.
fn unpacked(zip: &Path, inner: &[String]) -> Result<PathBuf, Fail> {
    let (mut archive, items) = read(zip)?;
    let item = items.iter().find(|i| !i.is_dir && i.parts == inner).ok_or_else(|| Fail::Said("That file is not in the ZIP.".into()))?;
    let mut hash = DefaultHasher::new();
    (zip, inner, fs::metadata(zip).and_then(|m| m.modified()).ok()).hash(&mut hash);
    let dir = temp().join(format!("{:016x}", hash.finish()));
    let to = dir.join(inner.last().unwrap());
    if fs::metadata(&to).is_ok_and(|m| m.len() == item.size) {
        return Ok(to);
    }
    fs::create_dir_all(&dir).map_err(said("Cannot unpack the file"))?;
    let workshop = Workshop::new(&dir)?;
    let made = workshop.0.join("file");
    write_item(&mut archive, item, &made, &origin::of(zip), &mut Progress::new(item.size, &AtomicBool::new(false), &|_| {}))?;
    if let Ok(meta) = made.metadata() {
        let mut rights = meta.permissions();
        rights.set_readonly(true);
        let _ = fs::set_permissions(&made, rights);
    }
    // Asked for twice at once, the other one may have been faster.
    fs::rename(&made, &to).or_else(|e| if to.is_file() { Ok(()) } else { Err(e) }).map_err(said("Cannot unpack the file"))?;
    Ok(to)
}

/// Where a file can be read: itself, or a copy if it is in a ZIP.
pub fn on_disk(path: String) -> Result<String, String> {
    match split(Path::new(&path)) {
        Some((zip, inner)) if !inner.is_empty() => match unpacked(&zip, &inner) {
            Ok(copy) => Ok(copy.to_string_lossy().into_owned()),
            Err(Fail::Said(why)) => Err(why),
            Err(Fail::Stopped) => Err("Stopped.".into()),
        },
        _ => Ok(path),
    }
}

/// Throws away the copies of a day ago and older.
pub fn clean() {
    let Ok(dirs) = fs::read_dir(temp()) else { return };
    for dir in dirs.flatten() {
        let old = dir.metadata().and_then(|m| m.modified()).is_ok_and(|m| m.elapsed().is_ok_and(|age| age > Duration::from_secs(24 * 3600)));
        if old {
            let _ = fs::remove_dir_all(dir.path());
        }
    }
}

/// None if it was called off.
fn answer<T>(done: Result<T, Fail>) -> Result<Option<T>, String> {
    match done {
        Ok(made) => Ok(Some(made)),
        Err(Fail::Stopped) => Ok(None),
        Err(Fail::Said(why)) => Err(why),
    }
}

fn text(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

#[tauri::command(async)]
pub fn file_on_disk(path: String) -> Result<String, String> {
    on_disk(path)
}

/// `picked` are paths inside the ZIP, all from one of its folders.
#[tauri::command]
pub async fn extract_zip(stops: tauri::State<'_, Stops>, id: u32, zip: String, picked: Vec<String>, own_folder: bool, progress: Channel<u32>) -> Result<Option<Vec<String>>, String> {
    let work = move |stop: &AtomicBool| {
        let picked: Vec<Vec<String>> = picked.iter().filter_map(|p| split(Path::new(p))).map(|(_, inner)| inner).filter(|p| !p.is_empty()).collect();
        extract(Path::new(&zip), &picked, own_folder, stop, &|percent| drop(progress.send(percent)))
    };
    answer(stops.run(id, work).await?).map(|made| made.map(|paths| paths.into_iter().map(text).collect()))
}

#[tauri::command]
pub async fn compress_files(stops: tauri::State<'_, Stops>, id: u32, paths: Vec<PathBuf>, progress: Channel<u32>) -> Result<Option<Vec<String>>, String> {
    let work = move |stop: &AtomicBool| compress(&paths, stop, &|percent| drop(progress.send(percent)));
    answer(stops.run(id, work).await?).map(|made| made.map(|path| vec![text(path)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("reckoner-zip-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn put(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            path
        }
        fn zip(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
            let path = self.0.join(name);
            let mut zip = ZipWriter::new(File::create(&path).unwrap());
            for (name, text) in files {
                zip.start_file(*name, SimpleFileOptions::default()).unwrap();
                zip.write_all(text.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
            path
        }
        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
            names.sort();
            names
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const GO: AtomicBool = AtomicBool::new(false);

    fn inner(path: &[&str]) -> Vec<String> {
        path.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn what_goes_in_comes_out_and_nothing_is_replaced() {
        let s = Scratch::new("round");
        s.put("Trip/one.txt", "one");
        s.put("Trip/Żółć/two.txt", &"two".repeat(100_000));
        fs::create_dir(s.0.join("Trip/empty")).unwrap();
        let told = std::cell::Cell::new(0);
        let zip = compress(&[s.0.join("Trip")], &GO, &|p| told.set(p)).unwrap();
        assert_eq!((zip.file_name().unwrap().to_str(), told.get()), (Some("Trip.zip"), 100));
        // It holds one folder of its own name, so there is no second one around it.
        let made = extract(&zip, &[], true, &GO, &|_| {}).unwrap();
        assert_eq!(made, [s.0.join("Trip (2)")]);
        assert_eq!(fs::read_to_string(made[0].join("Żółć/two.txt")).unwrap(), "two".repeat(100_000));
        assert!(made[0].join("empty").is_dir());
        let time = |p: &str| fs::metadata(s.0.join(p)).unwrap().modified().unwrap();
        let apart = time("Trip/one.txt").duration_since(time("Trip (2)/one.txt")).unwrap_or_else(|e| e.duration());
        assert!(apart <= Duration::from_secs(2), "{apart:?}");
        assert_eq!(compress(&[s.0.join("Trip")], &GO, &|_| {}).unwrap().file_name().unwrap(), "Trip (2).zip");
        assert_eq!(s.names(), ["Trip", "Trip (2)", "Trip (2).zip", "Trip.zip"]);
    }

    #[test]
    fn a_zip_is_listed_like_folders() {
        let s = Scratch::new("list");
        let zip = s.zip("a.zip", &[("b/c/d.txt", "1234"), ("b/e.txt", "12"), ("f.txt", "1")]);
        let names = |at: &[&str]| list(&zip, &inner(at)).unwrap().into_iter().map(|e| (e.name, e.is_dir, e.size)).collect::<Vec<_>>();
        assert_eq!(names(&[]), [("b".into(), true, 0), ("f.txt".into(), false, 1)]);
        assert_eq!(names(&["b"]), [("c".into(), true, 0), ("e.txt".into(), false, 2)]);
        assert!(list(&zip, &inner(&["nope"])).is_err());
        assert_eq!(size(&zip, &inner(&["b"])).unwrap(), FolderSize { bytes: 6, files: 2, skipped: 0 });
        assert_eq!(split(&zip.join("b").join("c")), Some((zip.clone(), inner(&["b", "c"]))));
        assert_eq!(split(&s.0), None);
        // A folder may be called that too.
        fs::create_dir(s.0.join("folder.zip")).unwrap();
        assert_eq!(split(&s.0.join("folder.zip")), None);
    }

    #[test]
    fn only_what_is_picked_comes_out() {
        let s = Scratch::new("pick");
        let zip = s.zip("a.zip", &[("b/c/d.txt", "1"), ("b/e.txt", "2"), ("b/ee.txt", "3")]);
        s.put("e.txt", "mine");
        let made = extract(&zip, &[inner(&["b", "c"]), inner(&["b", "e.txt"])], false, &GO, &|_| {}).unwrap();
        assert_eq!(made, [s.0.join("c"), s.0.join("e (2).txt")]);
        assert_eq!(fs::read_to_string(s.0.join("e.txt")).unwrap(), "mine");
        assert_eq!(s.names(), ["a.zip", "c", "e (2).txt", "e.txt"]);
    }

    #[test]
    fn nothing_gets_out_of_the_folder() {
        assert_eq!(parts("../../evil.txt"), None);
        assert_eq!(parts("a/..\\..\\evil.txt"), None);
        assert_eq!(parts("C:\\Windows\\x"), Some(inner(&["C_", "Windows", "x"])));
        assert_eq!(parts("/etc/x"), Some(inner(&["etc", "x"])));
        assert_eq!(parts("a/file.txt:stream"), Some(inner(&["a", "file.txt_stream"])));
        assert_eq!(parts("nul.txt"), Some(inner(&["_nul.txt"])));
        let s = Scratch::new("slip");
        fs::create_dir(s.0.join("in")).unwrap();
        let zip = s.zip("in/a.zip", &[("../evil.txt", "x"), ("good.txt", "y")]);
        extract(&zip, &[], false, &GO, &|_| {}).unwrap();
        assert_eq!(s.names(), ["in"]);
        assert!(s.0.join("in/good.txt").is_file());
    }

    #[test]
    fn a_stop_or_a_broken_zip_leaves_nothing_behind() {
        let s = Scratch::new("stop");
        let zip = s.zip("a.zip", &[("b.txt", "hello hello hello")]);
        assert!(matches!(extract(&zip, &[], true, &AtomicBool::new(true), &|_| {}), Err(Fail::Stopped)));
        assert!(matches!(compress(&[zip.clone()], &AtomicBool::new(true), &|_| {}), Err(Fail::Stopped)));
        let mut bytes = fs::read(&zip).unwrap();
        // Into the packed text, past the header and the name.
        bytes[38] ^= 0xff;
        fs::write(&zip, bytes).unwrap();
        assert!(matches!(extract(&zip, &[], true, &GO, &|_| {}), Err(Fail::Said(_))));
        s.put("not.zip", "not a zip");
        assert!(list(&s.0.join("not.zip"), &[]).is_err());
        assert_eq!(s.names(), ["a.zip", "not.zip"]);
    }

    #[test]
    fn a_file_is_unpacked_once_to_look_at_and_can_be_thrown_away() {
        let s = Scratch::new("look");
        let zip = s.zip("a.zip", &[("b/c.txt", "hello")]);
        #[cfg(windows)]
        fs::write(format!("{}:Zone.Identifier", zip.display()), "[ZoneTransfer]\r\nZoneId=3").unwrap();
        let path = text(zip.join("b").join("c.txt"));
        let copy = on_disk(path.clone()).unwrap();
        assert_eq!(fs::read_to_string(&copy).unwrap(), "hello");
        assert!(fs::metadata(&copy).unwrap().permissions().readonly());
        #[cfg(windows)]
        assert!(fs::read_to_string(format!("{copy}:Zone.Identifier")).unwrap().contains("ZoneId=3"));
        assert_eq!(on_disk(path).unwrap(), copy);
        fs::remove_dir_all(Path::new(&copy).parent().unwrap()).unwrap();
        assert_eq!(on_disk(text(zip.clone())).unwrap(), text(zip));
    }
}
