//! Live Shell progress only. A window disappearing does not imply success.
use crate::surfaces::Operation;

#[derive(Default)]
pub struct Inventory {
    pub rows: Vec<(usize, Operation)>,
    serial: usize,
}

impl Inventory {
    pub fn primary(&self) -> Option<u32> {
        self.rows
            .iter()
            .find(|(_, op)| op.foreground)
            .or(self.rows.first())
            .map(|(_, op)| op.progress)
    }
    pub fn update(&mut self, next: Vec<Operation>) -> bool {
        if next.is_empty() && self.rows.is_empty() {
            return false;
        }
        let mut rows = Vec::with_capacity(next.len());
        for op in next {
            let number = self
                .rows
                .iter()
                .find(|(_, old)| old.pid == op.pid && old.key == op.key)
                .map(|(n, _)| *n)
                .unwrap_or_else(|| {
                    self.serial = self.serial.wrapping_add(1);
                    self.serial
                });
            rows.push((number, op));
        }
        rows.sort_by_key(|(n, _)| *n);
        if rows == self.rows {
            return false;
        }
        self.rows = rows;
        true
    }
}

#[cfg(any(test, feature = "visual-tests"))]
pub fn demo(frame: usize) -> Vec<Operation> {
    [frame / 5 + 12, frame / 3 + 35, frame / 2 + 45]
        .into_iter()
        .enumerate()
        .map(|(i, p)| Operation {
            key: crate::surfaces::Identity {
                source: 1,
                runtime: vec![i as i32],
            },
            pid: 1,
            foreground: i == 1,
            progress: p.min(100) as u32,
        })
        .collect()
}

#[test]
fn shell_jobs_survive_reordering_and_independent_removal() {
    let mut list = Inventory::default();
    let mut next = demo(0);
    assert!(list.update(next.clone()));
    assert_eq!(list.primary(), Some(35));
    next.reverse();
    assert!(!list.update(next.clone()));
    next[0].foreground = true;
    next[0].progress = 83;
    next[1].foreground = false;
    list.update(next.clone());
    assert_eq!(list.primary(), Some(83));
    assert_eq!(list.rows[2].0, 3);
    next.remove(1);
    next[1].progress = 100;
    list.update(next.clone());
    assert_eq!(
        list.rows
            .iter()
            .map(|(i, op)| (*i, op.progress))
            .collect::<Vec<_>>(),
        [(1, 100), (3, 83)]
    );
    next.pop();
    next[0].pid = 2;
    list.update(next);
    assert_eq!(list.rows[0].0, 4);
    assert!(list.update(Vec::new()));
    assert_eq!(list.primary(), None);
}

#[test]
#[ignore = "Creates two off-screen progress windows. Only changes the test windows."]
fn independent_shell_windows() {
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
    unsafe extern "system" fn procedure(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, msg, w, l) }
    }
    let class = w!("OperationStatusWindow");
    unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            lpszClassName: class,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let create = |title| {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                title,
                WS_POPUP | WS_VISIBLE,
                -30000,
                -30000,
                24,
                24,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        };
        let a = create(w!("17% complete"));
        let b = create(w!("43% complete"));
        let read = || {
            crate::surfaces::file_operations()
                .into_iter()
                .filter(|v| v.pid == std::process::id())
                .collect::<Vec<_>>()
        };
        let mut state = Inventory::default();
        state.update(read());
        assert_eq!(state.rows.len(), 2);
        let number = state
            .rows
            .iter()
            .find(|(_, v)| v.key.source == b.0 as isize)
            .unwrap()
            .0;
        SetWindowTextW(b, w!("64% complete")).unwrap();
        SetWindowTextW(a, w!("32% complete")).unwrap();
        state.update(read());
        assert!(
            state
                .rows
                .iter()
                .any(|(i, v)| *i == number && v.progress == 64)
        );
        DestroyWindow(a).unwrap();
        state.update(read());
        assert_eq!(state.rows.len(), 1);
        assert_eq!(state.rows[0].0, number);
        SetWindowTextW(b, w!("100% complete")).unwrap();
        state.update(read());
        assert_eq!(state.primary(), Some(100));
        DestroyWindow(b).unwrap();
        state.update(read());
        assert!(state.rows.is_empty());
        UnregisterClassW(class, None).unwrap();
    }
}
