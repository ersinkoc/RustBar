//! sRGB color conversion. Alpha is the last component in hexadecimal notation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub [u8; 4]);

fn number(s: &str, scale: f64) -> Option<f64> {
    let n = s.trim().parse::<f64>().ok()?;
    (0.0..=scale).contains(&n).then_some(n / scale)
}
fn alpha(s: &str) -> Option<f64> {
    if let Some(v) = s.strip_suffix('%') {
        number(v, 100.)
    } else {
        number(s, 1.)
    }
}
fn byte(x: f64) -> u8 {
    (x.clamp(0., 1.) * 255.).round() as u8
}
impl Color {
    pub fn parse(raw: &str) -> Option<Self> {
        let value = raw.trim().to_ascii_lowercase();
        let hex = value.strip_prefix('#').unwrap_or(&value);
        if [3, 4, 6, 8].contains(&hex.len()) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let mut v = [255; 4];
            let step = if hex.len() < 5 { 1 } else { 2 };
            for (i, s) in hex.as_bytes().chunks(step).enumerate() {
                v[i] = u8::from_str_radix(std::str::from_utf8(s).ok()?, 16).ok()?
                    * if step == 1 { 17 } else { 1 }
            }
            return Some(Self(v));
        }
        let (name, args) = value.strip_suffix(')')?.split_once('(')?;
        let args = args.replace('/', " / ");
        let parts: Vec<_> = if args.contains(',') {
            args.split(',').map(str::trim).collect()
        } else {
            args.split_whitespace().collect()
        };
        let (p, a) = match parts.as_slice() {
            [x, y, z] if !name.ends_with('a') => ([*x, *y, *z], 1.),
            [x, y, z, a] if args.contains(',') => ([*x, *y, *z], alpha(a)?),
            [x, y, z, "/", a] if !args.contains(',') => ([*x, *y, *z], alpha(a)?),
            _ => return None,
        };
        let [r, g, b] = match name {
            "rgb" | "rgba" => {
                let channel = |s: &str| {
                    if let Some(v) = s.strip_suffix('%') {
                        number(v, 100.)
                    } else {
                        number(s, 255.)
                    }
                };
                [channel(p[0])?, channel(p[1])?, channel(p[2])?]
            }
            "hsl" | "hsla" => {
                let h = p[0].trim_end_matches("deg").parse::<f64>().ok()?;
                if !h.is_finite() {
                    return None;
                }
                let h = h.rem_euclid(360.) / 60.;
                let s = number(p[1].strip_suffix('%')?, 100.)?;
                let l = number(p[2].strip_suffix('%')?, 100.)?;
                let c = (1. - (2. * l - 1.).abs()) * s;
                let x = c * (1. - (h % 2. - 1.).abs());
                let m = l - c / 2.;
                let triple = match h as u32 {
                    0 => [c, x, 0.],
                    1 => [x, c, 0.],
                    2 => [0., c, x],
                    3 => [0., x, c],
                    4 => [x, 0., c],
                    _ => [c, 0., x],
                };
                triple.map(|v| v + m)
            }
            _ => return None,
        };
        Some(Self([byte(r), byte(g), byte(b), byte(a)]))
    }
    pub fn rgba(self) -> u32 {
        u32::from_be_bytes(self.0)
    }
    pub fn values(self) -> [String; 3] {
        let [r, g, b, a] = self.0;
        let [x, y, z] = [r, g, b].map(|n| n as f64 / 255.);
        let max = x.max(y).max(z);
        let min = x.min(y).min(z);
        let d = max - min;
        let l = (max + min) / 2.;
        let h = if d == 0. {
            0.
        } else if max == x {
            ((y - z) / d).rem_euclid(6.)
        } else if max == y {
            (z - x) / d + 2.
        } else {
            (x - y) / d + 4.
        } * 60.;
        let s = if d == 0. {
            0.
        } else {
            d / (1. - (2. * l - 1.).abs())
        };
        let hsl = format!("{h:.2}, {:.2}%, {:.2}%", s * 100., l * 100.);
        let hex = format!("#{r:02X}{g:02X}{b:02X}");
        if a == 255 {
            [hex, format!("rgb({r}, {g}, {b})"), format!("hsl({hsl})")]
        } else {
            let alpha = a as f64 / 255.;
            [
                format!("{hex}{a:02X}"),
                format!("rgba({r}, {g}, {b}, {alpha:.3})"),
                format!("hsla({hsl}, {alpha:.3})"),
            ]
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn css_formats_and_limits() {
        for text in [
            "#0f08",
            "00FF0088",
            "rgba(0,255,0,0.533)",
            "hsl(-240deg 100% 50% / 53.33%)",
        ] {
            assert_eq!(Color::parse(text), Some(Color([0, 255, 0, 136])))
        }
        for bad in [
            "#zzzz",
            "rgb(256,0,0)",
            "hsl(NaN,0%,0%)",
            "rgba(1,2,3,2)",
            "#１２３",
            "rgb(0,0,)",
        ] {
            assert_eq!(Color::parse(bad), None)
        }
    }
    #[test]
    fn round_trip() {
        for i in 0..=255u8 {
            for c in [
                Color([i, i, i, 255]),
                Color([i, 255 - i, i.wrapping_mul(71), i]),
            ] {
                for s in c.values() {
                    assert_eq!(Color::parse(&s), Some(c), "{s}")
                }
            }
        }
    }
}
