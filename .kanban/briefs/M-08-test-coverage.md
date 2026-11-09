# Review brief M-08 — facet: test-coverage

You review ONE facet of card M-08. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want results to stream in while the query runs, batch by batch and result set by result set, so that the first rows of a huge query show up at once.

## Scope

- the `execute` function in `src/db/worker.rs`
- `tests/live.rs` with `#[ignore]` live-server tests

## Out of scope

- cancel
- PRINT/info messages
- rows-affected counts
- any change to the command loop beyond calling `execute`

## Acceptance criteria

- [ ] each batch from `split_batches` runs via `simple_query`; a `Metadata` item starts a new set: pending rows of the previous set are flushed first, then `ResultStarted { set_index }` (0, 1, … across all batches)
- [ ] rows are written with `write_cell` into the `Batcher` (2 000 rows / 50 ms) and sent as `Rows`; the rest is flushed at the end of each set
- [ ] `QueryDone { total_rows, elapsed }` after the last batch; an error stops the remaining batches and sends `QueryFailed` with the server message; `CapacityError` → `QueryFailed { message: "result too large" }`
- [ ] `ColumnMeta.type_name` is `format!("{:?}", column.column_type())`
- [ ] `tests/live.rs` (ignored, needs `MSSQL_TEST_PASSWORD`, sa@localhost:1433, trust_cert): two result sets in one batch; 100 000 rows arrive in more than one `Rows` chunk; a NULL reads `None`; an error in batch 2 of 3 yields `QueryFailed` and no `QueryDone`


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

# M-08 — review test-coverage (r2)

Scope: `git diff build...HEAD` (9d4d2dc + 6e74307). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: 80 passed, 2 ignored unit tests; 5 ignored in `tests/live.rs`.

How the r1 findings were handled:
- Set numbering across batches: fixed by the new test `set_index_counts_across_batches`.
- Order of the leftover flush and `ResultStarted`: fixed by `sequence` with three rows in set 0.
- `CapacityError` message: fixed by the unit test `an_overlarge_result_says_result_too_large`.
- Rows read before a failure: not fixed, see below.

## Findings

- `src/db/worker.rs:297` / `tests/live.rs:243` — **no test reaches the flush that runs after an error.** Since r2, a set ends with its batch. So in the `GO` failure test, batch 1's row goes out at the normal end of batch 1, and batch 2 fails before it opens any set. The `flush(&mut open)?` after a failed `streamed` therefore never has anything to send in any test. A plausible regression, such as `let rows = streamed?;` before the flush, or an early return out of the async block, would silently drop the rows read before an error in the same batch. All 5 live tests would still pass. That is the case the r2 doc comment promises: "the last chunk goes out even when the batch fails". Fix: add a live test with a single batch that fails at run time after some rows, e.g. `SELECT 1 AS one; RAISERROR('boom', 16, 1)`. Assert `sequence == ["started(0)", "rows(0)", "failed"]` and `chunks == [(0, 1)]`. The pending row is younger than 50 ms, so only the error-path flush can deliver it.
- `tests/live.rs` (whole file) — **the live tests are still unrun.** `MSSQL_TEST_PASSWORD` is not set here either. Two expectations are unconfirmed until someone runs `MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` once before accept: `Int4` for `SELECT 1`, and `NoSuchTableHere` in the message. The same run confirms that the event sequences hold. This is a gate for accept, not a code change.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
