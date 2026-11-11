# Review brief F-25 — facet: test-coverage

You review ONE facet of card F-25. You do not fix anything; you do not commit.

## The card
## Story

As a Redis user, I want the biggest keys and namespaces, so that I find what eats memory.

## Scope

- `Analyse` on a Redis connection: sampled SCAN (default 10 000 keys, throttled pipelines) with `TYPE`, `MEMORY USAGE`, `TTL`; memory per type, top 20 keys, top namespaces, keys without TTL

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] states sample size and that totals are extrapolated
- [ ] cancel stops scanning; never `KEYS *`
- [ ] the largest key of a test set ranks first (live test)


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

# F-25 review — test-coverage (r1)

Static review of `git diff build...HEAD`. Tests not run (live tests need Redis).

## Findings

1. tests/live_redis.rs:1226 `a_cancelled_analysis_reports_cancelled` — flaky and weak.
   - `handle()` runs `cancel.store(false)` at the start of `Analyse`. The spinner thread must set the flag again before the first `cancelled()` check. If it loses that race, the analysis finishes and the test fails for the wrong reason.
   - It only proves a cancel seen at the first SCAN check. It does not cover the check between pipelines, which a bug could drop. It also does not show that scanning stops: no assertion that fewer keys were read, or that no `TYPE`/`MEMORY` went out after the cancel.
   - Why it matters: criterion "cancel stops scanning" is only half guarded.
   - Fix: raise the flag only after the first partial progress, or drive `analyse` in a unit test with an injected cancel flag, and test a cancel that lands after the SCAN loop.

2. src/kv/worker.rs:621 — "never `KEYS *`" has no test.
   - A regression to `KEYS *` passes every test, since the result shape is identical.
   - Fix: a live test that reads `INFO commandstats` before and after and asserts `cmdstat_keys` is absent or unchanged while `cmdstat_scan` grew. Or extract the SCAN loop into a testable function.

3. tests/live_redis.rs:1189 — the live "largest key ranks first" test does not check that the sample size is stated or that totals are extrapolated.
   - `note.contains("totals are")` matches both the exact and the extrapolated note. `sample.contains(" keys")` matches almost any string.
   - Nothing live uses `sample < DBSIZE`. Truncation to `sample`, SCAN dedupe and the `DBSIZE` pairing are untested.
   - Fix: seed more than N keys, call `analyse(&worker, N)`, and assert `cell(1,1) == "N of <dbsize> keys"` and that the note contains "extrapolated".

4. src/kv/worker.rs:675 `usage_of` — untested pure helper that holds the TTL mapping.
   - Not covered: TTL `-1` → `None` (feeds "keys without TTL"), `-2` and `type=none` → dropped, and a `MEMORY USAGE` nil → dropped.
   - A bug here, such as treating `-1` as `Some`, would empty the no-TTL table, and no test would fail.
   - Fix: unit tests for `usage_of`, one per reply shape. Also assert in the live test that a seeded key with `EXPIRE` has a TTL and one without has "none".

5. src/kv/memory.rs (tests) — gaps in aggregation:
   - `by_type` has no test. It has no assertion on per-type bytes or on the extrapolated columns.
   - The `TOP` = 20 cap is not tested for `top_keys` or `namespaces`. Use 25 keys and expect 20 rows.
   - An empty sample (an empty DB, `sampled == 0`) is not tested. This is the `Scale::up` divide-by-zero guard, and `report(&[], 0)` should not panic and should say "exact".
   - The summary rows for sampled memory and for keys without TTL are not asserted.
   - The namespace extrapolated columns (`keys (extrapolated)`, `bytes (extrapolated)`) are not asserted.

6. src/ui/app/tests/redis.rs:584 — only the happy path is covered.
   - Nothing checks that `analyse()` sends nothing on a non-Redis tab, a busy tab or a blocked tab. Those guards in `run.rs` could be deleted without a failing test.
   - `failure_of(Analyse)` and `reopens(Analyse)` (revival after a lost connection) are untested. `Execute` and `Scan` have such tests, so this is a coverage hole next to existing ones.

7. tests/live_redis.rs:1214 — cleanup runs after the asserts.
   - A failed assert leaves `mssql-ui-test:analyse:*` and the 200 KB key in the DB. A later run then ranks that stale key first and gives a false pass or fail.
   - Fix: run the cleanup before the asserts, or use a guard that cleans on drop.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
