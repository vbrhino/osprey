//! One value in the shape it has: a JSON tree, an epoch with its date, a hex dump, or text.
//!
//! The grid and the value pane both read through here, so a cell is called the same thing in the
//! row and in the pane, and Elasticsearch documents and Pulsar payloads take the same view.

use std::sync::Arc;

use chrono::{Local, TimeZone};
use egui::RichText;

use crate::engine::health::bytes;
use crate::ui::theme::{self, Tone};

/// Bytes of a value the view reads; what follows them is only named.
pub const MAX_VALUE_BYTES: usize = 1 << 20;

/// Items of one JSON array the view draws; it names the rest instead of laying them out.
pub const MAX_ARRAY_ITEMS: usize = 1_000;

/// Fields of one JSON object the view draws; it names the rest instead of laying them out.
pub const MAX_OBJECT_FIELDS: usize = 1_000;

/// Bytes of a value one line of the hex dump covers.
const HEX_BYTES: usize = 16;

/// Whole numbers the view reads as a moment in seconds: 2001 through 2096.
const SECONDS: std::ops::Range<i64> = 1_000_000_000..4_000_000_000;

/// Whole numbers the view reads as a moment in milliseconds: the same years, a thousand times over.
const MILLIS: std::ops::Range<i64> = 1_000_000_000_000..4_000_000_000_000;

/// How the moment behind an epoch is spelled, in the zone the app runs in.
const MOMENT: &str = "%Y-%m-%d %H:%M:%S";

/// What the value view makes of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A JSON object or array, drawn as a tree.
    Json,
    /// A whole number standing for a moment, drawn beside that moment.
    Epoch,
    /// Bytes that are no text, drawn as a hex dump.
    Hex,
    /// Anything else, drawn as wrapped text.
    Text,
}

impl Kind {
    /// The word the pane names the value with.
    pub fn label(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Epoch => "epoch",
            Self::Hex => "hex",
            Self::Text => "text",
        }
    }
}

/// One value as the view holds it: the bytes it draws, whether more followed them, and what they
/// turned out to be.
#[derive(Clone)]
pub struct Value {
    /// The bytes the view draws: at most [`MAX_VALUE_BYTES`] of them, ending on a character boundary.
    bytes: Arc<[u8]>,
    /// Bytes the value holds, whether or not the view drew all of them.
    total: usize,
    /// What the bytes it drew are.
    kind: Kind,
    /// The parsed document, kept for [`Kind::Json`] so no frame parses it again.
    json: Option<Arc<serde_json::Value>>,
    /// The local date-time, kept for [`Kind::Epoch`].
    moment: Option<String>,
}

impl Value {
    /// The view's reading of `source`: its first [`MAX_VALUE_BYTES`] bytes as JSON, an epoch, a hex
    /// dump or text.
    pub fn of(source: &[u8]) -> Self {
        let kept: Arc<[u8]> = Arc::from(cut(source, MAX_VALUE_BYTES));
        let mut value = Self {
            total: source.len(),
            kind: Kind::Text,
            json: None,
            moment: None,
            bytes: Arc::clone(&kept),
        };
        let Ok(text) = std::str::from_utf8(&kept) else {
            value.kind = Kind::Hex;
            return value;
        };
        if let Some(document) = document(text) {
            value.kind = Kind::Json;
            value.json = Some(Arc::new(document));
        } else if let Some(at) = moment_text(text) {
            value.kind = Kind::Epoch;
            value.moment = Some(at);
        }
        value
    }

    /// What the value turned out to be.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The bytes the view draws.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Whether bytes followed the ones the view kept.
    pub fn truncated(&self) -> bool {
        self.total > self.bytes.len()
    }

    /// What the pane says the value is: `text · 9 B`, and `text · 1,0 MB of 3,0 MB` when the view
    /// cut the value short.
    pub fn label(&self) -> String {
        let kept = bytes(self.bytes.len() as u64);
        let size = if self.truncated() {
            format!("{kept} of {}", bytes(self.total as u64))
        } else {
            kept
        };
        format!("{} · {size}", self.kind.label())
    }
}

/// The value of one cell, read on the frame that first shows it and handed back to every frame that
/// shows that cell on. A pane holds one cell's value at a time — the one the user is looking at — so
/// walking a thousand cells costs one value, not a thousand.
pub fn cached(ui: &egui::Ui, cell: Cell, source: &[u8]) -> Arc<Value> {
    let id = ui.scope_id().with(CACHE);
    ui.ctx().data_mut(|data| {
        let entry = data.get_temp_mut_or_insert_with(id, Entry::default);
        if !entry.holds(cell, source) {
            *entry = Entry::of(cell, source);
        }
        Arc::clone(entry.value.as_ref().expect("an entry always holds a value"))
    })
}

/// Which cell a pane shows: its grid slot, row and column.
pub type Cell = (usize, usize, usize);

/// What a pane shows: the cell it was read from and the value of that cell, one at a time.
#[derive(Clone, Default)]
struct Entry {
    /// The cell this value belongs to; `None` while the pane shows nothing.
    cell: Option<Cell>,
    /// Bytes it was made from.
    len: usize,
    /// The value a frame draws.
    value: Option<Arc<Value>>,
}

impl Entry {
    /// The entry for `source` of cell `cell`.
    fn of(cell: Cell, source: &[u8]) -> Self {
        Self {
            cell: Some(cell),
            len: source.len(),
            value: Some(Arc::new(Value::of(source))),
        }
    }

    /// Whether this entry is the value of exactly this cell: the same cell, the same number of bytes
    /// and the same bytes at both ends. A cell read again with other text is another value; only the
    /// ends are compared, so a megabyte is never walked every frame to find out.
    fn holds(&self, cell: Cell, source: &[u8]) -> bool {
        let edge = source.len().min(EDGE);
        self.cell == Some(cell)
            && self.len == source.len()
            && self.value.as_ref().is_some_and(|value| {
                let kept = &value.bytes;
                kept.starts_with(&source[..edge.min(kept.len())])
                    && (source.len() > kept.len() || kept.ends_with(&source[source.len() - edge..]))
            })
    }
}

/// Bytes at the front of a value that are compared to tell one cell's text from another's.
const EDGE: usize = 64;

/// What a pane's [`egui::Ui`] keeps the value it last showed under.
const CACHE: &str = "value view cache";

/// Draws `value` in the shape it has: a JSON tree, a number beside its date, a hex dump, or wrapped
/// text; a value the view cut short says so above it.
pub fn show(ui: &mut egui::Ui, value: &Value) {
    if value.truncated() {
        ui.weak(format!(
            "first {} of {}",
            bytes(value.bytes.len() as u64),
            bytes(value.total as u64)
        ));
    }
    match value.kind {
        Kind::Json => {
            if let Some(document) = &value.json {
                egui::ScrollArea::vertical().show(ui, |ui| show_json(ui, document, ""));
            }
        }
        Kind::Epoch => {
            let text = String::from_utf8_lossy(&value.bytes);
            ui.horizontal(|ui| {
                ui.label(RichText::new(text.trim()).monospace());
                if let Some(moment) = &value.moment {
                    ui.weak(moment);
                }
            });
        }
        Kind::Hex => show_hex(ui, &value.bytes),
        Kind::Text => {
            let text = String::from_utf8_lossy(&value.bytes);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(text.as_ref()).monospace())
                        .wrap()
                        .selectable(false),
                );
            });
        }
    }
}

/// The local date-time of a whole number standing for a moment, `YYYY-MM-DD HH:MM:SS`; None for any
/// other text, and for a number outside the years the view reads.
pub fn moment_text(text: &str) -> Option<String> {
    let value: i64 = text.trim().parse().ok()?;
    let at = if MILLIS.contains(&value) {
        value / 1_000
    } else if SECONDS.contains(&value) {
        value
    } else {
        return None;
    };
    Local
        .timestamp_opt(at, 0)
        .single()
        .map(|moment| moment.format(MOMENT).to_string())
}

/// The first `max` bytes of `source`, ending before a character a byte cut would split.
fn cut(source: &[u8], max: usize) -> &[u8] {
    if source.len() <= max {
        return source;
    }
    let mut end = max;
    // a byte of the form `10xxxxxx` continues the character before it: the cut backs off to where a
    // character begins, so the text it keeps is whole characters to the last one
    while end > 0 && source[end] & 0b1100_0000 == 0b1000_0000 {
        end -= 1;
    }
    &source[..end]
}

/// The one-line form of the JSON document in `text`: None when `text` holds no document, or is
/// already one line, which is how the grid draws a cell without rebuilding it.
pub fn compact_json(text: &str) -> Option<String> {
    if !text.contains('\n') {
        return None;
    }
    serde_json::to_string(&document(text)?).ok()
}

/// The JSON document `text` holds: an object or an array, and nothing else — a number, a quoted
/// string or a stray bracket is text the user has to read as it came.
fn document(text: &str) -> Option<serde_json::Value> {
    let trimmed = text.trim_start();
    if !(trimmed.starts_with('{') || trimmed.starts_with('[')) {
        return None;
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(document @ (serde_json::Value::Object(_) | serde_json::Value::Array(_))) => {
            Some(document)
        }
        _ => None,
    }
}

/// Draws one JSON value: an object or an array of more than nothing opens on a header, everything
/// else is one line; `path` salts which of them are open.
fn show_json(ui: &mut egui::Ui, value: &serde_json::Value, path: &str) {
    match value {
        serde_json::Value::Object(fields) => {
            for (key, child) in fields.iter().take(MAX_OBJECT_FIELDS) {
                let at = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                match group(child) {
                    Some(count) => header(ui, key, &count, &at, child),
                    None => line(ui, &format!("{key}:"), Tone::Key, child),
                }
            }
            if fields.len() > MAX_OBJECT_FIELDS {
                ui.weak(format!(
                    "… {} more fields",
                    fields.len() - MAX_OBJECT_FIELDS
                ));
            }
        }
        serde_json::Value::Array(items) => {
            for (index, item) in items.iter().enumerate().take(MAX_ARRAY_ITEMS) {
                let at = format!("{path}[{index}]");
                match group(item) {
                    Some(count) => header(ui, &index.to_string(), &count, &at, item),
                    None => line(ui, &format!("{index}:"), Tone::Comment, item),
                }
            }
            if items.len() > MAX_ARRAY_ITEMS {
                ui.weak(format!("… {} more items", items.len() - MAX_ARRAY_ITEMS));
            }
        }
        leaf => line(ui, "", Tone::Plain, leaf),
    }
}

/// How a JSON value opens on a header: `{3 fields}` for an object, `[4 items]` for an array, and
/// None for a leaf, which has no header of its own.
fn group(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(fields) if !fields.is_empty() => {
            Some(format!("{{{} fields}}", fields.len()))
        }
        serde_json::Value::Array(items) if !items.is_empty() => {
            Some(format!("[{} items]", items.len()))
        }
        _ => None,
    }
}

/// A header of the tree: the name of a group and how much it holds; whether it is open is kept under
/// `at`, the path it sits at, so two groups of the same name open on their own.
fn header(ui: &mut egui::Ui, name: &str, count: &str, at: &str, child: &serde_json::Value) {
    egui::CollapsingHeader::new(format!("{name} {count}"))
        .id_salt(at)
        .show(ui, |ui| show_json(ui, child, at));
}

/// One line of the tree: the name of a leaf, then the leaf itself.
fn line(ui: &mut egui::Ui, name: &str, tone: Tone, value: &serde_json::Value) {
    ui.horizontal(|ui| {
        if !name.is_empty() {
            ui.colored_label(theme::tone_color(tone), name);
        }
        show_scalar(ui, value);
    });
}

/// Draws one scalar of a JSON document: a string quoted, a number beside the moment it stands for,
/// a flag or a null as a keyword, an empty object or array as itself. The document pane draws its
/// fields through here, so a value reads the same in the tree as it does beside its field name.
pub fn show_scalar(ui: &mut egui::Ui, value: &serde_json::Value) {
    match value {
        serde_json::Value::String(text) => {
            ui.colored_label(theme::tone_color(Tone::Str), format!("\"{text}\""));
        }
        number @ serde_json::Value::Number(_) => {
            let text = number.to_string();
            ui.colored_label(theme::tone_color(Tone::Number), &text);
            if let Some(moment) = moment_text(&text) {
                ui.weak(moment);
            }
        }
        flag @ (serde_json::Value::Bool(_) | serde_json::Value::Null) => {
            ui.colored_label(theme::tone_color(Tone::Keyword), flag.to_string());
        }
        empty => {
            // an empty object or array is a leaf: the user reads that the field is there and
            // holds nothing, rather than a row that shows nothing at all
            ui.colored_label(
                theme::tone_color(Tone::Comment),
                match empty {
                    serde_json::Value::Object(_) => "{}",
                    _ => "[]",
                },
            );
        }
    }
}

/// The bytes as a hex dump: the offset, the bytes, and what of them is printable; only the lines on
/// screen are laid out.
fn show_hex(ui: &mut egui::Ui, value: &[u8]) {
    let height = ui.text_style_height(&egui::TextStyle::Monospace);
    egui::ScrollArea::vertical().show_rows(
        ui,
        height,
        value.len().div_ceil(HEX_BYTES),
        |ui, rows| {
            for row in rows {
                ui.label(RichText::new(hex_line(value, row)).monospace());
            }
        },
    );
}

/// Line `row` of the dump of `all`: the byte offset, the [`HEX_BYTES`] bytes from there in hex, and
/// those bytes with everything that is not printable standing as a dot.
fn hex_line(all: &[u8], row: usize) -> String {
    let at = row * HEX_BYTES;
    let line = &all[at..(at + HEX_BYTES).min(all.len())];
    let hex = line
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join(" ");
    let ascii: String = line
        .iter()
        .map(|&byte| {
            if byte.is_ascii_graphic() || byte == b' ' {
                char::from(byte)
            } else {
                '.'
            }
        })
        .collect();
    format!(
        "{at:08x}  {hex:<width$}  {ascii}",
        width = HEX_BYTES * 3 - 1
    )
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;

    /// The moment a test reads back out of an epoch, in the zone the app runs in.
    fn moment(millis: i64) -> String {
        Local
            .timestamp_millis_opt(millis)
            .single()
            .expect("a moment in range")
            .format(MOMENT)
            .to_string()
    }

    /// The text a value draws in a pane of its own, `high` points tall: egui leaves what does not
    /// fit out, so a long value is only counted in a window with room for it.
    fn shown_in(value: &Value, high: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(400.0, high),
                )),
                ..Default::default()
            },
            |ui| show(ui, value),
        );
        let drawn = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        drawn
    }

    /// The text a value draws in a window of the height a pane has on screen.
    fn drawn(value: &Value) -> Vec<String> {
        shown_in(value, 600.0)
    }

    // the tree is the point of the view: a document that parses draws its leaves, and a whole number
    // in the years an epoch is read for carries its date where it stands.
    #[test]
    fn a_json_document_draws_its_tree_and_an_epoch_leaf_its_date() {
        let value = Value::of(br#"{"user":7,"since":1763290000000}"#);
        assert_eq!(value.kind(), Kind::Json);
        let drawn = drawn(&value);
        assert!(drawn.iter().any(|text| text == "user:"), "{drawn:?}");
        assert!(drawn.iter().any(|text| text == "7"), "{drawn:?}");
        assert!(
            drawn.iter().any(|text| *text == moment(1_763_290_000_000)),
            "the date of `since`: {drawn:?}"
        );
        assert_eq!(
            drawn
                .iter()
                .filter(|text| text.contains("1970-01-01"))
                .count(),
            0,
            "`7` is a count, not a moment in 1970"
        );
    }

    // a whole value that is an epoch reads as one, in seconds and in milliseconds alike; a number
    // outside the years the view reads, or a number that is not whole, is text.
    #[test]
    fn a_value_that_is_a_moment_shows_it_and_a_number_outside_the_years_does_not() {
        for (text, wanted) in [
            ("1763290000000", Some(moment(1_763_290_000_000))),
            ("1763290000", Some(moment(1_763_290_000_000))),
            ("7", None),
            ("9999999999999999", None),
            ("1763290000.5", None),
        ] {
            let value = Value::of(text.as_bytes());
            let expected = if wanted.is_some() {
                Kind::Epoch
            } else {
                Kind::Text
            };
            assert_eq!(value.kind(), expected, "`{text}`");
            let drawn = drawn(&value);
            assert!(
                drawn.iter().any(|shown| shown == text.trim()),
                "`{text}` itself: {drawn:?}"
            );
            match wanted {
                Some(at) => {
                    assert_eq!(
                        drawn.iter().filter(|shown| shown == &&at).count(),
                        1,
                        "the date of `{text}`: {drawn:?}"
                    );
                }
                None => assert_eq!(drawn.len(), 1, "`{text}` shows no date: {drawn:?}"),
            }
        }
    }

    // bytes that are no text at all are read as what they are: an offset, the bytes in hex, and a
    // column of dots for the bytes that print as nothing.
    #[test]
    fn bytes_that_are_no_text_draw_a_hex_line() {
        let value = Value::of(&[0x00, 0xff, 0x10]);
        assert_eq!(value.kind(), Kind::Hex);
        let line = drawn(&value)
            .into_iter()
            .find(|text| text.starts_with("00000000"))
            .expect("the hex line");
        assert!(line.contains("00 ff 10"), "{line}");
        assert!(line.trim_end().ends_with("..."), "the ASCII column: {line}");
    }

    // the cap is what keeps a pane from parsing a giant value every time the window repaints: only
    // the first MiB is read, and the pane says so over what it drew.
    #[test]
    fn a_value_over_the_cap_is_cut_to_it_and_says_so() {
        let mut big = String::from("{\"a\":\"");
        let fill = 3 * MAX_VALUE_BYTES - big.len() - 2;
        big.push_str(&"x".repeat(fill));
        big.push_str("\"}");
        assert_eq!(big.len(), 3 * MAX_VALUE_BYTES, "a value of three MiB");
        let value = Value::of(big.as_bytes());
        assert_eq!(
            value.bytes().len(),
            MAX_VALUE_BYTES,
            "the view keeps only its first MiB"
        );
        assert_eq!(value.kind(), Kind::Text, "the cut is no whole document");
        assert!(value.truncated());
        assert_eq!(value.label(), "text · 1,0 MB of 3,0 MB");
        assert!(
            drawn(&value)
                .iter()
                .any(|text| text == "first 1,0 MB of 3,0 MB"),
            "the note over the value"
        );
    }

    // a value of more items than the view draws is not a wall of rows laid out for a frame that
    // shows none of them: the view draws a thousand of them and names the rest.
    #[test]
    fn an_array_over_the_cap_draws_a_thousand_items_and_names_the_rest() {
        let items: Vec<String> = (0..2_500).map(|index| format!("{index}")).collect();
        let text = format!("[{}]", items.join(","));
        let value = Value::of(text.as_bytes());
        assert_eq!(value.kind(), Kind::Json);
        let drawn = shown_in(&value, 30_000.0);
        assert!(
            drawn.iter().any(|text| text == "… 1500 more items"),
            "the count of what is left out, {} rows drawn",
            drawn.len()
        );
        assert!(drawn.iter().any(|text| text == "999:"), "row 999 is drawn");
        assert!(
            !drawn.iter().any(|text| text == "1000:"),
            "the rest is not drawn"
        );
    }

    /// Runs one frame of `show` over the value `cached` hands back for `cell`, and returns it.
    fn frame_of(ctx: &egui::Context, cell: Cell, source: &[u8]) -> Arc<Value> {
        let mut taken = None;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(400.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let value = cached(ui, cell, source);
                show(ui, &value);
                taken = Some(value);
            },
        );
        output.drop_without_applying_deltas();
        taken.expect("the value of the cell")
    }

    // the pane repaints on every frame of its own; the value under it is read once, on the frame
    // that selects the cell: a re-parse would build another value, so the same one over ten frames
    // is the count the perf card asks for. The document is under the cap, so the JSON tree is what
    // is kept and drawn.
    #[test]
    fn a_json_cell_shown_over_ten_frames_is_parsed_once() {
        let ctx = egui::Context::default();
        let mut document = String::from("{\"a\":[");
        for index in 0..2_000 {
            document.push_str(&format!("{{\"n\":{index},\"s\":\"value {index}\"}},"));
        }
        document.truncate(document.len() - 1);
        document.push_str("]}");
        assert!(document.len() < MAX_VALUE_BYTES, "a value under the cap");

        let first = frame_of(&ctx, (0, 7, 3), document.as_bytes());
        assert_eq!(first.kind(), Kind::Json);
        for _ in 1..10 {
            let again = frame_of(&ctx, (0, 7, 3), document.as_bytes());
            assert!(Arc::ptr_eq(&first, &again), "a frame read the cell again");
        }
    }

    // the cell id is the grid's address of a cell, and a query run again puts other text at the
    // same address: a pane that answers from the id alone keeps showing the cell that was there.
    #[test]
    fn the_same_cell_with_other_bytes_is_read_again() {
        let ctx = egui::Context::default();
        let before = frame_of(&ctx, (0, 1, 1), b"{\"a\":1}");
        let after = frame_of(&ctx, (0, 1, 1), b"{\"a\":2}");
        assert!(!Arc::ptr_eq(&before, &after));
        assert_eq!(after.bytes(), br#"{"a":2}"#);
        let longer = frame_of(&ctx, (0, 1, 1), b"{\"a\":22}");
        assert_eq!(
            longer.bytes(),
            br#"{"a":22}"#,
            "another length is another value"
        );
    }

    // a cut inside a character would leave half of it in the text and turn a text value into hex:
    // the view backs off to where the character began.
    #[test]
    fn a_cut_inside_a_multibyte_character_keeps_the_text_whole() {
        let mut text = "a".repeat(MAX_VALUE_BYTES - 1);
        text.push('é');
        text.push_str("tail");
        let value = Value::of(text.as_bytes());
        assert_eq!(
            value.bytes().len(),
            MAX_VALUE_BYTES - 1,
            "the cut backs off"
        );
        assert_eq!(
            value.kind(),
            Kind::Text,
            "the kept bytes are whole characters"
        );
        assert!(value.truncated());
    }

    // a stray bracket, an unfinished object and a bare string are text the user reads as it came;
    // an object behind whitespace is still the document it is.
    #[test]
    fn only_an_object_or_an_array_is_a_document() {
        for text in ["[oops", "{", "\"x\"", "7", "true"] {
            assert_eq!(Value::of(text.as_bytes()).kind(), Kind::Text, "`{text}`");
        }
        for text in ["  \n{\"a\":1}", "\t[1,2]"] {
            assert_eq!(Value::of(text.as_bytes()).kind(), Kind::Json, "`{text}`");
        }
    }

    // an object of ten thousand keys would lay out ten thousand rows for a frame that shows a few:
    // the view draws a thousand fields and names the rest, as it does for an array.
    #[test]
    fn an_object_over_the_cap_draws_a_thousand_fields_and_names_the_rest() {
        let fields: Vec<String> = (0..1_500)
            .map(|index| format!("\"k{index}\":{index}"))
            .collect();
        let text = format!("{{{}}}", fields.join(","));
        let value = Value::of(text.as_bytes());
        let drawn = shown_in(&value, 30_000.0);
        assert!(
            drawn.iter().any(|text| text == "… 500 more fields"),
            "{} rows drawn",
            drawn.len()
        );
        let rows = drawn.iter().filter(|text| text.starts_with('k')).count();
        assert_eq!(rows, 1_000, "the rest is not drawn");
    }
}
