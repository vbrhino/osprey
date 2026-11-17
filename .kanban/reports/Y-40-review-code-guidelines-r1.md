# Y-40 review — code-guidelines r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow]` added.

## Findings

- src/ui/grid.rs:~495 (show_grid cell arm) — the `is_canonical()` fast path is removed; every visible cell now runs `shown_text` → `compact_json` and `moment_text` each frame, and a multi-line JSON cell is fully `serde_json`-parsed and re-serialised every frame per visible cell. Card says formatting runs once per selected cell, never per frame; this is the hot path. Cache by cell id (as `value_view::cached`) or keep the canonical shortcut.
- src/ui/grid.rs:~636 `draw_cell_text` — `shown.to_owned()` / `format!` for `on_hover_text` is built eagerly for every cell every frame (old code borrowed `shown`). Use `on_hover_text` with a borrowed `&str` when no moment, or `on_hover_ui` so the allocation happens only on hover.
- src/ui/grid.rs:~497 — comment "no cell is rebuilt and no `Cow` stands between the arena and the label" is now false (`shown_text` returns `Cow`, may build a `String`). Rewrite to current truth.
- src/ui/value_view.rs:`Entry::holds` — memcmp of up to 1 MiB source against kept bytes on every frame, plus `cut` recomputed; cheap but is per-frame work on the 1 MiB case the perf criterion targets. Compare only on `source.len()` plus a cheap hash/ptr, or drop the byte compare.
- src/ui/value_view.rs:`show_json`/`line` — per frame per visible node: `key.clone()`/`format!` path, `number.to_string()`, `moment_text` (chrono Local format) for every number leaf. Only objects' children are uncapped (arrays capped at MAX_ARRAY_ITEMS); a 1 MiB object with 50k fields lays out 50k lines when open. Cap object fields too, or draw rows lazily.
- src/ui/value_view.rs:`Value::of` — `let mut json/moment = None` assigned from an `if let … else if let` chain; a `match` returning `(kind, json, moment)` removes the mutables (brief: match over if-let chains).

VERDICT: rework
KANBAN-DONE Y-40
