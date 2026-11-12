# F-24 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

- src/ui/app/follow.rs:91-97 — `follow_link` destructures `tab.table()` in its first `let ... else`; an Activity result sits in a `TabSource::Free` tab, so `table` is None and the fn returns before the new `link == targets.len()` branch. `follows_of` also returns early for non-table tabs (empty `targets`). The Kill entry is drawn (view.rs `kill_link`) but clicking it does nothing; tests call `kill_session` directly and never go through `follow_link`. Feature unreachable in the app.
- src/ui/app/follow.rs:98-102 — kill dispatch smuggled into the foreign-key follow path via index arithmetic (`link == targets.len()`), coupled to the order `kill_link` is appended in view.rs. Fragile; better a distinct `GridAction`/dispatch before the table lookup (fixes the point above too).
- src/ui/app/kill.rs:48-62 — `cell` closure allocates a `String` per column (`str::to_owned`) and `shown` allocates again, then statement is collected into another `String`. Borrow `&str` from `set` instead; only the final `format!` needs to allocate. Not hot, minor.
- src/ui/app/kill.rs:117-118 — `kill.clone()` twice in `send_kill`; `title`/`set_text` could take one clone and move `kill` into `send_run` after (already moves last, so only one clone is needed: `tab.title = kill.clone(); tab.editor.set_text(kill.clone())` → second can borrow if the API allows).

VERDICT: rework
KANBAN-DONE F-24
