//! Work that can be called off while it runs, by the number the page gave it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Stops(Mutex<HashMap<u32, Arc<AtomicBool>>>);

impl Stops {
    /// Runs `work` off the page's own thread. It should look at the flag now and then, and give up once it is set.
    pub async fn run<T: Send + 'static>(&self, id: u32, work: impl FnOnce(&AtomicBool) -> T + Send + 'static) -> Result<T, String> {
        let stop = Arc::new(AtomicBool::new(false));
        self.0.lock().unwrap().insert(id, stop.clone());
        let done = tauri::async_runtime::spawn_blocking(move || work(&stop)).await;
        self.0.lock().unwrap().remove(&id);
        done.map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn stop_work(stops: tauri::State<'_, Stops>, id: u32) {
    if let Some(stop) = stops.0.lock().unwrap().get(&id) {
        stop.store(true, Ordering::Relaxed);
    }
}
