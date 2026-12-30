//! Instrumentation for explicit benchmark builds only. No desktop content is recorded.
use crate::{Bar, dynamics::Activity};
use gpui::{Context, Window};
use std::{
    cell::RefCell,
    fs::File,
    io::Write,
    time::{Duration, Instant},
};
thread_local! {static TRACE:RefCell<Option<(File,Instant)>>=const{RefCell::new(None)};}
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
pub fn start(window: &mut Window, cx: &mut Context<Bar>) {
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
    let motion = std::env::args().any(|a| a == "--bench-motion");
    if !motion && !std::env::args().any(|a| a == "--bench-idle") {
        return;
    }
    let path =
        std::path::PathBuf::from(std::env::var_os("RUSTBAR_TRACE").expect("trace directory"));
    let mut trace = File::create(path.join("frames.csv")).unwrap();
    writeln!(trace, "elapsed_ns,tree_ns,tucked").unwrap();
    TRACE.set(Some((trace, Instant::now())));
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
                    let awake = if target > Instant::now() {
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
                    let requested = slot;
                    let result = cx
                        .update(|window, cx| {
                            let before = Instant::now();
                            let _ = bar.update(cx, |s, cx| {
                                match phase {
                                    0 => {
                                        let pos = 3.
                                            - 3. * (slot as f32 * std::f32::consts::TAU / 120.)
                                                .cos();
                                        s.tools.lens.point(pos.round() as usize, pos - pos.round());
                                    }
                                    1 => {
                                        if s.tools.island.page.is_none() {
                                            s.select_live_activity(Activity::Live);
                                            s.place()
                                        }
                                        let wide = slot / 60 % 2 == 0;
                                        if wide != s.tools.island.wide {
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
                }
            }
            let mut file = File::create(path.join("motion.csv")).unwrap();
            writeln!(file, "phase,slot,start_ns,draw_ns,wake_ns").unwrap();
            for (phase, slot, start, draw, wake) in rows {
                writeln!(file, "{phase},{slot},{start},{draw},{wake}").unwrap()
            }
            drop(file);
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
}
