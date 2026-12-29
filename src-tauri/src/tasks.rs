//! What is running on this computer, and how much it takes.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Nothing is watched until somebody asks for the first time.
#[derive(Default)]
pub struct Watch(Mutex<Option<Watched>>);

/// For the widgets, which look at other times than the task manager.
#[derive(Default)]
pub struct LoadWatch(Watch);

/// Kept between looks: how busy something is can only be told from two of them.
struct Watched {
    system: System,
    at: Instant,
    /// By number and time of start.
    before: HashMap<(u32, u64), Used>,
    /// How long the cores have had nothing to do, in milliseconds.
    idle: Option<f64>,
}

/// What a task has used since it started, but for the memory: that is now.
#[derive(Clone, Copy, Default)]
struct Used {
    /// Of one core, in milliseconds.
    busy: f64,
    memory: u64,
    disk: u64,
}

impl Watched {
    fn new() -> Result<Self, String> {
        let system = System::new().map_err(|e| format!("Cannot see what is running: {e}"))?;
        Ok(Self { system, at: Instant::now(), before: HashMap::new(), idle: None })
    }
}

impl Watch {
    fn with<T>(&self, work: impl FnOnce(&mut Watched) -> T) -> Result<T, String> {
        let mut watched = self.0.lock().unwrap();
        if watched.is_none() {
            *watched = Some(Watched::new()?);
        }
        Ok(work(watched.as_mut().unwrap()))
    }
}

#[derive(Serialize)]
pub struct Task {
    pid: u32,
    /// When it started. Numbers are given out again, so this tells one task from a later one.
    start: u64,
    name: String,
    /// The program, if this person may know.
    path: Option<String>,
    /// Of the whole computer, in percent.
    cpu: f32,
    memory: u64,
    /// Bytes read and written each second.
    disk: u64,
}

/// The computer as a whole.
#[derive(Serialize)]
pub struct Load {
    cpu: f32,
    memory: u64,
    memory_total: u64,
}

#[derive(Serialize)]
pub struct Tasks {
    cpu: f32,
    memory: u64,
    memory_total: u64,
    tasks: Vec<Task>,
}

/// What each task used, by its number. Windows tells a program without special rights little about other people's tasks
/// and its own services when asked one by one, but has this list of all of them for everybody.
#[cfg(windows)]
fn used(_: &System) -> HashMap<u32, Used> {
    use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};

    /// SYSTEM_PROCESS_INFORMATION, whose official description leaves out most names.
    #[repr(C)]
    struct Item {
        next: u32,
        threads: u32,
        /// The memory no other task shares, which is what Windows' own task manager shows.
        private_memory: i64,
        faults: u32,
        most_threads: u32,
        cycles: u64,
        created: i64,
        user: i64,
        kernel: i64,
        name: (u16, u16, *const u16),
        priority: i32,
        pid: usize,
        parent: usize,
        handles: u32,
        session: u32,
        key: usize,
        /// Sizes in virtual memory.
        space: [usize; 2],
        page_faults: u32,
        /// Working set, quotas and page file.
        sizes: [usize; 9],
        /// How many reads, writes and others.
        counts: [i64; 3],
        read: i64,
        written: i64,
        other: i64,
    }

    // Of 8 bytes each, so that the items are aligned.
    let mut list = vec![0u64; 64 * 1024];
    loop {
        let mut len = 0;
        // SAFETY: Windows gets the true size of the list.
        let done = unsafe { NtQuerySystemInformation(SystemProcessInformation, list.as_mut_ptr().cast(), (list.len() * 8) as u32, &mut len) };
        if done.is_ok() {
            break;
        }
        // Too small. New tasks may start before the next try, so ask for more than it said.
        if len as usize <= list.len() * 8 {
            return HashMap::new();
        }
        list = vec![0; len as usize / 8 + 16 * 1024];
    }
    let mut found = HashMap::new();
    let mut at = 0;
    while at + size_of::<Item>() <= list.len() * 8 {
        // SAFETY: just checked to be inside the list, and each item says where the next one is.
        let item = unsafe { &*list.as_ptr().cast::<u8>().add(at).cast::<Item>() };
        // Times are in units of 100 nanoseconds.
        let used = Used { busy: (item.user + item.kernel) as f64 / 10_000.0, memory: item.private_memory as u64, disk: (item.read + item.written) as u64 };
        found.insert(item.pid as u32, used);
        if item.next == 0 {
            break;
        }
        at += item.next as usize;
    }
    found
}

#[cfg(not(windows))]
fn used(system: &System) -> HashMap<u32, Used> {
    let of = |process: &sysinfo::Process| {
        let disk = process.disk_usage();
        Used { busy: process.accumulated_cpu_time() as f64, memory: process.memory(), disk: disk.total_read_bytes + disk.total_written_bytes }
    };
    system.processes().iter().map(|(pid, process)| (pid.as_u32(), of(process))).collect()
}

fn cores() -> f64 {
    std::thread::available_parallelism().map_or(1, |n| n.get()) as f64
}

/// How busy all of the computer was in the last `seconds`, in percent.
fn whole(system: &System, used: &HashMap<u32, Used>, idle: &mut Option<f64>, seconds: f64) -> f32 {
    // Number 0 is no task: it stands for the time in which nothing is done. What Windows' counter of idle time says, which
    // sysinfo goes by, is far too low on a processor that keeps changing its speed.
    let Some(now) = used.get(&0).filter(|_| cfg!(windows)) else { return system.global_cpu_usage() };
    let share = idle.map_or(1.0, |then| (now.busy - then) / (seconds * 1000.0 * cores()));
    *idle = Some(now.busy);
    (100.0 * (1.0 - share)).clamp(0.0, 100.0) as f32
}

fn look_at_load(watched: &mut Watched) -> Load {
    let Watched { system, at, idle, .. } = watched;
    if !cfg!(windows) {
        system.refresh_cpu_usage();
    }
    system.refresh_memory();
    let used = if cfg!(windows) { used(system) } else { HashMap::new() };
    let seconds = at.elapsed().as_secs_f64().max(0.001);
    *at = Instant::now();
    Load { cpu: whole(system, &used, idle, seconds), memory: system.used_memory(), memory_total: system.total_memory() }
}

fn look(watched: &mut Watched) -> Tasks {
    let Watched { system, at, before, idle } = watched;
    if !cfg!(windows) {
        system.refresh_cpu_usage();
    }
    system.refresh_memory();
    let mut what = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    if !cfg!(windows) {
        what = what.with_cpu().with_memory().with_disk_usage();
    }
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, what);
    let cores = cores();
    let used = used(system);
    let seconds = at.elapsed().as_secs_f64().max(0.001);
    *at = Instant::now();
    let cpu = whole(system, &used, idle, seconds);
    let mut after = HashMap::new();
    let tasks = system
        .processes()
        .iter()
        .filter(|(pid, _)| pid.as_u32() != 0)
        .map(|(pid, process)| {
            let now = used.get(&pid.as_u32()).copied().unwrap_or_default();
            let key = (pid.as_u32(), process.start_time());
            // Seen for the first time: nothing to compare with yet.
            let then = before.get(&key).copied().unwrap_or(now);
            after.insert(key, now);
            Task {
                pid: pid.as_u32(),
                start: process.start_time(),
                name: process.name().to_string_lossy().into_owned(),
                path: process.exe().map(|path| path.to_string_lossy().into_owned()),
                cpu: ((now.busy - then.busy).max(0.0) / (seconds * 1000.0 * cores) * 100.0) as f32,
                memory: now.memory,
                disk: (now.disk.saturating_sub(then.disk) as f64 / seconds) as u64,
            }
        })
        .collect();
    *before = after;
    Tasks { cpu, memory: system.used_memory(), memory_total: system.total_memory(), tasks }
}

#[tauri::command(async)]
pub fn tasks(watch: tauri::State<'_, Watch>) -> Result<Tasks, String> {
    watch.with(look)
}

#[tauri::command(async)]
pub fn load(watch: tauri::State<'_, LoadWatch>) -> Result<Load, String> {
    watch.0.with(look_at_load)
}

/// Windows stops with a blue screen, or signs the person out, when one of these ends.
const VITAL: [&str; 10] =
    ["system", "registry", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "lsaiso.exe", "svchost.exe"];

#[derive(Deserialize)]
pub struct Which {
    pid: u32,
    start: u64,
}

fn end(system: &mut System, which: &[Which]) -> Result<(), String> {
    let pids: Vec<Pid> = which.iter().map(|w| Pid::from_u32(w.pid)).collect();
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&pids), true, ProcessRefreshKind::nothing());
    let mut kept = Vec::new();
    for (pid, which) in pids.iter().zip(which) {
        // Gone by itself, or its number now belongs to something else: nothing to do.
        let Some(process) = system.process(*pid).filter(|p| p.start_time() == which.start) else { continue };
        let name = process.name().to_string_lossy().into_owned();
        if VITAL.contains(&name.to_lowercase().as_str()) {
            kept.push(format!("{name} (Windows needs it)"));
        } else if !process.kill() {
            kept.push(name);
        }
    }
    kept.dedup();
    if kept.is_empty() { Ok(()) } else { Err(format!("Could not end {}.", kept.join(", "))) }
}

#[tauri::command(async)]
pub fn end_tasks(watch: tauri::State<'_, Watch>, which: Vec<Which>) -> Result<(), String> {
    watch.with(|watched| end(&mut watched.system, &which))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_how_busy_the_computer_is() {
        let watch = Watch::default();
        watch.with(look_at_load).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(400));
        let load = watch.with(look_at_load).unwrap();
        assert!((0.0..=100.0).contains(&load.cpu), "{}", load.cpu);
        assert!(load.memory > 0 && load.memory < load.memory_total);
        println!("{:.1}% busy, {} of {} MB", load.cpu, load.memory >> 20, load.memory_total >> 20);
    }

    #[test]
    fn sees_itself_and_the_memory() {
        let mut watched = Watched::new().unwrap();
        look(&mut watched);
        // One core kept busy for a while.
        let since = Instant::now();
        while since.elapsed().as_millis() < 400 {
            std::hint::black_box(0);
        }
        let seen = look(&mut watched);
        assert!(seen.memory > 0 && seen.memory < seen.memory_total);
        let me = seen.tasks.iter().find(|t| t.pid == std::process::id()).unwrap();
        assert!(me.memory > 0 && me.path.is_some());
        let of_one_core = me.cpu * cores() as f32;
        assert!(of_one_core > 25.0, "{of_one_core}");
        assert!(seen.cpu + 1.0 > me.cpu && seen.cpu <= 100.0);
    }

    #[test]
    #[cfg(windows)]
    fn sees_what_the_tasks_of_windows_take() {
        let seen = look(&mut Watched::new().unwrap());
        let of_windows = seen.tasks.iter().find(|t| t.name.eq_ignore_ascii_case("csrss.exe")).unwrap();
        assert!(of_windows.memory > 0);
    }

    #[test]
    #[cfg(windows)]
    fn ends_only_the_very_task_that_was_meant() {
        let mut child = std::process::Command::new("ping").args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let mut watched = Watched::new().unwrap();
        let start = look(&mut watched).tasks.iter().find(|t| t.pid == child.id()).unwrap().start;
        end(&mut watched.system, &[Which { pid: child.id(), start: start + 5 }]).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        end(&mut watched.system, &[Which { pid: child.id(), start }]).unwrap();
        assert!(!child.wait().unwrap().success());
        // Only looked up by name, never tried.
        let vital = look(&mut watched).tasks.into_iter().find(|t| t.name.eq_ignore_ascii_case("svchost.exe")).unwrap();
        assert!(end(&mut watched.system, &[Which { pid: vital.pid, start: vital.start }]).unwrap_err().contains("Windows needs it"));
    }
}
