//! CSS colours and OKLCH (Björn Ottosson's Oklab), for the adapted look.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub f32, pub f32, pub f32);

const NAMED: [(&str, u32); 22] = [
    ("white", 0xffffff),
    ("black", 0x000000),
    ("red", 0xff0000),
    ("green", 0x008000),
    ("blue", 0x0000ff),
    ("yellow", 0xffff00),
    ("gray", 0x808080),
    ("grey", 0x808080),
    ("silver", 0xc0c0c0),
    ("navy", 0x000080),
    ("maroon", 0x800000),
    ("purple", 0x800080),
    ("teal", 0x008080),
    ("orange", 0xffa500),
    ("whitesmoke", 0xf5f5f5),
    ("gainsboro", 0xdcdcdc),
    ("lightgray", 0xd3d3d3),
    ("lightgrey", 0xd3d3d3),
    ("darkgray", 0xa9a9a9),
    ("dimgray", 0x696969),
    ("ivory", 0xfffff0),
    ("beige", 0xf5f5dc),
];

fn hex(v: u32) -> Rgb {
    Rgb(
        ((v >> 16) & 0xff) as f32 / 255.0,
        ((v >> 8) & 0xff) as f32 / 255.0,
        (v & 0xff) as f32 / 255.0,
    )
}

/// `#abc`, `#aabbcc`, `rgb(1, 2, 3)`, `rgba(…)` (alpha dropped), a few names.
pub fn parse(s: &str) -> Option<Rgb> {
    let s = s
        .trim()
        .trim_end_matches("!important")
        .trim()
        .to_ascii_lowercase();
    if let Some(h) = s.strip_prefix('#') {
        let v = match h.len() {
            3 => {
                let n = u32::from_str_radix(h, 16).ok()?;
                ((n >> 8) & 0xf) * 0x110000 + ((n >> 4) & 0xf) * 0x1100 + (n & 0xf) * 0x11
            }
            6 => u32::from_str_radix(h, 16).ok()?,
            _ => return None,
        };
        return Some(hex(v));
    }
    if let Some(inner) = s.strip_prefix("rgb(").or_else(|| s.strip_prefix("rgba(")) {
        let p: Vec<f32> = inner
            .trim_end_matches(')')
            .split([',', ' ', '/'])
            .filter(|x| !x.is_empty())
            .take(3)
            .map(|x| x.trim_end_matches('%').parse::<f32>().ok())
            .collect::<Option<_>>()?;
        if p.len() == 3 {
            return Some(Rgb(p[0] / 255.0, p[1] / 255.0, p[2] / 255.0));
        }
        return None;
    }
    NAMED.iter().find(|(n, _)| *n == s).map(|(_, v)| hex(*v))
}

pub fn to_hex(c: Rgb) -> String {
    let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
}

fn lin(x: f32) -> f32 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

fn gam(x: f32) -> f32 {
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

/// (L, C, h) with L in 0..1.
pub fn oklch(c: Rgb) -> (f32, f32, f32) {
    let (r, g, b) = (lin(c.0), lin(c.1), lin(c.2));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let ll = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    (ll, (a * a + bb * bb).sqrt(), bb.atan2(a))
}

pub fn from_oklch(l: f32, c: f32, h: f32) -> Rgb {
    let (a, b) = (c * h.cos(), c * h.sin());
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    Rgb(
        gam(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        gam(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_),
        gam(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_round_trips() {
        assert_eq!(parse("#fff"), Some(Rgb(1.0, 1.0, 1.0)));
        assert_eq!(to_hex(parse("rgb(26, 115, 232)").unwrap()), "#1a73e8");
        assert_eq!(to_hex(parse("White !important").unwrap()), "#ffffff");
        assert!(parse("url(x)").is_none());
        let c = parse("#8a1c1c").unwrap();
        let (l, ch, h) = oklch(c);
        assert_eq!(to_hex(from_oklch(l, ch, h)), "#8a1c1c");
        assert!(oklch(parse("#ffffff").unwrap()).0 > 0.99);
    }
}
