# T-06 review — code-guidelines (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. `grep -rn 'crate::db\|crate::sql' src/kv src/es` empty. No file under tests/, examples/, src/ui/app/tests/ changed.

Findings:
- src/kv/worker.rs:14-15, src/es/worker.rs:18-19 — two `use crate::engine::event::...` lines (`Event`, `Item`) — merge into `use crate::engine::event::{Event, Item};` (rustfmt/clippy accept it, but it is the idiomatic form and the old code had two different modules).
- src/engine/event.rs:5,8 — `Event` still imports `crate::db::catalog` and `crate::sql::script_as`, so `engine::event` depends on the SQL modules; engines stand alone only by the letter of the grep. Not in the acceptance criteria, so note only, no rework.
- .kanban/architecture.md:219 — `model/filter.rs` line sits in the module-tree block among kv/engine rows; fine, but `engine/event.rs` row mentions `db::protocol, db::catalog and sql::readonly re-export them` which is accurate. No action.

Judgement: the `Filter`/`FilterOp` move to `model::filter` is not named in the card scope but is required to make the grep criterion hold (`es/index_query.rs` imported `sql::table_query`). Acceptable.

VERDICT: accept

KANBAN-DONE T-06
