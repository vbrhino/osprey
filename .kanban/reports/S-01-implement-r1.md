# S-01 implement r1

## Changed
- `src/es/index_query.rs` (new): `IndexQuery` (`new`, `console`, `cycle_order`), `operators(es_type)`, 8 table-driven/behaviour tests.
- `src/es/mod.rs`: `pub mod index_query;`

## Notes
- Number check reuses `Filter::predicate()` (kind forced to Number), so the message is the SQL one naming the field.
- Boolean accepts true/false/1/0. Keyword `Like` escapes `* ? \`. An operator not offered for a type (e.g. Like on a number) returns Err.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (983 passed).

## Open
Nothing.

KANBAN-DONE S-01
