# A-03 implement — round 1

## Changed

- `src/db/worker.rs`
  - `Slot` (`Closed` / `Open(Box<Connection>)` / `Lost { config, context }`) replaces `Option<Connection>`.
  - IO/protocol/TLS loss on a run or `USE`: the failure says `…; the connection was lost, reconnecting on the next run`, the slot becomes `Lost`, no `Disconnected`.
  - Catalog/definition/explorer/health reads fail as text. After such a failure one `SELECT 1` checks whether the connection still answers; a lost answer marks the slot `Lost` the same way.
  - The next command that needs the server (`Execute`, `Explain`, `Explore`, `UseDatabase`, `Definition`, `LoadCatalog`) reopens once with the kept config, `USE`s back into the last database, sends `Connected`, then always `ContextChanged`, then runs.
  - A failed reopen sends the command's own failure event (`reconnecting failed: <reason>`), then `Disconnected`; the slot is closed.
  - `Health` never reopens. On a lost slot it answers `HealthFailed("the connection was lost")`.
  - The query that hit the loss is never replayed.
  - Cancel reconnect reuses the new `reopen` helper; behaviour unchanged.
- `src/kv/worker.rs`: the same slot model.
  - Loss = `!con.is_open() || is_unrecoverable_error() || is_timeout()`, checked on execute, scan and health.
  - Reopen restores `SELECT <n>` from the session's db, not the profile's.
  - `Execute`/`Scan` reopen; `Health` does not.
- `tests/live.rs`
  - `KillableProxy` (fixed port, kill = shut down every carried socket and stop listening, revive = rebind the same port).
  - New tests:
    - `a_dropped_connection_reopens_on_the_next_run_in_the_database_it_was_in` (AC1, plus restores `USE tempdb`)
    - `a_dropped_connection_found_by_the_explorer_reopens_on_the_next_command`
  - `break_and_expect_lost` now checks: lost failure, silence, next run `reconnecting failed: …`, `Disconnected`, then `not connected` (AC3). The two tests using it are renamed `…_a_failed_reopen_disconnects`.
  - `breaking_proxy` drops its listener after the first accept.
- `tests/live_redis.rs`: the same `KillableProxy` and two tests:
  - `a_dropped_connection_reopens_on_the_next_run_in_the_database_it_was_in` (AC2, restores `SELECT 3`)
  - `a_reopen_that_fails_says_why_and_disconnects` (AC3)
- `src/ui/app/tests/tree.rs`: `a_connection_reopened_inside_a_run_reloads_the_tree_and_keeps_the_run`. A `Connected` before a run's rows makes the tree ask for its databases again, and the run still ends `Done` (AC3 tree reload). No UI code change was needed: `Connected` already resets the explorer, key tree and index tree and re-requests databases.

## Verification

- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: exit 0. Lib: 1048 passed, 5 ignored; every other suite green.
- Live, with the env prefix from the brief, `--ignored --test-threads=1`:
  - `--test live`: 53 passed
  - `--test live_redis`: 19 passed

## Interpretation and open points

- **No new `Event` variant.** `src/db/protocol.rs` and `src/ui/session.rs` are outside the boundaries, and architecture.md fixes no A-03 interface. So:
  - "status said `reconnecting`" is the failure message of the run that found the loss.
  - "`Disconnected` with the reason" means the command's own failure event carries `reconnecting failed: <reason>`, followed by `Disconnected`.
- **AC1/AC2 read as:** proxy dies → the run fails with "…reconnecting on the next run" → proxy comes back → the next run reconnects and succeeds. A run that hits the loss is never retried automatically, since it may already have written.
- **A reopen triggered by the explorer or a key scan that fails:** the reason lands in `ExploreFailed`/`ScanFailed`, then `Disconnected` closes the link. Today the UI shows that reason nowhere. Showing it needs `src/ui/app.rs` (the `Disconnected` arm), which is outside the boundaries.
- **Health polls do not reopen,** by design. A dead idle socket is found by the health poll (SQL: via the `SELECT 1` check) or by the next user command.

KANBAN-DONE A-03
