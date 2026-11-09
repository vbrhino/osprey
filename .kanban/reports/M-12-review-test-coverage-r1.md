# M-12 review — test-coverage, round 1

Checked: `cargo fmt --check`, `clippy -D warnings` clean; `cargo test session` 7 ok / 1 ignored; `cargo test --release session -- --ignored` → `a_result_too_large_fails_the_query` ok (1.3 s).

AC1–AC5 each have a test that fails on the obvious mutations: id reuse, sets not cleared, missing guard on any of the four query events, set appended instead of indexed, chunks counted instead of rows, `Done` rebuilt from received rows, sets cleared on `QueryFailed`, `Disconnected` failing a finished query.

## Findings

- `src/ui/session.rs:394-432` (AC6) — the test stops right after the failing `Rows`. The worker cannot see the UI-side `CapacityError`: it keeps streaming and ends with `QueryDone` for the same `query_id` (M-08 AC: "`QueryDone` after the last batch"). `apply` then overwrites `Failed("result too large")` with `Done { .. }` (`session.rs:87-96`), so the user never sees the failure and gets a truncated grid labelled as complete. No test catches this. Once the test applies the trailing events of the real stream (more `Rows`, then `QueryDone` for `id`), it has to assert that the status stays `Failed("result too large")`. That test fails today, so the reducer needs a guard too (for example: only `Running` moves to `Done`/`Failed`). The same test should also assert that `Running.rows` does not grow after the failure.
- `src/ui/session.rs:392-393` (AC6) — the only test for AC6 is `#[ignore]` and needs 4 GiB+ of RAM, so `cargo test` never checks the `too_large → Failed` wiring. This follows the precedent in `model/result.rs`, so it is not blocking on its own. But the finding above can be tested without filling the arena: a test that starts in `Failed(..)` (set directly or via `QueryFailed`) and then applies `QueryDone`/`Rows` exercises the same guard and runs in the normal suite.
- `src/ui/session.rs:121-123` — the branch "a set that never got a `ResultStarted` takes the chunk's columns" has no test. Every test sends `ResultStarted` before `Rows`. If the branch is removed, chunks get appended to a set with no columns (a `debug_assert` panic in debug, garbage rows in release), and no test fails. Add a test that sends `Rows` at a fresh `set_index` without `ResultStarted` and asserts the set's columns, `row_count` and `Running.rows`.

VERDICT: rework
KANBAN-DONE M-12
