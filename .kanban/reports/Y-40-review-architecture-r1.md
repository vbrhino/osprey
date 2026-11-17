# Y-40 review — architecture (r1)

fmt, clippy, tests: clean.

- src/ui/grid.rs:162-170, 497-510 — `shown_text` runs `compact_json` and `moment_text` on every visible cell every frame. A multi-line JSON cell is fully parsed and re-serialised per frame (cell text can be up to 1 MiB); every in-range numeric cell parses an i64 and allocates a formatted date per frame. The old `is_canonical` fast path (no Cow, no work) is gone, so all cells pay now. Breaks the card ("formatting runs once ... never per frame") and the architecture Performance rules ("UI never formats a cell", "no per-cell heap allocation on the hot path"). Fix: classify in the DB-thread/arena step, or cache per (result set, row, col) / per column once per result set; restore the canonical fast path for plain cells.
- src/ui/value_view.rs:131-139 — `cached` stores every ever-selected cell's `Value` (a copy of up to 1 MiB plus the parsed tree) in egui temp data under a per-cell id; nothing evicts. Browsing cells grows memory without bound. Fix: keep only the last-shown entry (single slot per pane, keyed by cell id), which also matches the "once per selected cell" intent.
- src/ui/value_view.rs:236-251 — `show_json` caps arrays at `MAX_ARRAY_ITEMS` but not objects; an object with 100k keys under 1 MiB lays out all of them each frame with a `format!` per key. Same cap (or row virtualisation) needed.
- src/ui/value_view.rs:73-92 — `Kind::Hex` is unreachable from the only caller: grid cells are `&str`, so `from_utf8` never fails there. Public hex path is exercised only by tests until Y-45/Y-35; acceptable, but the pane never shows binary for Redis as the story says.

VERDICT: rework
KANBAN-DONE Y-40
