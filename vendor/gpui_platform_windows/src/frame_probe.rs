//! RustBar diagnostic build only. One native benchmark window per process.
//! The hot path writes no files and the trace contains no desktop content.
use std::sync::{Mutex, OnceLock};
use windows::Win32::System::Performance::QueryPerformanceCounter;

type Event = (i64, &'static str);
static TRACE: OnceLock<Mutex<Vec<Event>>> = OnceLock::new();

pub fn start() {
    TRACE.get_or_init(|| Mutex::new(Vec::with_capacity(24576)));
}

pub(crate) fn record(stage: &'static str) {
    if let Some(trace) = TRACE.get() {
        let mut stamp = 0;
        if unsafe { QueryPerformanceCounter(&mut stamp) }.is_ok() {
            let mut rows = trace.lock().unwrap();
            if rows.len() < rows.capacity() {
                rows.push((stamp, stage));
            }
        }
    }
}

pub fn finish() -> Vec<Event> {
    let mut rows = std::mem::take(&mut *TRACE.get().unwrap().lock().unwrap());
    rows.sort_unstable_by_key(|r| r.0);
    rows
}
