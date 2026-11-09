# M-08 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (79 passed, 6 ignored). No `#[allow]`, no `unwrap`/`expect` outside tests, no new dependency, no new public items.

Findings (none blocking):

- `src/db/worker.rs:213,262,283` — the same `send(events, notify, Event::Rows { query_id, set_index, rows: chunk })` plus abandon check appears three times (four with the `ResultStarted` send). A small `send_rows(..) -> Result<(), QueryError>` helper would make each site one line and remove the `if let … && !send(..)` chains. Readability only.
- `src/db/worker.rs:277-279` — `if let Some(set) = batcher.as_mut()` puts the hot row loop one level deeper and drops a row silently if there is no set. `let Some(set) = batcher.as_mut() else { continue };` reads flatter and says the same thing. Taste.
- `src/db/worker.rs:175-176` — `QueryError::Abandoned`'s `#[error("the UI stopped listening")]` text is never shown, because `execute` matches `Abandoned` before it calls `to_string()`. Harmless, but the message is effectively dead.
- `tests/live.rs:69` — `Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break` is `Err(_) => break`. Taste.
- `tests/live.rs:17` — `CHUNK_ROWS` repeats the private worker constant by hand; if the worker's value changes, the test's `<= CHUNK_ROWS` assertion goes stale without failing. Acceptable for an ignored live test because the doc comment names the source.

Checked and fine: the `columns.clone()` per set is needed, because both `ResultStarted` and `Batcher` take ownership, and it is not on the row path. Cells are borrowed (`row.cells()` → `write_cell(data, ..)`), with no per-cell `String`. `match` on `QueryItem` and on `outcome`. The `thiserror` derive is already a dependency.

VERDICT: accept
KANBAN-DONE M-08
