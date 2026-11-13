//! Fitting a long name into a narrow place: the middle goes, the ends stay.

use std::borrow::Cow;

/// The mark that stands for the cut-out middle.
const ELLIPSIS: &str = "…";

/// `text` when `measure` says it fits `max_width`, else the longest `head…tail` that fits, with a tail
/// at least as long as the head: names that share a prefix differ at the end. A width that has no
/// room for a character beside the ellipsis gives the ellipsis alone.
pub fn elide_middle<'a>(
    text: &'a str,
    max_width: f32,
    measure: impl Fn(&str) -> f32,
) -> Cow<'a, str> {
    if measure(text) <= max_width {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let joined = |kept: usize| {
        let head = kept / 2;
        let tail = kept - head;
        let mut out: String = chars[..head].iter().collect();
        out.push_str(ELLIPSIS);
        out.extend(&chars[chars.len() - tail..]);
        out
    };
    // the widest kept count that fits: the width grows with the count, so bisect.
    let (mut fits, mut over) = (0, chars.len());
    while over - fits > 1 {
        let mid = fits + (over - fits) / 2;
        if measure(&joined(mid)) <= max_width {
            fits = mid;
        } else {
            over = mid;
        }
    }
    Cow::Owned(joined(fits))
}

/// The width of `text` in `font`, summed per glyph.
pub(crate) fn text_width(ui: &egui::Ui, font: &egui::FontId, text: &str) -> f32 {
    ui.fonts_mut(|fonts| text.chars().map(|c| fonts.glyph_width(font, c)).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One point per character.
    fn per_char(text: &str) -> f32 {
        text.chars().count() as f32
    }

    // a split at a byte offset panics on multibyte input; a tail shorter than the head hides what differs.
    #[test]
    fn fits_unchanged_else_head_and_longer_tail_within_the_width() {
        assert_eq!(elide_middle("short", 5.0, per_char), "short");
        let cut = elide_middle("héllo-wörld-ünïcode-✓✓", 9.0, per_char);
        let (head, tail) = cut.split_once('…').expect("the cut text holds an ellipsis");
        assert!(per_char(&cut) <= 9.0);
        assert!(tail.chars().count() >= head.chars().count());
        assert!(cut.ends_with("✓✓") && cut.starts_with("hé"));
        assert_eq!(cut.chars().count(), 9, "the width is used up");
    }

    // a width under the ellipsis still has to give back something drawable, not an empty or oversize text.
    #[test]
    fn a_width_below_the_ellipsis_gives_the_ellipsis() {
        assert_eq!(elide_middle("calendar-timespend", 0.5, per_char), "…");
    }
}
