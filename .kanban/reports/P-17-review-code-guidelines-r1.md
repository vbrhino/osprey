# P-17 review — code-guidelines, r1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]`, no dead code.

Findings (taste-level, non-blocking):
- src/ui/palette.rs:`parts` — builds a `Vec<&str>` per catalog object that reaches the word-start tier, on every frame, then returns `impl Iterator`; a lazy iterator would avoid the allocation on the hot path (catalog of hundreds/thousands, rank runs per frame). Only reached after exact/prefix fail.
- src/ui/palette.rs:`draw` — `rank` re-runs every frame even when the query is unchanged; acceptable at this size, note for large catalogs.

No defects against the card's guidelines.

VERDICT: accept
KANBAN-DONE P-17
