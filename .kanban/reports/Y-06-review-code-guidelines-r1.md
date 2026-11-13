# Y-06 review — code-guidelines, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.
Diff: `src/ui/grid.rs` only; no `#[allow]`.

Findings (minor, none blocking):

- src/ui/grid.rs:605 — `row_tsv` is `pub` but no longer called from production code (only its own tests at :857-:1099); `copy_shortcut` now uses `picked_tsv` — dead outside tests; remove it and point the tests at `picked_tsv`/`tsv_lines`, or keep it deliberately.
- src/ui/grid.rs:629-640 — `picked_tsv` splits every line on `\t` and re-joins to drop columns (allocates a `Vec` per line) — only when a block is partial; fine for now, but a column-limited export would avoid the round trip.
- src/ui/grid.rs:760-768 — `if let … else if let` chain in `copy_shortcut`; a `match` on `picked_text(..)` reads flatter. Taste.
- src/ui/grid.rs:149 — inline `std::collections::BTreeSet` path; a `use` is the file's usual style.
- src/ui/grid.rs:~672 — doc of `picked_text` says `None` when "neither is more than one cell", but a one-cell block (extent == selection) returns `Some`; the caller's cell fallback only runs without an extent. Doc is off.

VERDICT: accept

KANBAN-DONE Y-06
