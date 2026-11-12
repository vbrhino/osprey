# A-16 implement r2

## Changed
- `src/es/console.rs`: tests for the AC-shaped `"""multi\nline"""`, triple-quote edge cases (two literals on a line, `"`/`\` inside, escaped quotes in plain strings), unterminated `"""`, indented comment. Literal escaping via `serde_json::Value::from(..).to_string()` (no swallowed error).
- `src/es/worker.rs`: `remove` instead of `get().cloned()`; `write!` instead of per-byte `format!` in `encode_non_ascii`. New mock-server tests: UTF-8 path encoding with `/a%20b?x=1` untouched; count request body has `"size":2` and `_index`; empty cluster sends no count request.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1064 passed). live_es `--ignored`: 8 passed.

## Open
- Per-request timeout setting and socket-aborting cancel (card scope, no acceptance criterion): not done.

KANBAN-DONE A-16
