# P-18 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean. No `#[allow]`, no dead code found.

Findings (all minor, none block):

- src/ui/app.rs (`Event::Catalog` arm) — `objects.clone()` copies the full object list; `event` is only borrowed in the match, then moved into `session.apply`. Handle the event by value before `session.apply` (or take the list out) to avoid the copy. Same for `text.clone()` in the `Definition` arm.
- src/ui/app.rs (`Event::Catalog` arm) — `context.server_name.clone()` taken via `.map(..)` before building the key; `DbKey` could be built in one `if let Some(context)` without the intermediate clone-then-move.
- src/ui/app.rs (`show_confirm_writes_of`) — `self.session.context.clone()` clones the whole key only to read `server_name`/`database`; borrow and collect `read` first, then write.
- src/ui/app.rs (update fn match) — `Some(EditorAction::Explain { .. }) => {}` and `None => {}` are identical arms; one `_ => {}` says it.
- src/ui/app.rs (`set_confirm_writes`) and src/ui/app/run.rs (`toggle_confirm_writes`) — both build a `DbKey`, call `store.set_confirm_writes` and map the error to a message; the duplicated body will drift. Have the toggle call `set_confirm_writes(current_db, !on)`.
- src/ui/app.rs (`request_catalog`) — no in-flight marker; two `ContextChanged` for one database before the answer send two `LoadCatalog`. Harmless, but cheap to avoid.

VERDICT: accept
KANBAN-DONE P-18
