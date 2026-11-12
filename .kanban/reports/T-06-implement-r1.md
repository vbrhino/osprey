# T-06 implement r1

## Changed
- new `src/engine/event.rs`: `Event`, `Item`, `Refused` (moved verbatim); `pub mod event` in `engine/mod.rs`
- `db/protocol.rs`, `db/catalog.rs`, `sql/readonly.rs`: re-export from the old paths
- `kv/{worker,readonly}.rs`, `es/{worker,readonly}.rs`: import from `crate::engine::event`
- `.kanban/architecture.md` module tree: `engine/event.rs` added
- no file under tests/, examples/, src/ui/app/tests/ changed

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1226 passed).

## Open
- Criterion 1 not met: `grep -rn 'crate::db\|crate::sql' src/kv src/es` still hits
  `src/es/index_query.rs:8: use crate::sql::table_query::{Filter, FilterOp};`.
  Outside the card scope (Event/Item/Refused). `Filter`/`FilterOp` are SQL-bound (`predicate` uses
  `db::catalog::quote_ident`) and imported by tests that may not change, so they need their own card
  (neutral home or a split of the SQL predicate from the filter type).

KANBAN-BLOCKED T-06 — criterion 1 needs Filter/FilterOp moved out of sql::table_query, which the card scope excludes
