# N-18 — review code-guidelines, round 2

Scope: `git diff 3bd2620..HEAD` (fix commit 901bf4e, `src/ui/history.rs` only). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (198 passed) pass.

## Round-1 findings

- `history.rs` hover text — fixed: `.on_hover_ui(|ui| { ui.set_max_width(HOVER_WIDTH); ui.label(&row.entry.sql); })` builds the SQL label only while hovered; no per-frame copy.
- Time-constant doc comment — fixed: plain `//` group comment.
- `new()` + manual `Default` — fixed: `#[derive(Default)]`, `new` → `Self::default()`.
- `preview` allocations — addressed: the `Vec` is gone and words are pushed into one `String`. The `chars().take()` copy remains, which is fine because this code does not run every frame and the round-1 finding was optional.

## New defects

None. The `STAR`/`UNSTAR` → `STARRED`/`UNSTARRED` rename and the new `relative_time(0, i64::MIN)` test (`saturating_sub` → date branch → `"long ago"`) are correct and clean.

VERDICT: accept
KANBAN-DONE N-18
