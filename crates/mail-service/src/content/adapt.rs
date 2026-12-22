//! The adapted look (M9): in a dark theme light backgrounds become the
//! theme's surface tones and dark text its text tone, each colour moved
//! in lightness only (OKLCH, hue kept: brand colours stay recognisable).
//! In a light theme, and for the original look, colours stay.

use super::colour::{Rgb, from_oklch, oklch, parse, to_hex};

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

    pub fn background(&self, c: Rgb) -> Rgb {
        let (l, ch, h) = oklch(c);
        if !self.dark || l <= 0.5 {
            return c;
        }
        let s = oklch(self.surface).0;
        from_oklch((s + (1.0 - l) * 0.5).min(0.45), ch * 0.7, h)
    }

    pub fn foreground(&self, c: Rgb) -> Rgb {
        let (l, ch, h) = oklch(c);
        if !self.dark || l >= 0.6 {
            return c;
        }
        let t = oklch(self.text).0;
        from_oklch((t - l * 0.35).max(0.65), ch, h)
    }

    /// A CSS declaration's value for `prop`, adapted.
    pub fn value(&self, prop: &str, v: &str) -> String {
        let bg = matches!(prop, "background" | "background-color" | "bgcolor");
        let fg = matches!(prop, "color" | "border-color");
        match parse(v) {
            Some(c) if bg => to_hex(self.background(c)),
            Some(c) if fg => to_hex(self.foreground(c)),
            _ => v.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_theme_moves_light_backgrounds_and_dark_text() {
        let t = Theme::new("#24273a", "#cad3f5");
        assert!(t.dark);
        let bg = oklch(parse(&t.value("background-color", "#ffffff")).unwrap()).0;
        assert!(bg < 0.45, "{bg}");
        let fg = oklch(parse(&t.value("color", "#222222")).unwrap()).0;
        assert!(fg > 0.65, "{fg}");
        // Hue kept: a dark red heading becomes a light red.
        let (_, c, h) = oklch(parse(&t.value("color", "#8a1c1c")).unwrap());
        let (_, c0, h0) = oklch(parse("#8a1c1c").unwrap());
        assert!((h - h0).abs() < 0.05 && c > c0 * 0.8);
        assert_eq!(t.value("color", "#eeeeee"), "#eeeeee", "light text stays");
        let light = Theme::new("#eff1f5", "#4c4f69");
        assert_eq!(light.value("background-color", "#ffffff"), "#ffffff");
    }
}
