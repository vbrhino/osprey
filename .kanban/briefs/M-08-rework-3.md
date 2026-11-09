# M-08 — DB worker: stream query results in chunks

You implement card M-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Fill the `execute` stub in `src/db/worker.rs` and add `tests/live.rs`. Acceptance criteria in the card.

## Constraints
- `use futures_util::TryStreamExt;` then `while let Some(item) = stream.try_next().await?` over
  `client.simple_query(batch).await?`. `tiberius::QueryItem::Metadata(meta)` → `meta.columns()`;
  `QueryItem::Row(row)` → `for (_, data) in row.cells()` push via
  `batcher.current().push_cell(|s| crate::model::cell::write_cell(data, s))`, then `row_done(Instant::now())`.
- One `Option<Batcher>` for the current set; `set_index` counter across batches.
- Keep it one function plus at most two small private helpers. No new public items.
- Live tests: build `ConnConfig { host: "localhost", port: 1433, user: "sa", password: env, trust_cert: true, .. }`,
  `spawn(|| ())`, send commands, collect events with `recv_timeout(30s)`. Use
  `SELECT TOP 100000 a.object_id FROM sys.all_objects a CROSS JOIN sys.all_objects b` for volume.
  Mark every live test `#[ignore = "needs MSSQL_TEST_PASSWORD"]`.

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/tds/stream/query.rs` — `QueryStream`, `QueryItem`, `ResultMetadata`.
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tiberius-0.13.0/src/row.rs` — `Row::cells`, `Column::column_type`.
- `src/db/protocol.rs`, `src/model/cell.rs`, `src/sql/batch.rs` (done).

## Boundaries
`src/db/worker.rs` (the `execute` fn and its helpers only) and `tests/live.rs`.

## Acceptance criteria
- [ ] each batch from `split_batches` runs via `simple_query`; a `Metadata` item starts a new set: pending rows of the previous set are flushed first, then `ResultStarted { set_index }` (0, 1, … across all batches)
- [ ] rows are written with `write_cell` into the `Batcher` (2 000 rows / 50 ms) and sent as `Rows`; the rest is flushed at the end of each set
- [ ] `QueryDone { total_rows, elapsed }` after the last batch; an error stops the remaining batches and sends `QueryFailed` with the server message; `CapacityError` → `QueryFailed { message: "result too large" }`
- [ ] `ColumnMeta.type_name` is `format!("{:?}", column.column_type())`
- [ ] `tests/live.rs` (ignored, needs `MSSQL_TEST_PASSWORD`, sa@localhost:1433, trust_cert): two result sets in one batch; 100 000 rows arrive in more than one `Rows` chunk; a NULL reads `None`; an error in batch 2 of 3 yields `QueryFailed` and no `QueryDone`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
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



