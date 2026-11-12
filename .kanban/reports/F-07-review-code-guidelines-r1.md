# F-07 review: code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean.

- src/ui/plan_view.rs:44 — `hint.ddl()` builds the DDL (Vec, format!, name scan) for every hint on every egui frame, and `ddl.clone()` is a second copy. Hot path allocation; cache the DDL (e.g. a field on `MissingIndex` filled at parse time) or at least build it lazily. Minor.
- src/model/plan.rs:56 — `push_str(&format!(..))` allocates a temporary; use `write!` or a single `format!` with a conditional include. Taste.
- src/model/plan.rs:137-141 — closure parameter `group` shadows the outer `group` twice; rename (`column_group`) for readability. Taste.
- src/model/plan.rs:70 — `once("IX").chain(once(table))` is clumsier than `["IX", table].into_iter().chain(keys.iter().copied())`. Taste.

No `#[allow]`, no dead code, no needless clone elsewhere; borrows used well.

VERDICT: accept

KANBAN-DONE F-07
