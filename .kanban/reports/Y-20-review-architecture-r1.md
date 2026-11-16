# Y-20 review — architecture, round 1

- src/ui/explorer.rs:857-873 — `pub const MARKS` + `pub fn name_of` are public API in production code, only used by tests and `perf_frames`; `MARKS` repeats the six glyphs already named in `mark()` and the database/schema calls, so a new glyph needs two edits — consider `#[cfg(test)]`/test-support module (taste; `examples/perf_frames.rs` needs the pub path) — not a defect.
- src/ui/explorer.rs:~759 — `labelled(..., starred: bool, strong: bool)` has two adjacent bool flags, mostly `false, false` at call sites; readable-at-call-site / swap risk — cosmetic.
- tests/example edits outside explorer.rs/icons.rs (app/tests/mod.rs, catalog.rs, conn_tree.rs, examples/perf_frames.rs) — forced by the glyph prefix (name matching) and `theme::install` for `tone_color`; justified.

Checked: glyph + tone per node match architecture.md map (lines 1318-1327); single LayoutJob/body font (row heights unchanged); star → glyph → name order; name in text colour, current db strong; icons::ALL = 43; no public signature, Cargo.toml or lib/mod changes. fmt, clippy -D warnings and cargo test all pass.

VERDICT: accept

KANBAN-DONE Y-20
