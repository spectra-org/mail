//! The theme a plain mail is recoloured to (M14): in a dark theme dark
//! text moves to the theme's text tone in lightness only (OKLCH, hue kept:
//! brand colours stay recognisable). Mails with backgrounds of their own
//! are not recoloured: they are shown as designed, on their paper.

use super::colour::{Rgb, from_oklch, oklch, parse};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    pub surface: Rgb,
    pub text: Rgb,
}

impl Theme {
    /// From the window's theme colours (`#rrggbb`); dark when the surface is.
    pub fn new(surface: &str, text: &str) -> Theme {
        let surface = parse(surface).unwrap_or(Rgb(0.14, 0.15, 0.23));
        let text = parse(text).unwrap_or(Rgb(0.79, 0.83, 0.96));
        Theme {
            dark: oklch(surface).0 < 0.5,
            surface,
            text,
        }
    }

    pub fn foreground(&self, c: Rgb) -> Rgb {
        let (l, ch, h) = oklch(c);
        if !self.dark || l >= 0.6 {
            return c;
        }
        let t = oklch(self.text).0;
        from_oklch((t - l * 0.35).max(0.65), ch, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_text_lightens_hue_kept() {
        let t = Theme::new("#24273a", "#cad3f5");
        assert!(t.dark);
        assert!(oklch(t.foreground(parse("#222222").unwrap())).0 > 0.65);
        let red = parse("#8a1c1c").unwrap();
        let (_, c, h) = oklch(t.foreground(red));
        let (_, c0, h0) = oklch(red);
        assert!((h - h0).abs() < 0.05 && c > c0 * 0.8);
        let light = Theme::new("#eff1f5", "#4c4f69");
        assert_eq!(light.foreground(red), red);
    }
}
