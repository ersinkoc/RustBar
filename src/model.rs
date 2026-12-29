use std::time::{Duration, Instant};

#[derive(Default)]
pub enum Focus {
    #[default]
    Ready,
    Running(Instant),
    Paused(Duration),
    Done,
}

impl Focus {
    pub fn remaining(&self, now: Instant, minutes: u64) -> Duration {
        match self {
            Self::Ready => Duration::from_secs(minutes * 60),
            Self::Running(end) => end.saturating_duration_since(now),
            Self::Paused(left) => *left,
            Self::Done => Duration::ZERO,
        }
    }
    pub fn tick(&mut self, now: Instant) {
        if matches!(self, Self::Running(end) if now>=*end) {
            *self = Self::Done
        }
    }
    pub fn toggle(&mut self, now: Instant, minutes: u64) {
        self.tick(now);
        *self = match self {
            Self::Running(end) => Self::Paused(*end - now),
            Self::Paused(left) => Self::Running(now + *left),
            _ => Self::Running(now + Duration::from_secs(minutes * 60)),
        }
    }
}

pub fn cpu(previous: (u64, u64), current: (u64, u64)) -> Option<u8> {
    let total = current.1.checked_sub(previous.1)?;
    let idle = current.0.checked_sub(previous.0)?;
    Some((100 * total.checked_sub(idle)?).checked_div(total)? as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_preserves_time() {
        let mut f = Focus::Ready;
        let t = Instant::now();
        f.toggle(t, 5);
        f.toggle(t + Duration::from_secs(90), 5);
        f.toggle(t + Duration::from_secs(300), 5);
        assert_eq!(f.remaining(t + Duration::from_secs(300), 5).as_secs(), 210);
        f.tick(t + Duration::from_secs(510));
        assert!(matches!(f, Focus::Done));
    }
    #[test]
    fn usage_handles_invalid_samples() {
        assert_eq!(cpu((0, 100), (25, 200)), Some(75));
        assert_eq!(cpu((0, 100), (0, 100)), None);
        assert_eq!(cpu((0, 100), (10, 101)), None);
    }
}

pub fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'ı' => Some('i'),
            'ç' => Some('c'),
            'ğ' => Some('g'),
            'ş' => Some('s'),
            'ö' => Some('o'),
            'ü' => Some('u'),
            '\u{307}' => None,
            _ => Some(c),
        })
        .collect()
}

#[test]
fn turkish_search() {
    assert_eq!(normalize("İŞ Işığı ÇÖZÜM"), "is isigi cozum");
}
