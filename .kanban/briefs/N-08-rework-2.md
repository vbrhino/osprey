# N-08 — Worker: enforce read-only, report context, USE

You implement card N-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
In `src/db/worker.rs`: the read-only gate and backstop, the context reporting, and `UseDatabase`, as in
`.kanban/architecture.md` (sections **Read-only connections** and **Identity of a database**).

## Constraints
- Keep the connection state together: replace the bare `Option<Client>` with a small private struct
  (`client`, `read_only`, `context: Option<DbKey>`), or add the two fields next to it — whichever keeps
  `handle` smallest. No new public items.
- Gate first, in `Execute`, before `split_batches` runs anything: `crate::sql::readonly::check_read_only`.
- Backstop: `client.simple_query("BEGIN TRANSACTION")` (drain the stream), run the batches as now, then
  always `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION`. Send `QueryDone`/`QueryFailed` after the rollback.
- Context query in one private `async fn context(client) -> Result<DbKey, String>`; a failing context query
  sends nothing (the old context stays).
- `quote_ident` from `crate::db::catalog`.
- Order in `Execute`: not connected → `QueryFailed("not connected")` (as now); connected → gate → backstop.
- Everything that needs a server is a `#[ignore]` test in `tests/live.rs`; keep unit tests to what runs
  without one (a `UseDatabase` while not connected).
Live tests (`tests/live.rs`, `#[ignore]`) read `MSSQL_TEST_HOST`, `MSSQL_TEST_PORT`, `MSSQL_TEST_PASSWORD`
(user `sa`), like the existing ones. You may not run them; the overseer does.

## Pointers
- `src/db/worker.rs` (current `handle`, `execute`), `tests/live.rs` (existing live tests and helpers).

## Boundaries
`src/db/worker.rs`, `tests/live.rs`.

## Acceptance criteria
- [ ] the worker keeps `cfg.read_only` of the open connection; it is cleared on `Disconnect` and on a failed connect
- [ ] read-only + refused script: `QueryFailed` with the `Refused` text, and nothing is sent to the server (no batch runs)
- [ ] read-only + allowed script: `BEGIN TRANSACTION` before the batches and `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION` after them, also after a failed batch; a failing rollback is reported as `QueryFailed` (live: a read-only `SELECT` returns its rows)
- [ ] not read-only: no gate, no transaction (existing behaviour)
- [ ] after a successful connect: `ContextChanged(DbKey)` from `SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()`, sent after `Connected` (live: database is `master` without a database in the config)
- [ ] after every `Execute` and `UseDatabase`: the context query again, `ContextChanged` only when the key changed (live: `USE tempdb` in a script yields `ContextChanged` with `tempdb`)
- [ ] `UseDatabase(db)`: runs `USE <quote_ident(db)>`; failure → `UseFailed { database, message }`; not connected → `UseFailed` with `not connected` (live)
- [ ] read-only blocks a write (live: `SELECT 1 AS x INTO #t` on a read-only connection fails with the gate's message)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# N-08 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). None of the 10 new live tests has run: no server was available to the implementer or here (`N-08-implement-r1.md`).

## Findings

1. `tests/live.rs:355-361` — **the test is wrong and will fail live.** Every `Execute` on a read-only connection opens `BEGIN TRANSACTION` first (`src/db/worker.rs:331`). The third query, `SELECT @@TRANCOUNT`, therefore returns `1`, not `0`, even when the rollback is correct.
   - Why it matters: once a server runs the test, it fails against correct code. As written, it cannot show whether the rollback ran.
   - Fix: assert `1` on both `@@TRANCOUNT` queries. If the previous rollback is missing, the second one returns `2`, so the test catches a missing rollback.

2. `tests/live.rs` (missing test) — **no test covers the rollback after a failed batch.** The criterion says the rollback also runs "after a failed batch" (`worker.rs:356-363`, after the `break`). If a refactor puts back the early `return QueryFailed` from the old loop, the transaction stays open and nothing catches it.
   - Why it matters: an open transaction holds locks, and every later read-only query nests one level deeper inside it.
   - Fix (live): on a read-only worker, run a script the gate allows that fails, e.g. `SELECT CAST('x' AS int)` or the `RAISERROR` the existing live test uses. Assert `QueryFailed`. Then assert `SELECT @@TRANCOUNT` returns `1`, not `2`.

3. `tests/live.rs:384-388` — **the second half of `a_read_only_connection_refuses_a_write_before_sending_it` catches no bug.** If the gate let `SELECT … INTO #written` through, the backstop rollback would drop `#written` anyway, so `Invalid object name` shows up either way.
   - Why it matters: this assertion claims to prove "nothing was sent". Only the first two assertions catch a broken gate (sequence `["failed"]` and the `read-only connection:` text).
   - Fix: drop the second half, or give it a witness the rollback cannot undo. An identity value consumed or a sequence value used would still change after a rollback.

4. `src/db/worker.rs:224` (missing test) — **no worker-level test checks that `UseDatabase` quotes the name.** `quote_ident` has its own test in `catalog.rs:223`, but a regression to `format!("USE {database}")` passes every test here: `tempdb` and `NoSuchDatabaseHere` need no quoting.
   - Why it matters: `UseDatabase` puts a name the UI supplies straight into SQL.
   - Fix (live): send `UseDatabase("tempdb]; SELECT 1 --")`. Assert `UseFailed` with that exact name, and that `DB_NAME()` is unchanged afterwards.

5. `tests/live.rs:479` — **`use_database_reports_a_database_it_cannot_open` hard-codes `master`.** That value comes from `live_server()` setting no database (`..ConnConfig::default()`), which the test does not state.
   - Why it matters: the test is weak rather than wrong. If `USE` partly succeeded and left the connection in `master`, the test would pass anyway.
   - Fix: read `DB_NAME()` before the failed `USE` and assert it is the same afterwards.

Not a finding: a failing `ROLLBACK` and a failing `BEGIN` → `QueryFailed` have no test. No script the gate allows can force either to fail live, and the worker has no seam for faking the client. The implementer recorded this gap.




