# Review brief P-08 — facet: test-coverage

You review ONE facet of card P-08. You do not fix anything; you do not commit.

## The card
## Story

As the editor and explorer, I want the DB thread to answer definition and catalog requests, so that scripting, go-to-definition, completion and quick search have their data.

## Scope

- `src/db/worker.rs`: the two arms
- `tests/live.rs`: live tests

## Out of scope

- caching (the app)

## Acceptance criteria

- [ ] `Definition` → `Definition { request_id, text }` or `DefinitionFailed`; not connected → `DefinitionFailed("not connected")`
- [ ] `LoadCatalog { database }` → `Catalog { database, objects }`; an error sends nothing but is not silent: it becomes `UseFailed { database, message }` (shown in the status line)
- [ ] live: on `mssql_ui_live` (created as in N-09) the definition of `dbo.t` contains `CREATE TABLE [dbo].[t]` and `[id] INT NOT NULL`; a view `dbo.v` (created by the test) returns its `CREATE VIEW` text; the catalog contains `dbo.t` with columns `id`, `name` in order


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

# P-08 review — test-coverage r1

Findings:

- tests/live.rs:1650 (`a_database_answers_its_objects_with_their_columns_in_declared_order`) — columns `id`,`name` are also alphabetical order; a catalog query that sorts by column name (or loses `column_id` ordering) still passes — AC "columns `id`, `name` in order" is not proven. Create the table (or a second one, e.g. `dbo.o (b int, a int)`) with declared order != alphabetical and assert it.
- tests/live.rs (definition test) — no test of `DefinitionFailed` with a live connection (unknown object → `not found: ...`). The AC's `Err` → `DefinitionFailed { request_id, message }` arm in worker.rs:~300 is only covered for "not connected"; a bug that maps `Err` to something else (wrong request_id, swallowed, `Definition` with empty text) goes unseen. Add a live case for `dbo.no_such_object` asserting `DefinitionFailed` with the same request_id.
- tests/live.rs:1650 — catalog test asserts only `dbo.t`; it never checks the answer is for the asked database beyond the echoed `database` field. Session sits in tempdb, so an unqualified query would be caught only if tempdb lacks `dbo.t`; fine today, but nothing else asserts `dbo.v` is a `View` kind. Minor; optional.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
