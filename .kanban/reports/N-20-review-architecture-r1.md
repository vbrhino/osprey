# N-20 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/app.rs` (no `Cargo.toml`, `lib.rs`, `mod.rs`, other modules). Public surface unchanged (`App::new`, `eframe::App`); only the signatures `architecture.md` lists for `Explorer`, `HistoryPanel`, `Store::{history, set_history_favorite, delete_history, favorite_tables, set_favorite_table}` are used. No new traits/generics. Threading holds: worker reached via `self.send` (mpsc), events drained with `try_recv`, store calls only on discrete events/actions (ContextChanged, star, delete, filter change), never per frame. `cargo fmt --check`, `clippy -D warnings`, `cargo test` (238 passed) green.

Findings:

- `src/ui/app.rs:226` (`run`) — after `record` the history panel is not reloaded; the worker emits `ContextChanged` only when the database moves (`src/db/worker.rs:259`), so a query just run (or a history `Run`, whose `run_count`/`last_run` change) does not appear in the log until the user switches database or edits the filter. Matters for the story ("load and re-run without typing"); `architecture.md` lists *run* among the discrete actions that may touch the store, so `reload_history_of_context()` after a successful `record` stays within the rules. Not in the card's ACs — follow-up, not rework.
- `src/ui/app.rs:183` (`reload_history`) — success never clears `history_error`, while `reload_favorites` clears `favorites_error`. The card widened `history_error` to "or the list not read"; one transient read failure stays red in the status line for the rest of the session. Clear it on `Some(Ok(_))`.

VERDICT: accept
KANBAN-DONE N-20
