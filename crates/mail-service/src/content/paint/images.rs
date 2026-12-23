//! Pictures (M14): a held-back one keeps no empty area. Small ones
//! (avatars, icons) vanish: their alt text mostly repeats what stands
//! beside them ("faukah" next to the name, "likes" before the count). A
//! larger one leaves its alt text, small and slanted, so the reader knows
//! a picture is missing.

use crate::content::markup::escape;

/// At most this each way: an icon or an avatar.
const SMALL: f32 = 64.0;
/// One known side at most this: an icon, whatever the other.
const ICON: f32 = 24.0;

/// What a held-back picture leaves: its alt text, or nothing.
pub(super) fn held(alt: &str, w: Option<f32>, h: Option<f32>) -> String {
    let alt = alt.trim();
    let small = match (w, h) {
        (Some(w), Some(h)) => w <= SMALL && h <= SMALL,
        (Some(s), None) | (None, Some(s)) => s <= ICON,
        (None, None) => false,
    };
    if alt.is_empty() || small {
        return String::new();
    }
    format!(
        "<span style=\"font-style: italic\">[{}]</span>",
        escape(alt)
    )
}

#[cfg(test)]
mod tests {
    use super::held;

    #[test]
    fn small_pictures_vanish_large_ones_leave_their_alt() {
        assert_eq!(held("faukah", Some(50.0), Some(50.0)), "");
        assert_eq!(held("likes", Some(20.0), Some(20.0)), "");
        assert_eq!(held("star", None, Some(16.0)), "");
        assert_eq!(held("", Some(600.0), Some(200.0)), "");
        assert!(held("This week's films", Some(552.0), Some(240.0)).contains("films]"));
        assert!(
            held("Example Forum", None, Some(40.0)).contains("Forum]"),
            "a logo"
        );
        assert!(
            held("Logo", None, None).contains("Logo"),
            "no size known: kept"
        );
    }
}
