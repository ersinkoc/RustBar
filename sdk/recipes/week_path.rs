#![cfg_attr(target_arch = "wasm32", no_std)]
use core::fmt::{self, Write};
use rustbar_sdk::{Buffer, Metrics, Widget};

pub fn week_path(metrics: Metrics, output: &mut Buffer) -> fmt::Result {
    let mut value = Buffer::new();
    let day = (metrics.unix_seconds.div_euclid(86400) + 3).rem_euclid(7);
    let minutes = metrics.unix_seconds.rem_euclid(86400) / 60;
    let label = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day as usize];
    write!(value, "{}  /  7", day + 1)?;
    Widget::new("Week path", value.text())
        .detail(label)
        .progress(((day * 1440 + minutes) * 100 / 10080) as u8)
        .encode(output)
}
rustbar_sdk::widget!(week_path);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sample() {
        let mut b = Buffer::new();
        week_path(Metrics::new(0, 0, 0), &mut b).unwrap();
        assert!(b.text().contains("Thu"));
    }
}
