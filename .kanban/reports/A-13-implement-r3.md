# A-13 implement r3

## Changed
- `src/engine/event.rs`: `Event::Info`, `Event::StatementDone` (per architecture) and `Event::BatchError { query_id, message }` (not in architecture: needed so every error, not only the failing first one, reaches the tab).
- `src/db/worker.rs`: `run_batch` forwards `QueryItem::Info/RowCount/Error` as those events (error text = `Error::Server(..).to_string()`, identical to the failing first error's `QueryFailed` text).
- `src/ui/tabs.rs`: `TabMessage`, `Tab.messages`, cleared in `Tabs::start`.
- `src/ui/app/events.rs`: routes the three events to the running tab; `QueryFailed` adds its message to Messages unless already listed (driver errors without a batch error).
- `src/ui/app.rs`, `src/ui/app/view.rs`: `ResultsTab::Messages`, "Messages" slot (shown when non-empty), `n rows affected` / PRINT / red error lines.
- `src/ui/session.rs`: ignores the new events.
- Tests: UI routing test in `src/ui/app/tests/tabs.rs`; three live tests in `tests/live.rs` (PRINT, UPDATE under override, two errors).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1357 lib tests). Live (127.0.0.1:14330): 3 new tests pass.

## Open
- `Event::BatchError` and `src/engine/event.rs` are beyond the brief's boundaries/signatures; overseer to confirm and add to `architecture.md`.

KANBAN-DONE A-13
