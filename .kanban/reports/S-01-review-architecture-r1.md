# S-01 review — architecture, round 1

Checked: `git diff build...HEAD` (2 files: `src/es/index_query.rs`, `src/es/mod.rs` +1 line), `.kanban/architecture.md` §Interfaces and the operator table. `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test --lib` (983 passed, 8 new) all clean.

Scope and signatures: only the two named files change. `IndexQuery` fields, `new`, `console`, `cycle_order` and `operators` match the architecture exactly. `Filter` and `FilterOp` are reused from `sql::table_query`. No threading, trait or generic additions. The private `Family` enum is justified (three functions share it).

## Findings

- src/es/index_query.rs:193-199 — `typed` clones the whole `Filter`, forces `kind = Number` and calls `predicate()` only to borrow `is_number` validation, then `serde_json::from_str::<Number>` validates again. Two validators for one check, and the clone is a workaround for the private `Filter::literal`. Not a defect: the `1; x` case is refused with the field named. Simplification: drop the clone and `predicate()` call and rely on `serde_json::from_str::<Number>` alone. This also rejects `+5` and `.5`, which `is_number` may accept and ES would reject as JSON.

No other actionable findings.

VERDICT: accept

KANBAN-DONE S-01
