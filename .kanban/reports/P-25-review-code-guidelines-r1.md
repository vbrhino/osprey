# P-25 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean. No `#[allow]`, no dead code.

Findings (minor, taste-level):
- src/ai/context.rs `result_mark` — `cell.as_deref().map(mark).unwrap_or_else(|| "NULL".to_owned())` — `map_or_else` states it directly; per-cell `format!` + `join` allocate a String per cell and per row, `write!` into `out` would avoid it (not a hot path, 50 rows max).
- src/ai/context.rs `close_chain` — clones every `Name` (`pair[0].clone()`, `pair[1].clone()`) — `Reference` could borrow from the token stream, or drain the chain; harmless at SQL sizes.
- src/ai/context.rs `result_mark` separator — `"|---".repeat(n).trim_start_matches('|')` re-wrapped in `|` is indirect; a plain `vec!["---"; n].join("|")` reads clearer.

No real defects in this facet.

VERDICT: accept

KANBAN-DONE P-25
