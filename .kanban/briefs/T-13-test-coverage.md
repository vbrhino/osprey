# Review brief T-13 — facet: test-coverage

You review ONE facet of card T-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output, row counts and every error of a batch, so that the app can show what a script did.

## Scope

- vendor `tiberius 0.13.0` under `vendor/tiberius` with a minimal patch, wired with `[patch.crates-io]` in `Cargo.toml`: `QueryItem` (or a side channel on `QueryStream`) yields `Info` messages and `Done*` row counts; errors after the first are kept
- a `vendor/tiberius/PATCH.md`-free approach: the diff is described in the crate's top-level doc comment and in `.kanban/architecture.md` Libraries

## Out of scope

- using the messages in the UI (A-13, F-15)

## Acceptance criteria

- [ ] a live test on 14330 (`tests/live.rs`): `PRINT 'hello'; SELECT 1; UPDATE ... ` on a temp table yields the info message, the row, and the done count, in order
- [ ] two errors in one batch are both reported
- [ ] the diff against upstream 0.13.0 is small and listed (report `git diff --stat` of the vendor dir against the pristine copy)
- [ ] all existing tests green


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

# T-13 review — test-coverage r2

Checked `ff45e2f` (diff `19a1296..HEAD`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all pass. Live tests not run by this reviewer (no `MSSQL_TEST_*`). The implementer reports 72/72 live passed on 14330, sequentially.

## r1 finding: DONEINPROC/DONEPROC count arms untested — fixed

- `tests/live.rs:3278` `a_procedure_reports_each_count_once` runs `EXEC #bump` and asserts `["count 3", "end"]`.
  - Dropping the `DoneInProc` arm at `vendor/tiberius/src/tds/stream/query.rs:438` gives `["end"]`, so the test fails.
  - A duplicate count for the same statement gives a second `count 3`, so the test fails.
- The `DoneProc` arm is removed. The implementer's probe (`T-13-implement-r2.md`) found that DONEPROC carries no `DONE_COUNT` for either `EXEC` or RPC, so that arm was dead code.
- `surfaces` (`query.rs:454`) matches the same two token kinds as `poll_next`, so `forward_to_metadata` still stops at every item the stream yields.
- No new defect found.

## Findings

None.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
