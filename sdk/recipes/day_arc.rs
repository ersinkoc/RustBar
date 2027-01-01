#![cfg_attr(target_arch = "wasm32", no_std)]
use core::fmt::{self, Write};
use rustbar_sdk::{Buffer, Metrics, Widget};

pub fn day_arc(metrics: Metrics, output: &mut Buffer) -> fmt::Result {
    let mut value = Buffer::new();
    let m = metrics.unix_seconds.rem_euclid(86400) / 60;
    write!(value, "{:02}:{:02}", m / 60, m % 60)?;
    Widget::new("Day arc", value.text())
        .detail("UTC time and day progress")
        .progress((m * 100 / 1440) as u8)
        .encode(output)
}
rustbar_sdk::widget!(day_arc);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sample() {
        let mut b = Buffer::new();
        day_arc(Metrics::new(-60, -1, 0), &mut b).unwrap();
        assert!(b.text().contains("23:59"));
    }
}
