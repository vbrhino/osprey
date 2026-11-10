# Review brief N-08 — facet: test-coverage

You review ONE facet of card N-08. You do not fix anything; you do not commit.

## The card
## Story

As a user on a read-only connection, I want the DB thread to refuse writing scripts and undo anything that slipped through, and I want the app to always know which database my queries run in, so that read-only is guaranteed and history lands on the right database.

## Scope

- `src/db/worker.rs`: read-only gate + rollback backstop in `Execute`, context query, `UseDatabase`, tests
- `tests/live.rs`: live tests for the criteria marked (live)

## Out of scope

- `Explore` (N-09)
- UI

## Acceptance criteria

- [ ] the worker keeps `cfg.read_only` of the open connection; it is cleared on `Disconnect` and on a failed connect
- [ ] read-only + refused script: `QueryFailed` with the `Refused` text, and nothing is sent to the server (no batch runs)
- [ ] read-only + allowed script: `BEGIN TRANSACTION` before the batches and `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION` after them, also after a failed batch; a failing rollback is reported as `QueryFailed` (live: a read-only `SELECT` returns its rows)
- [ ] not read-only: no gate, no transaction (existing behaviour)
- [ ] after a successful connect: `ContextChanged(DbKey)` from `SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()`, sent after `Connected` (live: database is `master` without a database in the config)
- [ ] after every `Execute` and `UseDatabase`: the context query again, `ContextChanged` only when the key changed (live: `USE tempdb` in a script yields `ContextChanged` with `tempdb`)
- [ ] `UseDatabase(db)`: runs `USE <quote_ident(db)>`; failure → `UseFailed { database, message }`; not connected → `UseFailed` with `not connected` (live)
- [ ] read-only blocks a write (live: `SELECT 1 AS x INTO #t` on a read-only connection fails with the gate's message)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
