//! Explicit, bounded requests for public market snapshots.
use crate::Bar;
use gpui::Context;
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};

pub const FX: [&str; 8] = ["USD", "EUR", "GBP", "TRY", "JPY", "CHF", "CAD", "AUD"];
pub const COINS: [&str; 8] = ["BTC", "ETH", "SOL", "ADA", "LINK", "AVAX", "LTC", "DOGE"];
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Watch {
    pub fx: [usize; 4],
    pub coins: [usize; 3],
}
impl Default for Watch {
    fn default() -> Self {
        Self {
            fx: [0, 1, 2, 3],
            coins: [0, 1, 2],
        }
    }
}
impl Watch {
    fn list(&mut self, crypto: bool) -> &mut [usize] {
        if crypto {
            &mut self.coins
        } else {
            &mut self.fx
        }
    }
    pub fn normalize(&mut self) {
        for crypto in [false, true] {
            let v = self.list(crypto);
            for i in 0..v.len() {
                if v[i] >= 8 || v[..i].contains(&v[i]) {
                    v[i] = (0..8).find(|j| !v[..i].contains(j)).unwrap()
                }
            }
        }
    }
    pub fn cycle(&mut self, crypto: bool, index: usize) {
        let v = self.list(crypto);
        v[index] = (1..8)
            .map(|d| (v[index] + d) % 8)
            .find(|n| !v.contains(n))
            .unwrap()
    }
}
pub struct Quote {
    pub value: f64,
    pub stamp: String,
    pub epoch: i64,
}
type Rows = [Option<Quote>; 3];
#[derive(Default)]
pub struct Panel {
    pub rows: Rows,
    pub busy: bool,
    pub queried: bool,
}
#[derive(Default)]
pub struct Session {
    pub panels: [Panel; 2],
    pub demo: bool,
}
fn get(url: &str) -> Option<serde_json::Value> {
    let exe = PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe");
    let out = Command::new(exe)
        .creation_flags(0x08000000)
        .args([
            "-q",
            "--silent",
            "--fail",
            "--proto",
            "=https",
            "--max-time",
            "6",
            "--max-filesize",
            "65536",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.len() > 65536 {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}
fn valid(v: f64) -> bool {
    v.is_finite() && v > 0.
}
fn ticker(v: &serde_json::Value) -> Option<Quote> {
    let value = v["price"].as_str()?.parse().ok()?;
    let t = v["time"].as_str()?.parse::<Timestamp>().ok()?;
    valid(value).then(|| Quote {
        value,
        stamp: t.strftime("%m-%d %H:%M").to_string(),
        epoch: t.as_second(),
    })
}
fn rate(v: &serde_json::Value, base: &str, quote: &str) -> Option<Quote> {
    let r = v
        .as_array()?
        .iter()
        .find(|r| r["base"] == base && r["quote"] == quote)?;
    let d = r["date"].as_str()?.parse::<Date>().ok()?;
    let value = r["rate"].as_f64()?;
    let epoch = d
        .at(0, 0, 0, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .ok()?
        .timestamp()
        .as_second();
    valid(value).then(|| Quote {
        value,
        stamp: d.to_string(),
        epoch,
    })
}
fn fetch(w: Watch, crypto: bool) -> Rows {
    if crypto {
        return w.coins.map(|i| {
            get(&format!(
                "https://api.exchange.coinbase.com/products/{}-USD/ticker",
                COINS[i]
            ))
            .as_ref()
            .and_then(ticker)
        });
    }
    let [base, a, b, c] = w.fx.map(|i| FX[i]);
    let v = get(&format!(
        "https://api.frankfurter.dev/v2/rates?base={base}&quotes={a},{b},{c}"
    ));
    [a, b, c].map(|q| rate(v.as_ref()?, base, q))
}
impl Bar {
    pub fn market_refresh(&mut self, crypto: bool, cx: &mut Context<Self>) {
        let k = usize::from(crypto);
        let m = &mut self.tools.markets;
        if m.demo || m.panels[k].busy {
            return;
        }
        m.panels[k].busy = true;
        let w = self.prefs.watch;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let rows = cx
                .background_executor()
                .spawn(async move { fetch(w, crypto) })
                .await;
            let _ = this.update(cx, |bar, cx| {
                let p = &mut bar.tools.markets.panels[k];
                p.busy = false;
                if if crypto {
                    w.coins == bar.prefs.watch.coins
                } else {
                    w.fx == bar.prefs.watch.fx
                } {
                    p.rows = rows;
                    p.queried = true;
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn market_cycle(&mut self, crypto: bool, index: usize, cx: &mut Context<Self>) {
        let k = usize::from(crypto);
        if self.tools.markets.demo || self.tools.markets.panels[k].busy {
            return;
        }
        let old = self.prefs.watch;
        self.prefs.watch.cycle(crypto, index);
        if self.prefs.save().is_err() {
            self.prefs.watch = old;
            self.note(self.tr("Could not save preferences").into())
        } else {
            self.tools.markets.panels[k] = Panel::default()
        }
        cx.notify()
    }
}
pub struct Hours {
    pub minute: u16,
    pub day: Date,
    pub windows: &'static [(u16, u16)],
    pub status: &'static str,
}
pub fn hours(t: Timestamp, ny: bool) -> Option<Hours> {
    let zone = TimeZone::get(if ny { "America/New_York" } else { "Asia/Tokyo" }).ok()?;
    let (day, minute) = crate::world::stamp(t, &zone);
    let date = i16::from(day.month()) * 100 + i16::from(day.day());
    let holiday = if ny {
        [101, 118, 215, 326, 531, 618, 705, 906, 1125, 1224].contains(&date)
    } else {
        [
            101, 102, 103, 111, 211, 223, 322, 429, 503, 504, 505, 719, 811, 920, 923, 1011, 1103,
            1123, 1231,
        ]
        .contains(&date)
    };
    let closed = day.weekday().to_monday_zero_offset() >= 5;
    let windows: &'static [(u16, u16)] = if closed || day.year() == 2027 && holiday {
        &[]
    } else if !ny {
        &[(540, 690), (750, 930)]
    } else if day.year() == 2027 && date == 1126 {
        &[(570, 780)]
    } else {
        &[(570, 960)]
    };
    let status = if closed {
        "Weekend"
    } else if windows.is_empty() {
        "Holiday"
    } else if day.year() != 2027 {
        "Regular hours"
    } else if windows.iter().any(|&(a, b)| (a..b).contains(&minute)) {
        "In session"
    } else if !ny && (690..750).contains(&minute) {
        "Lunch break"
    } else {
        "Closed"
    };
    Some(Hours {
        minute,
        day,
        windows,
        status,
    })
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Session {
    let panels = [[0.9217, 0.7841, 38.421], [96425.14, 3264.79, 174.28]];
    Session {
        demo: true,
        panels: std::array::from_fn(|i| Panel {
            queried: true,
            busy: false,
            rows: panels[i].map(|value| {
                Some(Quote {
                    value,
                    stamp: if i == 0 { "2027-03-16" } else { "03-16 14:25" }.into(),
                    epoch: 0,
                })
            }),
        }),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn watch_stays_unique() {
        let mut w = Watch {
            fx: [99, 0, 0, 0],
            coins: [7, 7, 9],
        };
        w.normalize();
        for c in [true, false] {
            for i in 0..64 {
                w.cycle(c, i % 3);
                let v = w.list(c);
                assert!(
                    v.iter()
                        .enumerate()
                        .all(|(j, n)| *n < 8 && !v[..j].contains(n))
                )
            }
        }
        assert_eq!(
            serde_json::from_str::<Watch>(&serde_json::to_string(&w).unwrap()).unwrap(),
            w
        )
    }
    #[test]
    fn reject_wrong_pairs_and_broken_timestamps() {
        let v = json!([{"base":"EUR","quote":"TRY","rate":35.1,"date":"2027-01-02"}]);
        assert_eq!(rate(&v, "EUR", "TRY").unwrap().stamp, "2027-01-02");
        assert!(rate(&v, "USD", "TRY").is_none());
        assert!(ticker(&json!({"price":"NaN","time":"2027-01-02T00:00:00Z"})).is_none());
        assert!(ticker(&json!({"price":"10","time":"bad"})).is_none());
        assert_eq!(
            ticker(&json!({"price":"10","time":"2027-01-02T09:30:00+09:00"}))
                .unwrap()
                .stamp,
            "01-02 00:30"
        )
    }
    #[test]
    fn holidays_breaks_dst_and_early_close() {
        let status = |t: &str, ny| hours(t.parse().unwrap(), ny).unwrap().status;
        assert_eq!(status("2027-01-01T15:00Z", true), "Holiday");
        assert_eq!(status("2027-11-26T18:00Z", true), "Closed");
        assert_eq!(status("2027-03-12T13:30Z", true), "Closed");
        assert_eq!(status("2027-03-15T13:30Z", true), "In session");
        assert_eq!(status("2027-05-04T01:00Z", false), "Holiday");
        assert_eq!(status("2027-03-15T02:30Z", false), "Lunch break");
        assert_eq!(status("2027-03-15T03:30Z", false), "In session");
        assert_eq!(status("2027-03-15T06:30Z", false), "Closed");
        assert_eq!(status("2027-03-13T01:00Z", false), "Weekend");
        assert_eq!(status("2028-03-15T01:00Z", false), "Regular hours")
    }
    #[test]
    #[ignore = "Uses public market data services"]
    fn public_snapshot() {
        for crypto in [false, true] {
            assert!(fetch(Watch::default(), crypto).iter().all(Option::is_some))
        }
    }
}
