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
KANBAN-DONE V-01
