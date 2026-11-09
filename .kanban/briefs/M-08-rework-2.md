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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# M-08 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` (execute + private helpers) and `tests/live.rs`. No `Cargo.toml`/`lib.rs`/`mod.rs`/protocol change; command loop untouched; public signatures unchanged. DB thread owns the client, channels stay `std::sync::mpsc`, UI never blocks. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (live tests ignored, not run).

## Findings

- `src/db/worker.rs:215` / `src/db/worker.rs:321` — the `Batcher` outlives its batch: `run_batch` returns at the end of the stream without flushing, so the tail (< 2 000 rows, and any rows younger than 50 ms) of a batch's last set is only sent when the *next* batch's first `Metadata` arrives, or after the whole script (`execute`'s final flush). `SELECT TOP 10 … GO WAITFOR DELAY '00:01:00'` or `… GO UPDATE big_table …` keeps those 10 rows off screen until the later batch finishes. Violates the AC "the rest is flushed at the end of each set" (a set ends no later than its batch) and the data-flow goal "first rows reach the screen fast". Fix: flush and send the batcher at the end of `run_batch` (and on its error path), so the batcher is local to `run_batch`.
- `src/db/worker.rs:255-263` — follows from the above: carrying `&mut Option<Batcher>` and `&mut usize` across batches (7-parameter `run_batch`, `set_index` advanced only when a previous batcher exists) is state threading the spec does not need. With a per-batch batcher, `run_batch` needs only a running "next set index" counter; `execute`'s trailing flush then shrinks to nothing. Not a separate defect; resolve together with the first finding.




### test-coverage
# M-08 — review test-coverage (r1)

Scope: `git diff build...HEAD` (9d4d2dc). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: 79 passed, 2 ignored unit tests; 4 ignored in `tests/live.rs`. The live tests were not run: port 1433 answers but `MSSQL_TEST_PASSWORD` is not set here, and the implementer did not run them either.

## Findings

- `tests/live.rs:211` (`an_error_in_the_second_batch…`) / `src/db/worker.rs:280` — **no test numbers sets across batches.** The AC says `ResultStarted { set_index }` counts "0, 1, … across all batches". Every test that gets a second set gets it from inside one batch (`two_selects_in_one_batch…`). The only multi-batch test stops after the first set. If `set_index` were reset per batch, or the batcher re-created per batch, every test would still pass. Fix: add a live test with `SELECT 1 AS a\nGO\nSELECT 2 AS b` that asserts `started == [0, 1]`, `chunks == [(0,1),(1,1)]` and `QueryDone { total_rows: 2 }`. That also covers `total_rows` summing over batches (`worker.rs:205`), which no test covers now.
- `tests/live.rs:218` — **the rows read before a failure are never checked.** Batch 1's row is still pending in the batcher when batch 2 fails, so only the final flush (`worker.rs:213`) delivers it. The implementer flagged this as deliberate. The test checks `started` and the last event, not `chunks`. If the flush were dropped or moved after `QueryFailed`, the test would still pass. Fix: assert `chunks(&events) == [(0, 1)]` and that the `Rows` event comes before `QueryFailed`.
- `src/db/worker.rs:171` — **the AC's `CapacityError → "result too large"` has no test.** A live test is impractical (it needs a 4 GiB chunk). A unit test `assert_eq!(QueryError::from(CapacityError).to_string(), "result too large")` in `worker.rs` is enough to catch the AC-mandated message changing or the conversion going to another variant.
- `tests/live.rs:134` — **"flush pending rows first, then `ResultStarted`" has no test.** The test checks `chunks` and `started` as separate lists, never their order in the stream. If set 0's remaining rows were sent after `ResultStarted{1}` (still tagged 0), the test would pass. Fix: assert the event sequence `ResultStarted(0), Rows(0), ResultStarted(1), Rows(1), QueryDone`. Have set 0 return a few rows so the flush is a real pending remainder.
- `tests/live.rs:144` / `:218` — **unverified assumptions.** Nobody has run these tests against a server. `SELECT 1` → `ColumnType::Int4` (rather than `Intn`) and the message containing `NoSuchTableHere` are guesses until someone runs `MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored` once before accept.

Not findings: the 50 ms age flush and the `Abandoned` path are covered or out of reach. `Batcher` unit tests cover age and size, and `Abandoned` needs a dropped receiver mid-stream. Neither is an AC edge worth a live test.



