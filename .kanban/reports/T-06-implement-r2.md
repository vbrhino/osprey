# T-06 implement r2

## Changed
- merged `build` (conflict in `db/protocol.rs`: Event stays in `engine/event.rs`, gained `ScriptSubject*`/`Schema*` variants from build)
- `Filter`, `FilterOp` (+ `new`, `on_value`) moved to `src/model/filter.rs`; SQL parts (`predicate`, `operator`, `literal`) stay as inherent impls in `sql/table_query.rs`, which re-exports `pub use crate::model::filter::{Filter, FilterOp}`
- `es/index_query.rs` imports from `crate::model::filter`
- `.kanban/architecture.md` module tree: `model/filter.rs`
- no file under tests/, examples/, src/ui/app/tests/ changed

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1294 passed).
`grep -rn 'crate::db\|crate::sql' src/kv src/es`: empty.

## Open
none

KANBAN-DONE T-06
