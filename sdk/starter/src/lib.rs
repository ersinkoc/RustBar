#![cfg_attr(target_arch = "wasm32", no_std)]
use core::fmt::{self, Write};
use rustbar_sdk::{Buffer, Metrics, Widget};

pub fn pulse(metrics: Metrics, output: &mut Buffer) -> fmt::Result {
    let mut value = Buffer::new();
    let load = metrics.cpu.unwrap_or(metrics.memory).max(metrics.memory);
    write!(value, "{}%", load)?;
    Widget::new("System pulse", value.text())
        .detail("Higher of CPU and memory")
        .progress(load)
        .encode(output)
}
rustbar_sdk::widget!(pulse);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback() {
        let mut b = Buffer::new();
        pulse(Metrics::new(1, -1, 83), &mut b).unwrap();
        assert!(b.text().contains("83%"));
    }
}
