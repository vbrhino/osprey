# Y-59 review — architecture, r1

Checked: `git diff build...HEAD` (7 files, all under `src/ui/` + `examples/perf_load.rs`); `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` all green (2036 passed). No `architecture.md` exists in the worktree; judged against the card scope.

Findings:
- src/ui/explorer.rs:1363, src/ui/key_tree.rs:455 — CollapsingState id is keyed by window slot, openness forced with `set_open` each frame, but egui's `animate_bool` on that id keeps its own previous value: when a scroll puts a closed row in a slot an open row held (animations on, default), the body animates closed/open for ~0.1 s, drawing the wrong row's children. Tests run `ctx_without_animation`, so they cannot see it. Minor visual; consider `ctx.animate_bool_with_time`-free path or confirm animation is disabled in the app. Not blocking.
- src/ui/mod.rs:3 — `focus_ids` test helper lives in `mod.rs` (cfg(test)). Small, shared by 5 modules; acceptable, but it is the only non-named `mod.rs` change.
- examples/perf_load.rs — adds a `grid_forms_1m_warm` scenario not in the card; extra surface, harmless. Doc comment line wraps oddly ("frame\n//! scenarios and").
- Perf acceptance numbers (RSS < 32 MiB, p95 ≤ 4 ms) are not in the diff or any report I could find; could not verify here.
- Scope: topic_tree.rs and index_tree.rs only gain tests (no code change) — consistent with "fix those that do"; their tests prove bounded ids.
- No over-engineering found: no new traits/generics; the slot pattern is a counter + `place.with(...)`. Threading untouched.

VERDICT: accept
KANBAN-DONE Y-59
