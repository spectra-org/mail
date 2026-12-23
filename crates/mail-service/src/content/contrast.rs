//! Readable text (M13): WCAG contrast, and the nearest readable colour of
//! the same hue when an author's or a theme's colour falls short.

use super::colour::{Rgb, from_oklch, oklch};

/// WCAG AA for body text.
pub const MIN: f32 = 4.5;

fn lin(x: f32) -> f32 {
    if x <= 0.039_28 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(c: Rgb) -> f32 {
    0.2126 * lin(c.0.clamp(0.0, 1.0))
        + 0.7152 * lin(c.1.clamp(0.0, 1.0))
        + 0.0722 * lin(c.2.clamp(0.0, 1.0))
}

pub fn ratio(a: Rgb, b: Rgb) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `fg` if it reads on `bg`, else the same hue moved in lightness away
/// from `bg` until it does (black or white at the end).
pub fn readable(fg: Rgb, bg: Rgb) -> Rgb {
    if ratio(fg, bg) >= MIN {
        return fg;
    }
    let black = Rgb(0.0, 0.0, 0.0);
    let white = Rgb(1.0, 1.0, 1.0);
    let darker = ratio(black, bg) >= ratio(white, bg);
    let (l, c, h) = oklch(fg);
    let mut l = l;
    for _ in 0..100 {
        l += if darker { -0.01 } else { 0.01 };
        if !(0.0..=1.0).contains(&l) {
            break;
        }
        // Less chroma near the ends keeps the colour inside sRGB.
        let edge = if darker { l } else { 1.0 - l };
        let x = from_oklch(l, c.min(edge * 0.4), h);
        if ratio(x, bg) >= MIN + 0.05 {
            return x;
        }
    }
    if darker { black } else { white }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::colour::parse;

    #[test]
    fn ratios_and_fixes() {
        let (w, b) = (parse("#fff").unwrap(), parse("#000").unwrap());
        assert!((ratio(w, b) - 21.0).abs() < 0.1);
        let dark = parse("#0d0d12").unwrap();
        let fixed = readable(parse("#111111").unwrap(), dark);
        assert!(ratio(fixed, dark) >= MIN);
        let grey = parse("#999999").unwrap();
        let on_white = readable(grey, w);
        assert!(ratio(on_white, w) >= MIN && luminance(on_white) < luminance(grey));
        assert_eq!(
            readable(parse("#333333").unwrap(), w),
            parse("#333333").unwrap()
        );
        // Hue kept: a light blue on dark navy stays blue.
        let link = readable(parse("#1a73e8").unwrap(), parse("#17172a").unwrap());
        assert!(link.2 > link.0, "{link:?}");
    }
}
