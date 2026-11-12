# Review brief V-01 — facet: test-coverage

You review ONE facet of card V-01. You do not fix anything; you do not commit.

## The card
## Story

As a user who runs SELECT * on a huge table, I want the app to stop reading at 100 000 rows and wait, so that memory stays sane and I decide whether to load more.

## Scope

- `src/db/worker.rs`: a shared `allowance: Arc<AtomicU64>` on the handle; the read loop stops reading when rows reach it and waits (cancellable) until the allowance grows or cancel is raised
- `Event::Paused { query_id: u64, rows: u64 }` in `src/db/protocol.rs`; one ignore arm in the app until V-02

## Out of scope

- UI (V-02)
- count (V-03)

## Acceptance criteria

- [ ] live: with allowance 1000, a 50 000-row SELECT sends 1000 rows and `Paused { rows: 1000 }`, then nothing; raising the allowance to 2000 resumes and pauses at 2000; lifting it finishes with `QueryDone` and 50 000 rows in total
- [ ] live: cancel while paused ends the query with the rows kept (`QueryFailed`/cancel status as today) and the connection runs the next query
- [ ] rows already batched are flushed before `Paused`; the pause does not block the worker's other channels beyond this query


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

# V-01 review — test-coverage, round 1

I ran the two new live tests against 127.0.0.1:14330 and both passed. I did not mutate the code; the mutations below are reasoned from the diff.

What the tests cover:
- `tests/live.rs:1521` covers AC1: pause at the allowance, silence while paused, resume, run to the end, 50 000 rows in total. It also checks the flush before `Paused`: `rows_in(first) == 1000` fails if the batched rows stay in the batcher.
- `tests/live.rs:1580` covers AC2: cancel while paused, the rows are kept, the next query runs.

## Findings

- `src/db/worker.rs:1377-1379`: the exactly-the-allowance case is not tested.
  - The code comment claims "a result of exactly the allowance ends without a pause", but no test exercises it.
  - Plausible bug: moving the check to after `progress.rows += 1` (pause after the last allowed row) still passes `a_query_pauses_at_its_allowance…`. A `SELECT TOP 1000` with allowance 1000 would then hang in `Paused` instead of sending `QueryDone`.
  - Add a live test: allowance 1000, `TOP 1000` → `QueryDone { total_rows: 1000 }` and no `Paused`.

- `src/db/worker.rs:1434-1440` (`Progress`, rows counted across sets and batches): nothing tests counting across sets or batches.
  - Both tests run one set in one batch.
  - Plausible bug: a per-batch or per-set counter, which is how this code read before the change, still passes every test. A multi-statement script would then read up to N × the allowance.
  - Add a live test: allowance 1000, `SELECT TOP 600 …; SELECT TOP 600 …` (and/or across `GO`) → `Paused { rows: 1000 }` with 600 + 400 rows, and 1200 in total after lifting the allowance.

- `src/db/worker.rs:1363` (plan rows are not counted against the allowance): untested. This is minor and optional.
  - Plausible bug: counting plan XML rows would pause a statistics run early or emit a wrong `rows`.
  - A run with `statistics: true` and an allowance just above the data rows that ends in `QueryDone` would catch it.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
