# U-02 review — code-guidelines (r1)

fmt, clippy -D warnings, tests: all pass. No `#[allow]`, no dead code.

Findings (minor, taste-level):
- src/ui/grid.rs:~240 — `fit.given.clone()` when `fit.dragged`, plus `stretched()` and `laid_out` allocate a Vec per frame on the grid hot path. Could borrow (`Cow`/slice) when dragged; small vecs, negligible cost.
- src/ui/grid.rs:~232 — `fit.base != widths` + `widths.to_vec()` only on change; fine.

No real defects in this facet.

VERDICT: accept
KANBAN-DONE U-02
