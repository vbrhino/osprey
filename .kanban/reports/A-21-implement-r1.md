# A-21 implement r1

## Changed
- `src/db/worker.rs`
  - `drain` takes the cancel flag and waits through `wait_for`; used by BEGIN/ROLLBACK, plan on/off, `USE`, alive check. A cancel there ends the query as `Ended::Cancelled`.
  - New `cancellable` (flag polled every `CANCEL_POLL`) and `read`, which runs every tree/catalog/health read (reader connect, `USE`, read) under it; a cancel yields `"cancelled"` (events `ExploreFailed`, `DefinitionFailed`, … ) and the reader is dropped.
  - `checked` skips a cancelled read and waits cancellably (cancel → connection lost).
  - `context` waits cancellably; `reopen` takes the flag.
  - `reconnect_after_cancel` reports `QueryFailed("cancelled")` before reopening, so a half-open path no longer holds the cancel back.
  - `handle` clears a stale flag per command.
  - `loses_connection` takes `QueryError`; unit tests adapted; new unit test for `cancellable`.
- `tests/live.rs`: `half_open_proxy` helper; 3 live tests (cancel on half-open <1 s, cancel at backstop BEGIN, cancel of a tree request).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.
Live (`--test live -- --ignored`): 80 pass, 12 fail. The 3 new pass. The 12 fail on an unexpected `StatementDone` event in the `sequence()` helper (pre-existing, unrelated to cancel; not touched).

## Open
- Reopen after a cancel is still bounded only by the 10 s connect timeout, and the UI Cancel button acts only while a query runs (no UI hook for a pending tree request).
- 12 live tests fail on `StatementDone` in `sequence()`.

KANBAN-DONE A-21
