#![cfg_attr(target_arch = "wasm32", no_std)]
use core::fmt::{self, Write};
use rustbar_sdk::{Buffer, Metrics, Widget};

pub fn load_gap(metrics: Metrics, output: &mut Buffer) -> fmt::Result {
    let mut value = Buffer::new();
    let Some(cpu) = metrics.cpu else {
        return Widget::new("Load gap", "Waiting")
            .detail("CPU sample unavailable")
            .encode(output);
    };
    let gap = cpu.abs_diff(metrics.memory);
    write!(value, "{gap} pp")?;
    Widget::new("Load gap", value.text())
        .detail(if cpu > metrics.memory {
            "CPU leads"
        } else if cpu == metrics.memory {
            "Equal use"
        } else {
            "Memory leads"
        })
        .progress(gap)
        .encode(output)
}
rustbar_sdk::widget!(load_gap);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sample() {
        let mut b = Buffer::new();
        load_gap(Metrics::new(0, 28, 73), &mut b).unwrap();
        assert!(b.text().contains("45 pp"));
    }
}
