# M-09 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/ui/grid.rs`, +160).
Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green (20 passed, 1 ignored).
Signatures match `.kanban/architecture.md:139-140`; no extra public items; no `#[allow]`; no `unwrap`/`expect` outside tests; every pub item has a one-line `///`; each test names its bug.

## Findings (nits, non-blocking)

- `src/ui/grid.rs:30` — `NULL_TEXT.chars().count()` evaluated per sampled cell inside the loop — hoist to one `let null_chars = NULL_TEXT.chars().count();` before the `map` (or `match` on `cell`) so the hot sampling loop reads plainly; behaviour unchanged.
- `src/ui/grid.rs:75` — `format!("{}", row_index + 1)` — `(row_index + 1).to_string()` says the same without a format string; brief allows the allocation, so style only.

No real defects in this facet.

VERDICT: accept
KANBAN-DONE M-09
