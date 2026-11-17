//! The row above the value of a Redis key tab: the key, and what the server says about it.

use std::time::Duration;

use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

use crate::engine::health::bytes;
use crate::kv::protocol::{KeyHeader, Ttl};
use crate::ui::icons;
use crate::ui::theme::{self, Tone};

/// What a pill says when the server gave no figure for it: the login may not have run that read.
pub const NOT_SHOWN: &str = "n/a";

/// How long the window waits before it draws a running countdown again: the pill says whole seconds.
const COUNTDOWN_TICK: Duration = Duration::from_secs(1);

/// Corner radius of a header pill: a lozenge, like the pills everywhere else in the app.
const PILL_RADIUS: u8 = 9;
/// Air between a pill's text and its edge.
const PILL_MARGIN_X: i8 = 8;
const PILL_MARGIN_Y: i8 = 2;

/// The row above the value of a key tab: the key, then pills for its type, length, TTL, memory and
/// encoding. Every figure comes from the read that opened the key, so the row asks nothing per
/// frame; a TTL still running is what the clock makes of the one that was read, which is why the
/// window looks again before that pill goes stale.
pub fn show(ui: &mut Ui, header: &KeyHeader) {
    let (glyph, tone) = kind_mark(&header.kind);
    let tone = theme::tone_color(tone);
    let edge = ui.visuals().widgets.noninteractive.bg_stroke.color;
    let kind = if header.kind.is_empty() {
        NOT_SHOWN
    } else {
        header.kind.as_str()
    };
    ui.horizontal(|ui| {
        ui.colored_label(tone, icons::KEY);
        ui.label(header.key.as_str());
        pill(ui, glyph, RichText::new(kind).color(tone), tone);
        pill(
            ui,
            "",
            RichText::new(length_text(&header.kind, header.length)),
            edge,
        );
        pill(
            ui,
            icons::CLOCK_COUNTER_CLOCKWISE,
            RichText::new(ttl_text(&header.ttl, header.read_at.elapsed())),
            edge,
        );
        pill(
            ui,
            icons::HARD_DRIVES,
            RichText::new(memory_text(header.memory)),
            edge,
        );
        pill(
            ui,
            "",
            RichText::new(encoding_text(header.encoding.as_deref())).weak(),
            edge,
        );
    });
    if matches!(header.ttl, Ttl::Left(_)) {
        ui.ctx().request_repaint_after(COUNTDOWN_TICK);
    }
}

/// What the length pill says about a key of `kind` holding `length`: `2 fields` for a hash,
/// `3 items` for a collection, `118 B` for a string, `n/a` when there is no count to show.
pub fn length_text(kind: &str, length: Option<u64>) -> String {
    let unit = match kind.to_ascii_lowercase().as_str() {
        "string" => "B",
        "hash" => "fields",
        _ => "items",
    };
    length.map_or_else(
        || NOT_SHOWN.to_owned(),
        |length| {
            if unit == "B" {
                format!("{length} B")
            } else {
                format!("{length} {unit}")
            }
        },
    )
}

/// What the TTL pill says `elapsed` after the header was read: `no TTL` for a key that never
/// expires, `expires in 4m 12s` for one that does, `expired` once its read time has run out, and
/// `n/a` when the server gave no TTL.
pub fn ttl_text(ttl: &Ttl, elapsed: Duration) -> String {
    match ttl {
        Ttl::Never => "no TTL".to_owned(),
        Ttl::Unknown => NOT_SHOWN.to_owned(),
        Ttl::Left(ms) => {
            let spent = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
            let left = ms.saturating_sub(spent);
            if left == 0 {
                return "expired".to_owned();
            }
            format!("expires in {}", countdown(left))
        }
    }
}

/// What the memory pill says about a key weighing `memory` bytes: the bytes in human units, `n/a`
/// when the login may not run `MEMORY USAGE`.
pub fn memory_text(memory: Option<u64>) -> String {
    memory.map_or_else(|| NOT_SHOWN.to_owned(), bytes)
}

/// What the encoding pill says for an `OBJECT ENCODING` reply of `encoding`, `n/a` when there is
/// none to show.
pub fn encoding_text(encoding: Option<&str>) -> String {
    encoding.map_or_else(|| NOT_SHOWN.to_owned(), str::to_owned)
}

/// Milliseconds left as the shortest form that still says when: `47s`, `4m 12s`, `2h 04m`. A
/// countdown of less than a second left still counts as running, so it never shows `0s`.
fn countdown(ms: u64) -> String {
    let seconds = ms.div_ceil(1_000);
    let (hours, minutes, seconds) = (seconds / 3_600, (seconds / 60) % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m {seconds:02}s")
    } else {
        format!("{seconds}s")
    }
}

/// The glyph and the tone a key type is drawn in: every type its own mark, an unknown type the
/// plain one.
fn kind_mark(kind: &str) -> (&'static str, Tone) {
    match kind.to_ascii_lowercase().as_str() {
        "string" => (icons::CODE, Tone::Str),
        "hash" => (icons::TABLE, Tone::Ident),
        "list" => (icons::LIST, Tone::Key),
        "set" => (icons::STACK, Tone::Variable),
        "zset" => (icons::SORT_ASCENDING, Tone::Number),
        "stream" => (icons::BROADCAST, Tone::Keyword),
        _ => (icons::KEY, Tone::Plain),
    }
}

/// One pill of the header row: `glyph` in `color`, then `text`, in a frame outlined in `color`.
fn pill(ui: &mut Ui, glyph: &str, text: RichText, color: Color32) {
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(PILL_RADIUS)
        .inner_margin(Margin::symmetric(PILL_MARGIN_X, PILL_MARGIN_Y))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if !glyph.is_empty() {
                    ui.colored_label(color, glyph);
                }
                ui.label(text);
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    // A hash counts fields, a collection counts items and a string counts bytes: one unit for all
    // three labels a 118-byte value "118 items" and a two-field hash "2 items".
    #[test]
    fn the_length_pill_counts_in_the_unit_of_the_type() {
        assert_eq!(length_text("hash", Some(2)), "2 fields");
        assert_eq!(length_text("set", Some(3)), "3 items");
        assert_eq!(length_text("string", Some(118)), "118 B");
        assert_eq!(length_text("", None), NOT_SHOWN);
    }

    // The countdown is what the clock makes of the one TTL that was read: a pill that ignores the
    // time spent since that read stands still, and one that keeps counting under zero tells the
    // user a key expires in a negative time.
    #[test]
    fn the_ttl_pill_counts_down_from_the_one_read_it_was_given() {
        assert_eq!(ttl_text(&Ttl::Never, Duration::ZERO), "no TTL");
        assert_eq!(ttl_text(&Ttl::Unknown, Duration::ZERO), NOT_SHOWN);
        let five_minutes = Ttl::Left(300_000);
        assert_eq!(ttl_text(&five_minutes, Duration::ZERO), "expires in 5m 00s");
        assert_eq!(
            ttl_text(&five_minutes, Duration::from_secs(48)),
            "expires in 4m 12s"
        );
        assert_eq!(ttl_text(&five_minutes, Duration::from_secs(301)), "expired");
        assert_eq!(
            ttl_text(&Ttl::Left(47_000), Duration::ZERO),
            "expires in 47s"
        );
        assert_eq!(
            ttl_text(&Ttl::Left(7_260_000), Duration::ZERO),
            "expires in 2h 01m"
        );
        assert_eq!(ttl_text(&Ttl::Left(400), Duration::ZERO), "expires in 1s");
    }
}
