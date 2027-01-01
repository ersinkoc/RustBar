//! Session-only board tools. No user text or power requests are persisted.
use crate::Bar;
use gpui::{Context, Keystroke};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
use unicode_segmentation::UnicodeSegmentation;
use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};

pub struct Group {
    pub name: &'static str,
    pub units: &'static [(&'static str, f64)],
}
pub const GROUPS: &[Group] = &[
    Group {
        name: "Length",
        units: &[
            ("km", 1000.),
            ("mi", 1609.344),
            ("m", 1.),
            ("cm", 0.01),
            ("mm", 0.001),
            ("in", 0.0254),
            ("ft", 0.3048),
            ("yd", 0.9144),
        ],
    },
    Group {
        name: "Mass",
        units: &[
            ("kg", 1.),
            ("lb", 0.45359237),
            ("g", 0.001),
            ("oz", 0.028349523125),
            ("t", 1000.),
        ],
    },
    Group {
        name: "Temperature",
        units: &[("°C", 1.), ("°F", 5. / 9.), ("K", 1.)],
    },
    Group {
        name: "Area",
        units: &[
            ("m²", 1.),
            ("ft²", 0.09290304),
            ("ha", 10000.),
            ("acre", 4046.8564224),
            ("km²", 1e6),
        ],
    },
    Group {
        name: "Liquid volume",
        units: &[
            ("L", 1.),
            ("US gal", 3.785411784),
            ("mL", 0.001),
            ("m³", 1000.),
            ("US fl oz", 0.0295735295625),
        ],
    },
    Group {
        name: "Speed",
        units: &[("km/h", 1.), ("mph", 1.609344), ("m/s", 3.6), ("kn", 1.852)],
    },
    Group {
        name: "Time",
        units: &[
            ("h", 3600.),
            ("min", 60.),
            ("s", 1.),
            ("ms", 0.001),
            ("d", 86400.),
        ],
    },
    Group {
        name: "Data",
        units: &[
            ("GB", 1e9),
            ("GiB", 1073741824.),
            ("MB", 1e6),
            ("MiB", 1048576.),
            ("kB", 1000.),
            ("KiB", 1024.),
            ("B", 1.),
            ("bit", 0.125),
        ],
    },
    Group {
        name: "Pressure",
        units: &[
            ("bar", 100000.),
            ("psi", 6894.757293168),
            ("Pa", 1.),
            ("kPa", 1000.),
            ("atm", 101325.),
        ],
    },
];
fn offset(unit: &str) -> f64 {
    match unit {
        "°F" => 32.,
        "K" => 273.15,
        _ => 0.,
    }
}
fn convert(input: &str, from: (&str, f64), to: (&str, f64)) -> Option<f64> {
    let n = input.trim().replace(',', ".").parse::<f64>().ok()?;
    let result = (n - offset(from.0)) * from.1 / to.1 + offset(to.0);
    result.is_finite().then_some(result)
}
pub fn number(v: f64) -> String {
    if v == 0. {
        return "0".into();
    }
    if !(1e-7..1e12).contains(&v.abs()) {
        return format!("{v:.7e}");
    }
    format!("{v:.9}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

#[derive(Default, Debug, PartialEq)]
pub struct Count {
    pub words: usize,
    pub characters: usize,
    pub lines: usize,
    pub minutes: usize,
}
impl Count {
    pub fn of(s: &str) -> Self {
        let words = s.unicode_words().count();
        Self {
            words,
            characters: s.graphemes(true).count(),
            lines: s.lines().count(),
            minutes: words.div_ceil(200),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Edit {
    Number,
    Text,
    Duration,
    Units(bool),
}
struct Lease {
    cancel: Option<mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<bool>>,
}
impl Lease {
    fn start(duration: Duration, screen: bool) -> Option<Self> {
        if duration.is_zero() || duration > Duration::from_secs(12 * 3600) {
            return None;
        }
        let (tx, rx) = mpsc::channel();
        let (ready, status) = mpsc::sync_channel(1);
        let thread = std::thread::Builder::new()
            .name("RustBar Keep Awake".into())
            .spawn(move || {
                let mut mode = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
                if screen {
                    mode |= ES_DISPLAY_REQUIRED
                }
                // Windows associates execution state with the calling thread. Expiration
                // must still work when the UI is blocked or the board is no longer visible.
                let granted = unsafe { SetThreadExecutionState(mode) }.0 != 0;
                let _ = ready.send(granted);
                if !granted {
                    return false;
                }
                let _ = rx.recv_timeout(duration);
                unsafe { SetThreadExecutionState(ES_CONTINUOUS).0 != 0 }
            })
            .ok()?;
        let lease = Self {
            cancel: Some(tx),
            thread: Some(thread),
        };
        status
            .recv_timeout(Duration::from_secs(1))
            .ok()?
            .then_some(lease)
    }
    fn release(&mut self) -> bool {
        self.cancel.take();
        self.thread.take().is_none_or(|t| t.join().unwrap_or(false))
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.release();
    }
}

pub struct Utilities {
    pub group: usize,
    pub from: usize,
    pub to: usize,
    pub input: String,
    pub text: String,
    pub count: Count,
    pub edit: Option<Edit>,
    pub draft: String,
    pub error: Option<&'static str>,
    pub minutes: u32,
    pub screen: bool,
    pub end: Option<Instant>,
    pub demo: bool,
    lease: Option<Lease>,
}
impl Default for Utilities {
    fn default() -> Self {
        Self {
            group: 0,
            from: 0,
            to: 1,
            input: "1".into(),
            text: String::new(),
            count: Count::default(),
            edit: None,
            draft: String::new(),
            error: None,
            minutes: 30,
            screen: false,
            end: None,
            demo: false,
            lease: None,
        }
    }
}
impl Utilities {
    pub fn result(&self) -> Option<String> {
        let units = GROUPS[self.group].units;
        convert(&self.input, units[self.from], units[self.to]).map(number)
    }
    pub fn swap(&mut self) {
        if let Some(result) = self.result() {
            self.input = result
        }
        std::mem::swap(&mut self.from, &mut self.to)
    }
    pub fn choose(&mut self, group: usize, index: usize, source: bool) {
        if self.group != group {
            self.group = group;
            self.from = 0;
            self.to = 1
        }
        if source {
            self.from = index;
            if self.to == index {
                self.to = (index + 1) % GROUPS[group].units.len()
            }
        } else {
            self.to = index;
            if self.from == index {
                self.from = (index + 1) % GROUPS[group].units.len()
            }
        }
        self.edit = None
    }
    pub fn left(&self) -> u64 {
        self.end.map_or(0, |t| {
            t.saturating_duration_since(Instant::now())
                .as_millis()
                .div_ceil(1000) as u64
        })
    }
    pub fn expire(&mut self) {
        if self.end.is_some()
            && (self.left() == 0
                || self
                    .lease
                    .as_ref()
                    .and_then(|l| l.thread.as_ref())
                    .is_some_and(|t| t.is_finished()))
        {
            self.stop()
        }
    }
    pub fn start(&mut self) -> bool {
        if self.demo || self.end.is_some() || !(1..=720).contains(&self.minutes) {
            return false;
        }
        let duration = Duration::from_secs(u64::from(self.minutes) * 60);
        let Some(lease) = Lease::start(duration, self.screen) else {
            return false;
        };
        self.lease = Some(lease);
        self.end = Some(Instant::now() + duration);
        true
    }
    pub fn stop(&mut self) {
        self.lease = None;
        self.end = None
    }
    pub fn leave(&mut self) {
        self.edit = None;
        self.draft.clear();
        self.text.clear();
        self.count = Count::default();
        self.error = None
    }
    pub fn begin(&mut self, edit: Edit) {
        self.error = None;
        self.edit = Some(edit);
        self.draft = match edit {
            Edit::Text => self.text.clone(),
            Edit::Number => self.input.clone(),
            Edit::Duration => self.minutes.to_string(),
            _ => String::new(),
        }
    }
    pub fn accept(&mut self) {
        match self.edit {
            Some(Edit::Text) => {
                self.text = std::mem::take(&mut self.draft);
                self.count = Count::of(&self.text)
            }
            Some(Edit::Number) => {
                let u = GROUPS[self.group].units;
                if convert(&self.draft, u[self.from], u[self.to]).is_none() {
                    self.error = Some("Enter a finite number");
                    return;
                }
                self.input = self.draft.trim().replace(',', ".")
            }
            Some(Edit::Duration) => {
                let Ok(n @ 1..=720) = self.draft.trim().parse::<u32>() else {
                    self.error = Some("Choose 1 to 720 minutes");
                    return;
                };
                self.minutes = n
            }
            _ => {}
        }
        self.edit = None;
        self.draft.clear();
        self.error = None
    }
}

impl Bar {
    pub fn edit_utility(&mut self, edit: Edit, cx: &mut Context<Self>) {
        self.tools.pulse.reset();
        self.workspace.edit = None;
        self.tools.utilities.begin(edit);
        cx.notify()
    }
    pub fn utility_key(&mut self, key: &Keystroke, cx: &mut Context<Self>) {
        let u = &mut self.tools.utilities;
        if key.modifiers.alt || key.modifiers.platform {
            return;
        }
        u.error = None;
        let text = u.edit == Some(Edit::Text);
        let mut insert = None;
        match key.key.as_str() {
            "escape" => {
                u.edit = None;
                u.draft.clear()
            }
            "enter" if text && !key.modifiers.control => insert = Some("\n".to_string()),
            "enter" => u.accept(),
            "backspace" => {
                if let Some((i, _)) = u.draft.grapheme_indices(true).next_back() {
                    u.draft.truncate(i)
                }
            }
            "v" if key.modifiers.control => {
                insert = cx.read_from_clipboard().and_then(|v| v.text())
            }
            _ if !key.modifiers.control => {
                let ch = if key.key == "space" {
                    " "
                } else {
                    key.key_char.as_deref().unwrap_or(&key.key)
                };
                if ch.chars().count() == 1 && !ch.chars().any(char::is_control) {
                    insert = Some(ch.into())
                }
            }
            _ => {}
        }
        if let Some(s) = insert {
            if u.draft.len() + s.len() > if text { 65536 } else { 32 } {
                u.error = Some("Input too long")
            } else if text
                || s.chars()
                    .all(|c| c.is_ascii_digit() || "eE-+.,".contains(c))
            {
                u.draft.push_str(&s)
            }
        }
        cx.notify()
    }
}
#[cfg(feature = "visual-tests")]
pub fn sample(active: bool) -> Utilities {
    let mut u=Utilities{input:"42.195".into(),minutes:90,demo:true,text:"A quiet morning at the studio.\nThe city wakes slowly as sunlight moves across the windows. A fresh page, a clear desk, and a little time to think.".into(),..Default::default()};
    u.count = Count::of(&u.text);
    if active {
        u.end = Some(Instant::now() + Duration::from_secs(3725))
    }
    u
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion_round_trips_and_temperature_offsets() {
        for g in GROUPS {
            for &from in g.units {
                for &to in g.units {
                    let n = convert("123.456", from, to).unwrap();
                    assert!((convert(&n.to_string(), to, from).unwrap() - 123.456).abs() < 1e-8)
                }
            }
        }
        let t = GROUPS[2].units;
        assert_eq!(convert("32", t[1], t[0]), Some(0.));
        assert_eq!(convert("273,15", t[2], t[0]), Some(0.));
        assert_eq!(convert("NaN", t[0], t[1]), None);
        assert_eq!(convert("1e350", t[0], t[1]), None);
        assert_eq!(number(-0.), "0");
    }
    #[test]
    fn words_unicode_and_privacy() {
        let c = Count::of("İstanbul café\nfamily 👩‍👩‍👧‍👦");
        assert_eq!((c.words, c.lines, c.minutes), (3, 2, 1));
        assert_eq!(Count::of("e\u{301}👩‍👩‍👧‍👦").characters, 2);
        assert_eq!(Count::of(""), Count::default());
        assert_eq!(Count::of(&"word ".repeat(201)).minutes, 2);
        let mut u = Utilities::default();
        u.begin(Edit::Text);
        u.draft = "Private text".into();
        u.accept();
        u.begin(Edit::Text);
        u.leave();
        assert!(u.text.is_empty() && u.draft.is_empty() && u.count.words == 0);
    }
    #[test]
    fn duration_bounds_and_expiry() {
        let mut u = Utilities::default();
        for bad in ["0", "721", "-4", "NaN"] {
            u.begin(Edit::Duration);
            u.draft = bad.into();
            u.accept();
            assert!(u.error.is_some());
        }
        u.draft = "720".into();
        u.accept();
        assert_eq!(u.minutes, 720);
        u.end = Some(Instant::now());
        u.expire();
        assert!(u.end.is_none());
        assert!(Lease::start(Duration::ZERO, false).is_none());
    }
    #[test]
    #[ignore = "Brief Windows system-only execution state on a dedicated test thread"]
    fn native_expiry_and_stop() {
        let mut lease = Lease::start(Duration::from_millis(300), false).unwrap();
        let start = Instant::now();
        while !lease.thread.as_ref().unwrap().is_finished() {
            assert!(start.elapsed() < Duration::from_secs(4));
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(lease.release());
        let mut u = Utilities::default();
        assert!(u.start());
        assert!(!u.start());
        u.leave();
        assert!(u.left() > 0);
        u.stop();
        assert!(u.lease.is_none() && u.end.is_none());
        assert!(u.start());
        drop(u);
    }
}
