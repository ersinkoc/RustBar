//! Only bundled names verified against the signed index can open native panels.
use crate::{Bar, boards, publisher, store, store_details};
use gpui::Context;
use std::sync::LazyLock;
const ENTRIES: [(&str, &[u8]); 11] = [
    (
        "daily-markets.json",
        include_bytes!("../examples/plugins/daily-markets.json"),
    ),
    (
        "daily-planner.json",
        include_bytes!("../examples/plugins/daily-planner.json"),
    ),
    (
        "daily-world.json",
        include_bytes!("../examples/plugins/daily-world.json"),
    ),
    (
        "daily-pulse.json",
        include_bytes!("../examples/plugins/daily-pulse.json"),
    ),
    (
        "daily-utilities.json",
        include_bytes!("../examples/plugins/daily-utilities.json"),
    ),
    (
        "daily-reminders.json",
        include_bytes!("../examples/plugins/daily-reminders.json"),
    ),
    (
        "daily-screen-time.json",
        include_bytes!("../examples/plugins/daily-screen-time.json"),
    ),
    (
        "daily-shelf.json",
        include_bytes!("../examples/plugins/daily-shelf.json"),
    ),
    (
        "day_arc.wasm",
        include_bytes!("../examples/plugins/day_arc.wasm"),
    ),
    (
        "week_path.wasm",
        include_bytes!("../examples/plugins/week_path.wasm"),
    ),
    (
        "load_gap.wasm",
        include_bytes!("../examples/plugins/load_gap.wasm"),
    ),
];
static INDEX: LazyLock<Option<publisher::Index>> =
    LazyLock::new(|| publisher::verify(include_bytes!("../examples/catalog.json"), 0).ok());
pub static NAMES: LazyLock<Vec<String>> =
    LazyLock::new(|| ENTRIES.iter().map(|(name, _)| name.to_string()).collect());
pub fn index(floor: u64) -> Option<&'static publisher::Index> {
    INDEX.as_ref().filter(|i| i.revision >= floor)
}
pub fn bundled(name: &str, floor: u64) -> Option<store::Review> {
    let i = index(floor)?;
    let &(_, b) = ENTRIES.iter().find(|(f, _)| *f == name)?;
    let bytes = if name.ends_with(".json") {
        std::str::from_utf8(b)
            .ok()?
            .replace("\r\n", "\n")
            .into_bytes()
    } else {
        b.to_vec()
    };
    i.check(name, &bytes).ok()?;
    let mut review = store::inspect(name, bytes, publisher::OFFICIAL.into()).ok()?;
    review.details = Some(store_details::describe(name, &review, Some(i))?);
    Some(review)
}
impl Bar {
    pub fn open_daily(&mut self, i: usize, cx: &mut Context<Self>) {
        let board = match i {
            9 => boards::markets_board(),
            10 => boards::planner_board(),
            11 => boards::world_board(),
            12 => boards::system_board(),
            13 => boards::tools_board(),
            14 => boards::reminder_board(),
            15 => return self.navigate(17, cx),
            16 => return self.navigate(6, cx),
            _ => return,
        };
        self.navigate(4, cx);
        self.open_preset(board, cx);
    }
}
#[test]
fn signed_offline_cards() {
    let idx = index(0).unwrap();
    assert_eq!(idx.files.len(), 20);
    for name in NAMES.iter() {
        let r = bundled(name, idx.revision).unwrap();
        let d = r.details.unwrap();
        assert!(d.signer.is_some() && d.image.is_some());
        assert_eq!(r.wasm, d.native.is_none());
        assert!(bundled(name, idx.revision + 1).is_none());
    }
    assert!(bundled("unknown.json", 0).is_none())
}

pub fn subtitle(i: usize) -> &'static str {
    [
        "FX · Crypto · Sessions",
        "Habits · Priorities · Bills",
        "Clocks · Shared hours · Year",
        "CPU · Memory · Network",
        "Units · Words · Keep Awake",
        "Water · Breaks · Quiet hours",
        "Day · Week · Privacy",
        "Files · Clipboard · Privacy",
        "UTC clock",
        "UTC calendar",
        "CPU · RAM",
    ][i - 9]
}
