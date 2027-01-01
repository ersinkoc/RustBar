//! Optional task strips. Only the main window runs the tray and data collectors.
use super::*;
use crate::desktop::Screen;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::Arc;
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

// Windows can relocate an existing popup during a DPI or topology change.
fn align_client(hwnd: HWND, initial: bool, (x, y, w, h): (i32, i32, i32, i32)) {
    unsafe {
        use windows::Win32::Foundation::{POINT, RECT};
        use windows::Win32::Graphics::Gdi::ClientToScreen;

        let mut outer = RECT::default();
        let mut inner = RECT::default();
        let mut origin = POINT::default();
        let (dx, dy, dw, dh) = if GetWindowRect(hwnd, &mut outer).is_ok()
            && GetClientRect(hwnd, &mut inner).is_ok()
            && ClientToScreen(hwnd, &mut origin).as_bool()
        {
            (
                origin.x - outer.left,
                origin.y - outer.top,
                outer.right - outer.left - inner.right,
                outer.bottom - outer.top - inner.bottom,
            )
        } else {
            (0, 0, 0, 0)
        };
        if !initial && origin.x == x && origin.y == y && inner.right == w && inner.bottom == h {
            return;
        }
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x - dx,
            y - dy,
            w + dw,
            h + dh,
            SWP_NOACTIVATE,
        );
    }
}
struct Strip {
    owner: WeakEntity<Bar>,
    screen: Screen,
    index: usize,
    tasks: Vec<Task>,
    time: String,
    accent: u32,
    page: usize,
    top: bool,
    unavailable: bool,
}
fn geometry(s: Screen, top: bool) -> (i32, i32, i32, i32) {
    let area = s.work;
    let height = (area.bottom - area.top).max(1);
    let margin = 8.min((height - 1) / 2);
    let h = ((50. * s.scale).round() as i32).min(height - 2 * margin);
    let w = (area.right - area.left - 16)
        .min((1050. * s.scale).round() as i32)
        .max(1);
    (
        (area.left + area.right - w) / 2,
        if top {
            area.top + margin
        } else {
            area.bottom - h - margin
        },
        w,
        h,
    )
}
fn others(screens: &[Screen], primary: usize, enabled: bool) -> Vec<(usize, Screen)> {
    let mut occupied = std::collections::HashSet::new();
    let bounds = |s: &Screen| (s.work.left, s.work.top, s.work.right, s.work.bottom);
    if let Some(main) = screens.get(primary) {
        occupied.insert(bounds(main));
    }
    screens
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, s)| {
            enabled
                && *i != primary
                && s.work.right > s.work.left
                && s.work.bottom > s.work.top
                && occupied.insert(bounds(s))
        })
        .collect()
}
impl Bar {
    pub(crate) fn sync_displays(&self, cx: &mut Context<Self>) {
        #[cfg(feature = "visual-tests")]
        let simulate = !self.tools.sample_windows.is_empty()
            && std::env::args().any(|a| a == "--sample-displays");
        #[cfg(not(feature = "visual-tests"))]
        let simulate = false;
        let enabled = (self.prefs.all_displays || simulate) && !self.tools.smart.locked;
        if !enabled && !cx.windows().iter().any(|w| w.downcast::<Strip>().is_some()) {
            return;
        }
        let primary = if self.takeover.is_some() {
            0
        } else {
            self.prefs.screen
        };
        let top = self.top;
        let owner = cx.weak_entity();
        let mut wanted: Vec<_> = others(&self.screens, primary, enabled)
            .into_iter()
            .filter(|(_, screen)| {
                !self.prefs.smart.fullscreen || !crate::fullscreen::active(*screen)
            })
            .map(|(index, screen)| Strip {
                screen,
                index,
                owner: owner.clone(),
                top: self
                    .prefs
                    .strip_edges
                    .get(&self.prefs.slot(index))
                    .copied()
                    .unwrap_or(top),
                accent: self.colors().0,
                page: 0,
                unavailable: false,
                time: self.state.time.clone(),
                tasks: self
                    .state
                    .tasks
                    .iter()
                    .filter(|t| t.monitor == Some(screen.work))
                    .cloned()
                    .collect(),
            })
            .collect();
        if simulate {
            let display = self.screens.get(1).copied().unwrap_or(self.screens[0]);
            wanted = vec![Strip {
                screen: display,
                owner: owner.clone(),
                index: 1,
                top: true,
                tasks: self.state.tasks.clone(),
                time: self.state.time.clone(),
                accent: self.colors().0,
                page: 0,
                unavailable: false,
            }];
        }
        cx.defer(move |cx| {
            for handle in cx
                .windows()
                .into_iter()
                .filter_map(|w| w.downcast::<Strip>())
            {
                let _ = handle.update(cx, |bar, window, cx| {
                    if let Some(i) = wanted
                        .iter()
                        .position(|v| v.screen == bar.screen && v.top == bar.top)
                    {
                        let mut next = wanted.swap_remove(i);
                        if let Ok(raw) = HasWindowHandle::window_handle(window)
                            && let RawWindowHandle::Win32(hnd) = raw.as_raw()
                        {
                            align_client(
                                HWND(hnd.hwnd.get() as _),
                                false,
                                geometry(next.screen, next.top),
                            );
                        }
                        next.page = bar.page;
                        let changed = next.time != bar.time
                            || next.index != bar.index
                            || next.accent != bar.accent
                            || next.unavailable != bar.unavailable
                            || next.tasks.len() != bar.tasks.len()
                            || next.tasks.iter().zip(&bar.tasks).any(|(a, b)| {
                                a.id != b.id
                                    || a.pid != b.pid
                                    || a.title != b.title
                                    || a.name != b.name
                                    || a.active != b.active
                                    || a.minimized != b.minimized
                                    || a.icon.as_ref().map(Arc::as_ptr)
                                        != b.icon.as_ref().map(Arc::as_ptr)
                            });
                        *bar = next;
                        if changed {
                            cx.notify()
                        }
                    } else {
                        window.remove_window()
                    }
                });
            }
            for bar in wanted {
                let (x, y, w, h) = geometry(bar.screen, bar.top);
                let scale = bar.screen.scale;
                let unit = |v: i32| px(v as f32 / scale);
                let bounds = Bounds::new(point(unit(x), unit(y)), size(unit(w), unit(h)));
                let display_id = cx
                    .displays()
                    .iter()
                    .find(|display| display.bounds().contains(&bounds.center()))
                    .map(|display| display.id());
                cx.open_window(
                    WindowOptions {
                        display_id,
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        kind: WindowKind::PopUp,
                        titlebar: None,
                        focus: false,
                        is_resizable: false,
                        is_movable: false,
                        ..Default::default()
                    },
                    move |window, cx| {
                        window.set_window_title("RustBar Display");
                        if let Ok(raw) = HasWindowHandle::window_handle(window)
                            && let RawWindowHandle::Win32(hnd) = raw.as_raw()
                        {
                            let hwnd = HWND(hnd.hwnd.get() as _);
                            align_client(hwnd, true, (x, y, w, h));
                            #[cfg(feature = "visual-tests")]
                            unsafe {
                                #[cfg(feature = "visual-tests")]
                                use windows::Win32::{
                                    Foundation::{POINT, RECT},
                                    Graphics::Gdi::ClientToScreen,
                                };
                                #[cfg(feature = "visual-tests")]
                                if simulate {
                                    let mut inner = RECT::default();
                                    let mut actual = POINT::default();
                                    assert!(ClientToScreen(hwnd, &mut actual).as_bool());
                                    GetClientRect(hwnd, &mut inner).unwrap();
                                    eprintln!(
                                        "Secondary client: x={}, y={}, width={}, height={}",
                                        actual.x, actual.y, inner.right, inner.bottom
                                    );
                                    assert_eq!(
                                        (actual.x, actual.y, inner.right, inner.bottom),
                                        (x, y, w, h)
                                    );
                                }
                            }
                        }
                        #[cfg(feature = "visual-tests")]
                        if simulate {
                            window
                                .spawn(cx, async move |cx| {
                                    cx.background_executor()
                                        .timer(std::time::Duration::from_millis(650))
                                        .await;
                                    let _ = cx.update(|window, _| {
                                        let frame =
                                            window.render_to_image().expect("Render display strip");
                                        frame.save("target/strip-preview.png").unwrap();
                                        assert!(
                                            frame
                                                .pixels()
                                                .any(|pixel| pixel[0] > 180 && pixel[1] > 180),
                                            "Missing display strip contents"
                                        );
                                    });
                                })
                                .detach();
                        }
                        cx.new(|_| bar)
                    },
                )
                .detach_and_log_err(cx)
            }
        });
    }
}
impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (_, _, cw, ch) = geometry(self.screen, self.top);
        let width = cw as f32 / self.screen.scale;
        let height = ch as f32 / self.screen.scale;
        #[cfg(feature = "visual-tests")]
        if std::env::args().any(|a| a == "--sample-displays") {
            eprintln!(
                "Strip viewport {:?} at {}x / {} tasks",
                window.viewport_size(),
                window.scale_factor(),
                self.tasks.len()
            );
        }
        let _ = window;
        let capacity = ((width - 190.) / 170.).floor().max(1.) as usize;
        let pages = self.tasks.len().div_ceil(capacity).max(1);
        self.page = self.page.min(pages - 1);
        let mut root = row()
            .w(px(width))
            .h(px(height))
            .gap(px(6.))
            .px(px(10.))
            .font_family("Segoe UI")
            .text_color(rgb(TEXT))
            .bg(gradient(
                super::motion::blend(0x0c1022, self.accent, 0.105),
                0x080c19,
            ))
            .border_1()
            .border_color(rgba((self.accent << 8) | 45))
            .child(
                button("strip-edge")
                    .h(px(32.))
                    .gap(px(7.))
                    .px(px(10.))
                    .rounded_full()
                    .bg(rgba((self.accent << 8) | 25))
                    .child(glyph("\u{e7f4}").text_color(rgb(self.accent)))
                    .child(bold(format!("{:02}", self.index + 1), 12., self.accent))
                    .child(
                        glyph(if self.top { "\u{e70d}" } else { "\u{e70e}" })
                            .text_color(rgb(self.accent)),
                    )
                    .on_click(cx.listener(|strip, _, _, cx| {
                        let _ = strip.owner.update(cx, |bar, cx| {
                            let slot = bar.prefs.slot(strip.index);
                            bar.prefs.strip_edges.insert(slot, !strip.top);
                            bar.save();
                            bar.sync_displays(cx);
                            cx.notify()
                        });
                    })),
            );
        for task in self.tasks.iter().skip(self.page * capacity).take(capacity) {
            let t = task.clone();
            root = root.child(
                button(("screen-task", task.id as usize))
                    .flex_1()
                    .min_w_0()
                    .max_w(px(245.))
                    .h(px(36.))
                    .gap(px(8.))
                    .px(px(9.))
                    .rounded(px(11.))
                    .border_1()
                    .border_color(rgba(if task.active {
                        (self.accent << 8) | 143
                    } else {
                        0xffffff12
                    }))
                    .bg(gradient(
                        if task.active {
                            super::motion::blend(BG, self.accent, 0.25)
                        } else {
                            CARD
                        },
                        if task.active { ACTIVE } else { 0x111629 },
                    ))
                    .child(icon(task))
                    .child(label(task.title.clone(), 12., TEXT).flex_1().truncate())
                    .when(task.active, |r| {
                        r.child(div().size(px(6.)).rounded_full().bg(rgb(self.accent)))
                    })
                    .on_click(cx.listener(move |bar, _, _, cx| {
                        bar.unavailable = !crate::desktop::select(&t);
                        cx.notify()
                    })),
            );
        }
        let content = root
            .child(div().flex_grow(1.))
            .when(self.unavailable, |r| r.child(glyph("\u{e7ba}")))
            .when(pages > 1, |r| {
                r.child(
                    button("next-strip-page")
                        .rounded_full()
                        .bg(rgba(0xffffff11))
                        .px(px(8.))
                        .h(px(32.))
                        .gap(px(4.))
                        .child(label(format!("{}/{}", self.page + 1, pages), 12., TEXT))
                        .child(glyph("\u{e76c}"))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.page = (s.page + 1) % pages;
                            cx.notify()
                        })),
                )
            })
            .child(bold(self.time.clone(), 14., TEXT));
        div()
            .size_full()
            .relative()
            .child(content.absolute().left_0().top_0())
    }
}
#[cfg(test)]
mod tests {
    use super::{Screen, geometry, others};
    use windows::Win32::Foundation::RECT;
    #[test]
    fn topology_changes_preserve_physical_roles_and_dpi_bounds() {
        use crate::settings::Settings;
        let display = |n: u8, left: i32, top: i32, scale: f32| Screen {
            identity: Some([n; 32]),
            scale,
            primary: left == 0 && top == 0,
            work: RECT {
                left,
                top,
                right: left + 1920,
                bottom: top + 1040,
            },
        };
        let mut prefs = Settings::default();
        for scale in [1., 1.25, 1.5, 1.75, 2.] {
            let a = display(1, 0, 0, 1.);
            let b = display(2, -1920, -240, scale);
            let c = display(3, 0, -1080, 2.);
            prefs.bind_displays(&[a, b, c]);
            prefs.select_display(1);
            let slot = prefs.slot(0);
            prefs.strip_edges.insert(slot, true);
            for screens in [
                vec![a, b, c],
                vec![a, c],
                vec![a],
                vec![a, c, b],
                vec![display(2, 0, 0, scale), display(1, 1920, 240, 1.), c],
                vec![a, b, c],
            ] {
                prefs.bind_displays(&screens);
                let main = screens
                    .iter()
                    .position(|s| s.identity == b.identity)
                    .unwrap_or(0);
                assert_eq!(prefs.screen, main);
                let strips = others(&screens, prefs.screen, true);
                assert_eq!(strips.len(), screens.len() - 1);
                for (idx, screen) in strips {
                    if screen.identity == a.identity {
                        assert!(prefs.strip_edges[&prefs.slot(idx)])
                    }
                    for top in [true, false] {
                        let (x, y, w, h) = geometry(screen, top);
                        assert_eq!(h, (50. * screen.scale).round() as i32);
                        assert!(
                            x >= screen.work.left
                                && x + w <= screen.work.right
                                && y >= screen.work.top
                                && y + h <= screen.work.bottom
                        );
                        assert_eq!(
                            if top {
                                y - screen.work.top
                            } else {
                                screen.work.bottom - y - h
                            },
                            8
                        );
                    }
                }
            }
            assert_eq!(others(&[a, a, b, b], 0, true), vec![(2, b)]);
        }
    }
    #[test]
    fn independent_displays_exclude_current_and_track_work_area() {
        let left = Screen {
            identity: None,
            work: RECT {
                left: -1920,
                top: -120,
                right: 0,
                bottom: 920,
            },
            scale: 1.5,
            primary: false,
        };
        let right = Screen {
            identity: None,
            work: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            },
            scale: 1.,
            primary: true,
        };
        assert_eq!(others(&[right, left], 0, true), vec![(1, left)]);
        assert_eq!(others(&[right, left], 1, true), vec![(0, right)]);
        assert!(others(&[right], 0, true).is_empty());
        assert!(others(&[right, left], 0, false).is_empty());
        let (x, y, w, h) = geometry(left, false);
        assert!(x >= left.work.left && x + w <= 0);
        assert_eq!((h, y + h), (75, 912));
        assert_eq!(geometry(left, true).1, -112);
    }
}
