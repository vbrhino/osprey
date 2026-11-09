# M-08 — review test-coverage (r3)

Scope: `git diff build...HEAD` (9d4d2dc, 6e74307, 6a61a96). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: 80 passed, 2 ignored unit tests; 6 ignored in `tests/live.rs`.

How the r2 findings were handled:
- Flush after an error: fixed. The new test `a_batch_that_fails_after_its_rows_still_delivers_them` (`tests/live.rs:273`) runs one batch that fails at run time after one row. That row is younger than 50 ms when the error arrives, so only the error-path flush (`worker.rs:297`) can deliver it. If the flush were dropped or moved after `streamed?`, the test's assertions on the event order and the chunks would fail. The `contains("boom")` check rules out a parse error passing as the run-time failure.

Each acceptance criterion now has at least one test that fails if its behaviour breaks.

## Findings

None that need code changes.

## Gate for accept, not a finding

- Nobody has run the 6 live tests yet: `MSSQL_TEST_PASSWORD` is not set in this environment. Before the card closes, someone with the password should run `MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` once. Two expectations stay guesses until then: `Int4` for `SELECT 1`, and the server's text appearing in `QueryFailed`.

VERDICT: accept
KANBAN-DONE M-08
