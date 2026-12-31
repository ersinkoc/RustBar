//! Instrumentation for explicit benchmark builds only. No desktop content is recorded.
use crate::{Bar, dynamics::Activity};
use gpui::{Context, Window};
use std::{
    cell::RefCell,
    fs::File,
    io::Write,
    time::{Duration, Instant},
};
thread_local! {static TRACE:RefCell<Option<(std::io::BufWriter<File>,Instant)>>=const{RefCell::new(None)};}
pub fn frame(t: Instant, hidden: bool) {
    TRACE.with_borrow_mut(|v| {
        if let Some((file, start)) = v {
            let ns = t.saturating_duration_since(*start).as_nanos();
            let _ = writeln!(file, "{ns},{},{}", t.elapsed().as_nanos(), u8::from(hidden));
        }
    });
}
pub fn fixed_hidden() -> bool {
    static HIDDEN: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::env::args().any(|a| a == "--bench-idle")
            && std::env::args().any(|a| a == "--auto-hide")
    });
    *HIDDEN
}
// The benchmark used to occupy a new pooled executor job on every deadline.
// A single cancellable worker waits on absolute targets. It never spins or
// changes system timer resolution. Production uses GPUI compositor callbacks.
struct Pacer {
    targets: std::sync::mpsc::SyncSender<Instant>,
    wakes: async_channel::Receiver<Instant>,
}
impl Pacer {
    fn new() -> Self {
        use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*};
        let (targets, queue) = std::sync::mpsc::sync_channel::<Instant>(1);
        let (notify, wakes) = async_channel::bounded(1);
        std::thread::Builder::new()
            .name("frame-clock".into())
            .spawn(move || {
                // Keep the clock ahead of ordinary background work during the benchmark.
                unsafe {
                    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
                }
                let timer = unsafe {
                    CreateWaitableTimerExW(
                        std::ptr::null(),
                        std::ptr::null(),
                        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                        TIMER_ALL_ACCESS,
                    )
                };
                for target in queue {
                    let remaining = target.saturating_duration_since(Instant::now());
                    if !remaining.is_zero() {
                        let due = -(remaining.as_nanos().div_ceil(100) as i64);
                        let waited = !timer.is_null()
                            && unsafe {
                                SetWaitableTimer(timer, &due, 0, None, std::ptr::null(), 0) != 0
                                    && WaitForSingleObject(timer, 100) == 0
                            };
                        if !waited || Instant::now() < target {
                            std::thread::sleep(target.saturating_duration_since(Instant::now()))
                        }
                    }
                    if notify.send_blocking(Instant::now()).is_err() {
                        break;
                    }
                }
                if !timer.is_null() {
                    unsafe {
                        CloseHandle(timer);
                    }
                }
            })
            .expect("start deadline worker");
        Self { targets, wakes }
    }
    fn arm(&self, target: Instant) {
        self.targets
            .try_send(target)
            .expect("one outstanding deadline");
    }
    async fn wait(&self) -> Instant {
        self.wakes.recv().await.expect("frame clock stopped")
    }
}

fn exercise(s: &mut Bar, phase: usize, slot: usize) {
    match phase {
        0 => {
            let pos = 3. - 3. * (slot as f32 * std::f32::consts::TAU / 120.).cos();
            s.tools.lens.point(pos.round() as usize, pos - pos.round());
        }
        1 => {
            let wide = slot / 60 % 2 == 0;
            if s.tools.island.page.is_none() {
                s.open_activity(Activity::Live, wide)
            } else if wide != s.tools.island.wide {
                s.size_island(wide)
            }
        }
        _ => {
            let page = Activity::ALL[(slot / 60) % 8];
            if s.tools.island.page != Some(page) {
                s.select_live_activity(page)
            }
        }
    }
}

// This path has no forced draws or pacing worker. Each tick comes from a
// compositor callback. Retain the timing rows in memory until the run ends.
struct NativeRun {
    bar: gpui::WeakEntity<Bar>,
    start: Option<Instant>,
    samples: Vec<(usize, u128, i64)>,
}
impl NativeRun {
    fn schedule(mut self, window: &Window) {
        window.on_next_frame(move |window, cx| {
            let now = Instant::now();
            unsafe extern "system" {
                fn QueryPerformanceCounter(value: *mut i64) -> i32;
            }
            let mut qpc = 0;
            unsafe {
                QueryPerformanceCounter(&mut qpc);
            }
            let elapsed = now.duration_since(*self.start.get_or_insert(now));
            let slot = (elapsed.as_nanos() * 120 / 1_000_000_000) as usize;
            if slot >= 1440 {
                let path = std::path::PathBuf::from(std::env::var_os("RUSTBAR_TRACE").unwrap());
                let mut out =
                    std::io::BufWriter::new(File::create(path.join("native.csv")).unwrap());
                writeln!(out, "phase,callback_ns,qpc").unwrap();
                for (scene, ns, tick) in self.samples {
                    writeln!(out, "{scene},{ns},{tick}").unwrap()
                }
                out.flush().unwrap();
                let mut events =
                    std::io::BufWriter::new(File::create(path.join("pipeline.csv")).unwrap());
                writeln!(events, "qpc,stage").unwrap();
                for (stamp, stage) in gpui_platform_windows::frame_probe::finish() {
                    writeln!(events, "{stamp},{stage}").unwrap();
                }
                events.flush().unwrap();
                if *MARKED {
                    PAINTS.with_borrow(|paints| {
                        let mut file =
                            std::io::BufWriter::new(File::create(path.join("paint.csv")).unwrap());
                        writeln!(file, "id,qpc").unwrap();
                        for (id, qpc) in paints {
                            writeln!(file, "{id},{qpc}").unwrap();
                        }
                        file.flush().unwrap();
                    });
                    cx.spawn(async move |cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(300))
                            .await;
                        cx.update(|app| app.quit());
                    })
                    .detach();
                } else {
                    cx.quit();
                }
                return;
            }
            self.samples.push((slot / 480, elapsed.as_nanos(), qpc));
            if *MARKED {
                SEQUENCE.set(self.samples.len() as u16);
            }
            let _ = self.bar.update(cx, |bar, cx| {
                exercise(bar, slot / 480, slot % 480);
                cx.notify()
            });
            self.schedule(window);
        });
    }
}
pub fn start(window: &mut Window, cx: &mut Context<Bar>) {
    if std::env::args().any(|a| a == "--bench-meter") {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(16))
                .await;
            let count = this
                .update(cx, |bar, _| {
                    let m = bar.tools.island.meter.as_ref().expect("Missing meter");
                    assert!(m.finished && !m.pending && m.count() > 0 && m.p95 <= m.peak);
                    eprintln!(
                        "Meter intervals={} late={} peak_ns={} p95_ns={} hz={}",
                        m.count(),
                        m.late,
                        m.peak,
                        m.p95,
                        m.hz
                    );
                    m.count()
                })
                .unwrap();
            cx.background_executor().timer(Duration::from_secs(1)).await;
            this.update(cx, |bar, _| {
                let m = bar.tools.island.meter.as_ref().unwrap();
                assert_eq!(m.count(), count);
                assert!(!m.pending);
                eprintln!("Completed meter stopped sampling");
            })
            .unwrap();
            cx.update(|app| app.quit());
        })
        .detach();
        return;
    }
    if std::env::args().any(|a| a == "--bench-reentry") {
        use crate::BarTick;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let mut other = cx.clone();
            let calls = std::cell::Cell::new(0);
            let mut tick =
                std::pin::pin!(this.apply_tick(&mut other, |_, _| calls.set(calls.get() + 1)));
            // Poll inside a real GPUI dispatch while the mutable application borrow is held.
            this.update_in(cx, |_, _, _| {
                let mut task = std::task::Context::from_waker(std::task::Waker::noop());
                assert!(tick.as_mut().poll(&mut task).is_pending());
                assert_eq!(calls.get(), 0);
            })
            .unwrap();
            tick.await.unwrap();
            assert_eq!(calls.get(), 1);
            eprintln!("Deferred GPUI tick delivered exactly once");
            cx.update(|app| app.quit());
        })
        .detach();
        return;
    }
    if std::env::args().any(|a| a == "--bench-native") {
        gpui_platform_windows::frame_probe::start();
        let bar = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                cx.background_executor().timer(Duration::from_secs(3)).await;
                let _ = cx.update(|window, _| {
                    NativeRun {
                        bar,
                        start: None,
                        samples: Vec::with_capacity(1800),
                    }
                    .schedule(window);
                });
            })
            .detach();
        return;
    }
    let motion = std::env::args().any(|a| a == "--bench-motion");
    if !motion && !std::env::args().any(|a| a == "--bench-idle") {
        return;
    }
    let path =
        std::path::PathBuf::from(std::env::var_os("RUSTBAR_TRACE").expect("trace directory"));
    let mut trace = File::create(path.join("frames.csv")).unwrap();
    writeln!(trace, "elapsed_ns,tree_ns,tucked").unwrap();
    TRACE.set(Some((
        std::io::BufWriter::with_capacity(if motion { 128 * 1024 } else { 0 }, trace),
        Instant::now(),
    )));
    if fixed_hidden() {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update(cx, |bar, cx| {
                bar.tools.tucked = true;
                bar.place();
                cx.notify()
            });
        })
        .detach();
    }
    if !motion {
        return;
    }
    let bar = cx.weak_entity();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let pacer = Pacer::new();
            let legacy = std::env::args().any(|a| a == "--pool-clock");
            let mut rows = Vec::with_capacity(1440);
            let hz = if std::env::args().any(|a| a == "--bench-60") {
                60.
            } else {
                120.
            };
            for phase in 0..3 {
                let start = Instant::now();
                let mut slot = 0;
                while slot < 480 {
                    let target = start + Duration::from_secs_f64(slot as f64 / hz);
                    let awake = if !legacy {
                        if slot == 0 { start } else { pacer.wait().await }
                    } else if target > Instant::now() {
                        cx.background_executor()
                            .spawn(async move {
                                std::thread::sleep(
                                    target.saturating_duration_since(Instant::now()),
                                );
                                Instant::now()
                            })
                            .await
                    } else {
                        Instant::now()
                    };
                    // Arm the next timer before constructing the current frame.
                    // Only one deadline can be pending. Drain it on a skipped slot.
                    let armed = !legacy && slot + 1 < 480;
                    if armed {
                        pacer.arm(start + Duration::from_secs_f64((slot + 1) as f64 / hz));
                    }
                    let requested = slot;
                    let result = cx
                        .update(|window, cx| {
                            let before = Instant::now();
                            let _ = bar.update(cx, |s, cx| {
                                exercise(s, phase, slot);
                                cx.notify()
                            });
                            window.refresh();
                            window.draw(cx).clear(cx);
                            (
                                before.duration_since(start).as_nanos(),
                                before.elapsed().as_nanos(),
                            )
                        })
                        .unwrap();
                    rows.push((
                        phase,
                        requested,
                        result.0,
                        result.1,
                        awake.duration_since(start).as_nanos(),
                    ));
                    slot = (slot + 1).max((start.elapsed().as_secs_f64() * hz).floor() as usize);
                    if armed && slot > requested + 1 {
                        pacer.wait().await;
                        if slot < 480 {
                            pacer.arm(start + Duration::from_secs_f64(slot as f64 / hz));
                        }
                    }
                }
            }
            let mut file = File::create(path.join("motion.csv")).unwrap();
            writeln!(file, "phase,slot,start_ns,draw_ns,wake_ns").unwrap();
            for (phase, slot, start, draw, wake) in rows {
                writeln!(file, "{phase},{slot},{start},{draw},{wake}").unwrap()
            }
            drop(file);
            TRACE.set(None);
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
}

pub fn dashboard_scale() -> Option<f32> {
    static SCALE: std::sync::LazyLock<Option<f32>> = std::sync::LazyLock::new(|| {
        if !std::env::args().any(|a| a == "--visual-test") {
            return None;
        }
        std::env::args().find_map(|s| match s.as_str() {
            "--layout-100" => Some(1.),
            "--layout-150" => Some(1.5),
            "--layout-200" => Some(2.),
            _ => None,
        })
    });
    *SCALE
}
thread_local! {static CONTROLS:RefCell<[Option<gpui::Bounds<gpui::Pixels>>;3]>=const{RefCell::new([None;3])};}
pub fn record_control(i: usize, bounds: gpui::Bounds<gpui::Pixels>, w: &Window) {
    if Some(w.scale_factor()) == dashboard_scale() {
        CONTROLS.with_borrow_mut(|v| v[i] = Some(bounds))
    }
}
pub fn verify_controls(w: &Window, scale: f32, width: u32, height: u32) {
    let viewport = gpui::size(
        gpui::px(width as f32 / scale),
        gpui::px(height as f32 / scale),
    );
    assert_eq!(viewport.width, gpui::px(1360. - scale * 320.));
    assert_eq!(viewport.height, gpui::px(650.));
    assert_eq!(scale, w.scale_factor());
    assert!(f32::from(viewport.width) < 1100.);
    CONTROLS.with_borrow(|items| {
        let rects = items.map(|b| b.expect("Dashboard control missing"));
        for (i, b) in rects.iter().enumerate() {
            assert!(
                b.left() >= gpui::px(0.)
                    && b.top() >= gpui::px(0.)
                    && b.right() <= viewport.width
                    && b.bottom() <= viewport.height
            );
            assert!(b.size.width >= gpui::px(32.) && b.size.height >= gpui::px(32.));
            assert!(rects[..i].iter().all(|other| !other.intersects(b)));
            eprintln!(
                "Verified {} at scale {scale} in {viewport:?}: {b:?}",
                ["search", "edit", "close"][i]
            );
        }
    })
}

static MARKED: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::args().any(|a| a == "--output-marker"));
thread_local! {static PAINTS:std::cell::RefCell<Vec<(u16,i64)>>=std::cell::RefCell::new(Vec::with_capacity(1800));}
thread_local! {static SEQUENCE:std::cell::Cell<u16>=const{std::cell::Cell::new(0)};}

// The reader samples only this 96 x 24 test strip. The payload carries
// a start pattern and the entire word has a complement for tear rejection.
pub fn output_marker() -> Option<impl gpui::IntoElement> {
    use gpui::{prelude::*, *};
    let seq = SEQUENCE.get();
    if seq == 0 {
        return None;
    }
    let word = 0xa000 | (seq & 0x0fff);
    let code = u32::from(word) | (u32::from(!word) << 16);
    Some(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                unsafe extern "system" {
                    fn QueryPerformanceCounter(value: *mut i64) -> i32;
                }
                let mut stamp = 0;
                unsafe {
                    QueryPerformanceCounter(&mut stamp);
                }
                PAINTS.with_borrow_mut(|p| p.push((seq, stamp)));
                for i in 0..32 {
                    let origin = bounds.origin + point(px(i as f32 * 3.), px(0.));
                    window.paint_quad(fill(
                        Bounds::new(origin, size(px(3.), px(24.))),
                        rgb(if code & (1 << i) != 0 {
                            0xeeeeee
                        } else {
                            0x101010
                        }),
                    ));
                }
            },
        )
        .absolute()
        .left(px(492.))
        .bottom(px(22.))
        .w(px(96.))
        .h(px(24.)),
    )
}

pub fn placement(stage: &'static str) {
    gpui_platform_windows::frame_probe::record(stage);
}
