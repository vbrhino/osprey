# T-06 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings, tests all pass. `grep -rn 'crate::db\|crate::sql' src/kv src/es` empty. No file under tests/, examples/, src/ui/app/tests changed. architecture.md updated.

Findings:
- src/engine/event.rs:5-9 — the new "neutral" home still imports `crate::db::catalog` (Node, CatalogObject, SchemaObject, SearchHit, TableDetails), `crate::sql::script_as` (ScriptSubject) and re-export direction is db -> engine -> db. kv/es are decoupled by the grep, but engine::event itself depends on the SQL modules (cyclic module deps). Within the card's AC; note for a follow-up card, not a defect.
- src/model/filter.rs:108-180, src/sql/table_query.rs — `Filter`/`FilterOp` moved though the card scope names only Event/Item/Refused. Necessary: `es/index_query.rs` imported `crate::sql::table_query`, which the AC grep forbids; re-export keeps old paths. Minimal and recorded in architecture.md. Acceptable.
- src/kv/worker.rs:14-15, src/es/worker.rs:18-19 — two consecutive `use crate::engine::event::...` lines; could be one `{Event, Item}`. Taste only.

VERDICT: accept

KANBAN-DONE T-06
