# Y-31 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (clean), `cargo test -q` (1718 passed, 0 failed). No `#[allow]` added.

## Findings (minor, none blocking)

- src/ui/editor.rs:609 — `fn tab` returns `Option<usize>` but every path is now `Some`; callers at ~519 (`caret.and_then(|caret| self.tab(caret))`) could take `usize` and `.map`. Needless Option after the indent fallback was added.
- src/ui/editor.rs:613-616 — `stops.first().copied()` then `remove(0)` is two steps for one; `if !self.stops.is_empty() { return Some(self.stops.remove(0)); }` (or `VecDeque::pop_front`) reads simpler.
- src/ui/editor.rs:617 — `" ".repeat(n)` allocates a `String` per Tab press; not hot, fine. Could be a `const` slice (`&"        "[..n]`) if wanted. Taste.
- src/ui/editor.rs `paint_line_numbers` — `font.clone()` and `line.to_string()` per visible line per frame; bounded by visible rows (clip check), acceptable.
- src/ui/editor.rs `Editor::show` — `self.text.split('\n').count()` runs every frame to size the gutter; O(buffer) per frame. Acceptable at editor sizes; a cached line count would avoid it. Taste.
- src/store/settings.rs `TabWidth::entry` duplicates `label` — matches the sibling enums' pattern, so consistent; no action.

## Checked, no issue
- No dead code left from the `snippet`→`tab` rename; `expansion` still used.
- `match` used for enum mappings; no `if let` chains needing conversion.
- Settings load falls back to default on unknown values (tested).

VERDICT: accept

KANBAN-DONE Y-31
