//! RustBar diagnostic build only. One native benchmark window per process.
//! The hot path writes no files and the trace contains no desktop content.
use std::sync::{OnceLock,atomic::{AtomicUsize,Ordering}};
use windows::Win32::System::{Performance::QueryPerformanceCounter,Threading::GetCurrentThreadId};

type Event = (i64, &'static str);
struct Trace {
    next: AtomicUsize,
    events: Box<[OnceLock<(Event,u32)>]>,
}
static TRACE: OnceLock<Trace> = OnceLock::new();

pub fn start() {
    TRACE.get_or_init(|| Trace {
        next: AtomicUsize::new(0),
        events: (0..65536).map(|_|OnceLock::new()).collect(),
    });
}

// One slot per event. Neither producer can block the other while descheduled.
pub fn record(stage: &'static str) {
    if let Some(trace) = TRACE.get() {
        let mut stamp = 0;
        if unsafe { QueryPerformanceCounter(&mut stamp) }.is_ok() {
            let index = trace.next.fetch_add(1,Ordering::Relaxed);
            if let Some(slot) = trace.events.get(index) {
                let _ = slot.set(((stamp,stage),unsafe { GetCurrentThreadId() }));
            }
        }
    }
}

pub fn finish() -> Vec<Event> {
    let trace=TRACE.get().unwrap();
    let count=trace.next.load(Ordering::Acquire);
    assert!(count <= trace.events.len(), "Frame trace exhausted");
    let mut rows=Vec::with_capacity(count);
    let mut ui=None;
    let mut clock=None;
    for slot in &trace.events[..count] {
        if let Some(&(event,thread))=slot.get(){
            match event.1 {
                "wake"=>clock=Some(thread),
                "dispatch"=>ui=Some(thread),
                _=>{}
            }
            rows.push(event);
        }
    }
    if let (Some(ui),Some(clock),Some(dir))=(ui,clock,std::env::var_os("RUSTBAR_TRACE")){
        // Machine-local correlation only. Never include thread IDs in reports.
        std::fs::write(std::path::PathBuf::from(dir).join("threads.txt"),format!("{ui} {clock}")).unwrap();
    }
    rows.sort_unstable_by_key(|r| r.0);
    rows
}
