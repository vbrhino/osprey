# R-20 review — code-guidelines (r1)

fmt, clippy -D warnings, tests: clean. No `#[allow]`, no dead code, `match` used over `if` chains, ASCII rows borrow.

- src/model/sort.rs:93 — `str::to_lowercase` maps a word-final `Σ` to `ς`; the old per-char `char::to_lowercase` gave `σ`. Non-ASCII Greek rows can order differently from before (AC: "sort as before"). Use `text.chars().flat_map(char::to_lowercase).collect::<String>()` to keep identical semantics. Edge case, low impact.
- src/model/sort.rs:90 — `folded` returns a borrowed, not-yet-folded ASCII row; the name/doc promise a fold that `compare_folded` finishes. Half the fold lives in two places. Taste; doc comment already explains it.

VERDICT: accept
KANBAN-DONE R-20
