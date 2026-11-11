# R-21 review — architecture, round 1

Checked: `git diff build...HEAD` (only `src/ui/key_tree.rs`), `.kanban/architecture.md` (key_tree signatures), `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` — all clean.

Scope/signatures: public API unchanged (`children`, `KeyTree::{new,reset,request,apply,show}`, `KeyTreeAction`, `KeyNode`). No other file touched. No threading change (UI-only, no channel/DB use).

Findings:

- src/ui/key_tree.rs:241-243 — `apply` clears the whole `listed` cache on any awaited answer, not only the answered prefix — coarse, but correct (a covering scan can change any descendant's source) and cheap to refill; acceptable, no action.
- src/ui/key_tree.rs:305-352 — hand-rolled windowing instead of `ScrollArea::show_rows` — card allows "an equivalent"; justified because rows are heterogeneous (folders/keys, open folders of unknown height). Extra state (`open`, `row`, `header` in `Frame`) is the price; no simpler form works with `CollapsingHeader`. No action.
- src/ui/key_tree.rs:386-392 — keys now `.truncate()` (no wrapping) — behaviour change outside the card text, but required for the uniform-height invariant and noted in the implement report. No action.
- Perf evidence: `key_tree_10k` p95 0.08–0.15 ms vs 19.6 ms baseline (implement-r1.md); ≤ 4 ms met.

No actionable defects in this facet.

VERDICT: accept

KANBAN-DONE R-21
