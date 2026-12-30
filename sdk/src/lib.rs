//! Allocation-free RustBar widget SDK. One invocation produces a single UTF-8 snapshot.
#![no_std]
use core::fmt::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub unix_seconds: i64,
    pub cpu: Option<u8>,
    pub memory: u8,
}
impl Metrics {
    pub fn new(unix_seconds: i64, cpu: i32, memory: i32) -> Self {
        Self {
            unix_seconds,
            cpu: (0..=100).contains(&cpu).then_some(cpu as u8),
            memory: memory.clamp(0, 100) as u8,
        }
    }
}
pub struct Widget<'a> {
    pub title: &'a str,
    pub value: &'a str,
    pub detail: &'a str,
    pub progress: Option<u8>,
    pub series: &'a [u8],
}
impl<'a> Widget<'a> {
    pub fn new(title: &'a str, value: &'a str) -> Self {
        Self {
            title,
            value,
            detail: "",
            progress: None,
            series: &[],
        }
    }
    pub fn detail(mut self, value: &'a str) -> Self {
        self.detail = value;
        self
    }
    pub fn progress(mut self, n: u8) -> Self {
        self.progress = Some(n);
        self
    }
    pub fn series(mut self, samples: &'a [u8]) -> Self {
        self.series = samples;
        self
    }
    pub fn encode(self, out: &mut Buffer) -> fmt::Result {
        out.len = 0;
        if self.title.trim().is_empty()
            || self.title.len() > 96
            || self.value.len() > 128
            || self.detail.len() > 320
            || self.progress.is_some_and(|p| p > 100)
            || self.series.len() > 60
            || self.series.iter().any(|v| *v > 100)
        {
            return Err(fmt::Error);
        }
        out.write_str("{\"version\":1,\"title\":")?;
        out.quoted(self.title)?;
        out.write_str(",\"value\":")?;
        out.quoted(self.value)?;
        out.write_str(",\"detail\":")?;
        out.quoted(self.detail)?;
        if let Some(v) = self.progress {
            write!(out, ",\"progress\":{v}")?
        }
        if !self.series.is_empty() {
            out.write_str(",\"series\":[")?;
            for (i, v) in self.series.iter().enumerate() {
                if i > 0 {
                    out.write_char(',')?
                }
                write!(out, "{v}")?
            }
            out.write_char(']')?;
        }
        out.write_char('}')
    }
}
pub struct Buffer {
    bytes: [u8; 4096],
    len: usize,
}
impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}
impl Buffer {
    pub const fn new() -> Self {
        Self {
            bytes: [0; 4096],
            len: 0,
        }
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
    pub fn text(&self) -> &str {
        core::str::from_utf8(self.bytes()).expect("UTF-8 writer")
    }
    fn quoted(&mut self, s: &str) -> fmt::Result {
        self.write_char('"')?;
        for c in s.chars() {
            match c {
                '"' => self.write_str("\\\"")?,
                '\\' => self.write_str("\\\\")?,
                '\0'..='\u{1f}' => write!(self, "\\u{:04x}", c as u32)?,
                _ => self.write_char(c)?,
            }
        }
        self.write_char('"')
    }
}
impl Write for Buffer {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.len.checked_add(value.len()).ok_or(fmt::Error)?;
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}
/// Export the guest ABI. RustBar runs one call at a time in a fresh, import-free instance.
#[macro_export]
macro_rules! widget {
    ($render:path) => {
        #[cfg(target_arch = "wasm32")]
        mod rustbar_exports {
            use super::*;
            static mut OUTPUT: $crate::Buffer = $crate::Buffer::new();
            #[unsafe(no_mangle)]
            pub extern "C" fn rustbar_output() -> i32 {
                // No threads or reentrant host callbacks in this ABI.
                unsafe { (&*core::ptr::addr_of!(OUTPUT)).bytes().as_ptr() as i32 }
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn render(seconds: i64, cpu: i32, ram: i32) -> i32 {
                let out = unsafe { &mut *core::ptr::addr_of_mut!(OUTPUT) };
                match $render($crate::Metrics::new(seconds, cpu, ram), out) {
                    Ok(()) => out.bytes().len() as i32,
                    Err(_) => 0,
                }
            }
            #[panic_handler]
            fn panic(_: &core::panic::PanicInfo) -> ! {
                core::arch::wasm32::unreachable()
            }
        }
    };
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaping_and_limits() {
        let mut b = Buffer::new();
        Widget::new("A\"B", "Türkçe\n\\")
            .series(&[0, 100])
            .encode(&mut b)
            .unwrap();
        assert_eq!(
            b.text(),
            r#"{"version":1,"title":"A\"B","value":"Türkçe\u000a\\","detail":"","series":[0,100]}"#
        );
        assert!(Widget::new("", "x").encode(&mut b).is_err());
        assert!(Widget::new("CPU", "").progress(101).encode(&mut b).is_err());
        assert!(
            Widget::new("CPU", "")
                .series(&[0; 61])
                .encode(&mut b)
                .is_err()
        );
        assert_eq!(Metrics::new(0, -1, 50).cpu, None)
    }
}
