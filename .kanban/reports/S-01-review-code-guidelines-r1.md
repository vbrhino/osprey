# S-01 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q` all clean (983 passed). No `#[allow]`, no dead code.

Findings:
- src/es/index_query.rs:~207 (`typed`, Number arm) — clones the whole `Filter`, flips `kind`, and calls the SQL `predicate()` only to validate; the result is discarded and `serde_json::from_str::<Number>` right below already rejects `1; x`. Extra allocation, and couples the ES path to T-SQL number rules (`is_number` may accept values serde refuses, so the error text depends on which check fires). Drop the clone + `predicate()`; keep the serde parse.
- src/es/index_query.rs:~154 (`clause`) — `match` with an early `return` in one arm and `_ => {}` in another to handle IsNull/IsNotNull and empty value; clearer as `if matches!(chip.op, IsNull | IsNotNull) { return ... } if chip.value.is_empty() { return Ok(None) }`. Taste only.
- src/es/index_query.rs:`escape_wildcard`/`format!("*{}*")` — two allocations per Like chip; negligible, not hot. No action.

VERDICT: accept
KANBAN-DONE S-01
