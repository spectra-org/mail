//! The theme a mail is recoloured to (M14): in a dark theme dark text moves
//! to the theme's text tone in lightness only (OKLCH, hue kept: brand
//! colours stay recognisable). A designed mail's backgrounds move with it
//! when the user picks the adapted look (HR1c): white becomes the theme's
//! surface, light greys a step above it, brand colours darker, hue kept;
//! its text is then made readable on what it lands on.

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

    /// A mail's background in this theme. Light: as is, white the surface.
    /// Dark: lightness turned over so white lands on the surface and light
    /// greys a little above it (the order of the layers kept as steps);
    /// colours darker, hue and most chroma kept; dark ones stay.
    pub fn background(&self, c: Rgb) -> Rgb {
        let (l, ch, h) = oklch(c);
        let s = oklch(self.surface).0;
        if l > 0.985 && ch < 0.02 {
            return self.surface;
        }
        if !self.dark || l <= s + 0.05 {
            return c;
        }
        if ch >= 0.04 {
            return from_oklch((l * 0.62).clamp(s + 0.06, 0.48), ch * 0.85, h);
        }
        let (_, sc, sh) = oklch(self.surface);
        from_oklch(s + ((1.0 - l) * 1.5).min(0.2), sc, sh)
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

    #[test]
    fn backgrounds_turn_over_in_a_dark_theme() {
        let t = Theme::new("#24273a", "#cad3f5");
        let s = oklch(t.surface).0;
        assert_eq!(t.background(parse("#ffffff").unwrap()), t.surface);
        let page = oklch(t.background(parse("#f3f3f3").unwrap())).0;
        let excerpt = oklch(t.background(parse("#f8f8f8").unwrap())).0;
        assert!(
            page > excerpt && excerpt > s && page < s + 0.2,
            "{page} {excerpt} {s}"
        );
        let blue = parse("#0088cc").unwrap();
        let (l, _, h) = oklch(t.background(blue));
        assert!(l < 0.5 && (h - oklch(blue).2).abs() < 0.05);
        let night = parse("#0d0d12").unwrap();
        assert_eq!(t.background(night), night);
    }
}
