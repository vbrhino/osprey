# Review brief N-09 — facet: test-coverage

You review ONE facet of card N-09. You do not fix anything; you do not commit.

## The card
## Story

As the explorer, I want the DB thread to answer a node request with its children, so that the tree loads level by level without blocking the UI.

## Scope

- `src/db/worker.rs`: the `Explore` arm
- `tests/live.rs`: live tests

## Out of scope

- caching (the UI does)
- the read-only gate (catalog queries bypass it)

## Acceptance criteria

- [ ] `Explore { request_id, node }` → `Explored { request_id, node, items }` from `catalog::children`; an error → `ExploreFailed` with the message; not connected → `ExploreFailed` with `not connected` (unit test)
- [ ] live: `Databases` contains `master`; a database `mssql_ui_live` with table `dbo.t (id int not null, name nvarchar(50) null)`, created by the test on a non-read-only connection if missing, shows schema `dbo`, table `t`, and columns `id`/`int not null`, `name`/`nvarchar(50) null` in that order
- [ ] an `Explore` does not change the context (no `ContextChanged` after it)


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

# N-09 review — test-coverage, r1

Scope: `git diff build...HEAD` (src/db/worker.rs, tests/live.rs). `cargo test -q` green; live tests not run (no MSSQL_TEST_* env).

## Findings

- tests/live.rs:679 (`a_database_shows_its_schemas_its_tables_and_their_columns_in_order`) — `create_live_database` leaves the connection *in* `mssql_ui_live` (USE at :153), so every Explore runs with session db = target db. The bug the test's own comment names ("one reading the session's database instead shows the schemas of master") would pass: a Schemas/Objects/Columns query that drops the `[db].` prefix returns the same `dbo`/`t`/`id,name`. The unit tests in catalog.rs check the SQL text, not that the server reads the named database. Fix: after `create_live_database`, `use_database(&worker, "master")` (or tempdb) before the three Explores.
- src/db/worker.rs:208 (`Err(message) => ExploreFailed`) — AC1 "an error → `ExploreFailed` with the message" has no test. Only the not-connected arm is covered (worker.rs:572). An implementation that swallowed the error as `Explored { items: [] }`, or replied with a fixed message, passes every test. Fix: live test `Explore { node: Schemas { database: "mssql_ui_no_such_db" } }` → `ExploreFailed { request_id, node, message }` with matching id/node and non-empty message naming the server error. Then a follow-up command (e.g. `database_of`) to show the connection still works after the failure.
- tests/live.rs:646 (`exploring_leaves_the_connection_in_the_database_it_was_in`) — explores only `Node::Databases`. That is a server-level `sys.databases` query that cannot move the context under any plausible implementation. The node that could (a `USE`-based or `[db].`-qualified one — the case the comment describes: "reads databases other than the current one") is never explored here. Fix: in tempdb, explore `Schemas { database: "master" }` (and/or `Columns` in another db), then assert silence and `database_of == "tempdb"`.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
