# Y-06 review — architecture, round 1

Scope: `git diff build...HEAD` touches only `src/ui/grid.rs` (the file architecture.md assigns, P-12 selection/copy). No Cargo.toml, lib.rs or mod.rs change. `row_tsv` signature kept. No threads/channels touched. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.

Findings:
- src/ui/grid.rs:605 — `row_tsv` is now used only by tests; production copy goes through `picked_tsv`. Kept because architecture.md lists it as a public signature — not a defect, but a candidate to retire when the architecture entry is next edited.
- src/ui/grid.rs:~253 — `RowPick.shape` (rows, cols, sort) is the only staleness key: a re-run returning a result of identical shape keeps the old pick. Minor; acceptable.
- src/ui/grid.rs:~755 — Ctrl+Shift+C still copies only the selected cell's row and ignores picked rows. Out of card scope; no action.

No architecture defects: no extra abstractions beyond a private `RowPick` and TSV helpers that reuse `export` (single TSV builder); copy follows display order via `order`.

VERDICT: accept
KANBAN-DONE Y-06
