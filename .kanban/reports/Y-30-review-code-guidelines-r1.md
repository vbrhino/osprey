# Y-30 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; no `#[allow]`; no `unwrap()` outside tests; new items carry one-line `///`.

## Findings

- src/model/format.rs `day` (~l.190-205) — `&text[..4]`, `&text[5..7]`, `&text[8..10]` slice by byte index after only a byte-length and ASCII-`-` check. Bytes 4 and 7 being `-` make 4..7 safe, but 10 is not guaranteed to be a char boundary: a `date`/`datetime` cell like `2026-11-1日…` (ES `date` fields carry arbitrary source strings) panics in the paint loop and in copy. Fix: `text.get(0..4)` / `get(5..7)` / `get(8..10)` (or check `bytes[..4]`, `bytes[5..7]`, `bytes[8..10]` with `is_ascii_digit`), and `text.get(10..)`. Add a one-line test with a multi-byte tail. A panic on server-supplied text in the UI thread is a real defect.
- src/ui/grid.rs NULL branch (`if !view.formats.null.text().is_empty() { ui.weak(view.formats.null.text()) }`) — calls `text()` twice per NULL cell; hoist once (`let null = view.formats.null.text();`). Hot path, trivial.
- src/model/format.rs `NullDisplay::entry` vs `text` — `"NULL"` / `"∅"` duplicated in two matches; `entry` could be `match self { Empty => "empty", _ => self.text() }`. Taste.
- src/ui/app/view.rs `show_grid_preferences` — three copy-pasted `for … radio_value … clicked → save_preferences; ui.close()` loops. A small generic helper (`fn choices<T: Copy + PartialEq>(ui, value: &mut T, all: &[T], entry: fn(T) -> &'static str) -> bool`) removes ~25 lines. Taste.
- src/ui/grid.rs `column_types` / src/model/export.rs `write_tsv` — `ColumnType::parse` allocates a lowercase `String` per column; `column_types` runs every frame while a non-default format is active. Cheap but avoidable: `eq_ignore_ascii_case` matches or cache the types per result. Not a defect (default path allocation-free, which the card requires); `write_tsv` also parses types for every file export where `formats` is the default — skip when `formats.is_canonical()`.
- src/ui/grid.rs `copy_shortcut` single-cell branch — `unmarked(..)` then `display(..).into_owned()`: allocates twice for a non-canonical format. Minor.

## Verdict

The one `day` slicing issue is a reachable panic; the rest is taste.

VERDICT: rework

KANBAN-DONE Y-30
