# T-13 implement r1

## Commits
- `b265dee` vendor pristine tiberius 0.13.0 (registry copy, `.cargo-ok` dropped)
- `e736125` patch + `[patch.crates-io]` + forced worker arm
- `598a0f6` live tests
- `19a1296` architecture Libraries row

## Changed
- `vendor/tiberius/src/tds/stream/query.rs`: `QueryItem::Info(TokenInfo)`, `QueryItem::RowCount(u64)`, `QueryItem::Error(TokenError)` yielded in stream order; `forward_to_metadata` stops at them (so a leading `PRINT` is not swallowed by `simple_query`/`query`); `into_row_stream`, `collect_results`, `as_*`/`into_*` skip them; `columns()` doc says it drops skipped messages. Stream still ends with the first error as `Err` (upstream failure semantics kept).
- `vendor/tiberius/src/tds/codec/token/token_done.rs`: `row_count() -> Option<u64>` (only with `DONE_COUNT`).
- `vendor/tiberius/src/tds/codec/token/token_info.rs`: doc, `Clone`, getters mirroring `TokenError`; `#[allow(dead_code)]` removed.
- `vendor/tiberius/src/tds/stream/token.rs`: `#[allow(dead_code)]` on `ReceivedToken::Info` removed.
- `vendor/tiberius/src/lib.rs`: crate doc describes the patch; `TokenError`, `TokenInfo` exported at root.
- `Cargo.toml`: `[patch.crates-io] tiberius = { path = "vendor/tiberius" }`; `Cargo.lock` updated.
- `src/db/worker.rs`: `run_batch` ignores the three new variants (forced by exhaustive match; behaviour unchanged).
- `tests/live.rs`: `stream_items` helper (raw tiberius client) + `a_batch_streams_its_messages_rows_and_counts_in_order` (`["info hello","metadata","row 1","count 1","count 3","end"]`) + `a_batch_reports_every_error` (`["error first","error second","failed first"]`).
- `.kanban/architecture.md`: Libraries row.

## Vendor diff vs pristine (`git diff --stat b265dee HEAD -- vendor/tiberius`)
```
 vendor/tiberius/src/lib.rs                        |  9 ++++-
 vendor/tiberius/src/tds/codec/token/token_done.rs |  7 ++++
 vendor/tiberius/src/tds/codec/token/token_info.rs | 42 ++++++++++++++++++---
 vendor/tiberius/src/tds/stream/query.rs           | 45 +++++++++++++++++++----
 vendor/tiberius/src/tds/stream/token.rs           |  3 --
 5 files changed, 89 insertions(+), 17 deletions(-)
```

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (fmt leaves vendor untouched).
- Live, 127.0.0.1:14330: `cargo test --test live -- --ignored --test-threads=1` → 71 passed, 0 failed.
- Live in parallel (default threads): 1–3 flaky failures per run in DB-count / session-rowcount / showplan tests. Same flakes on the pre-patch baseline (`6ce38b0`, two runs, 2 failures each), so pre-existing interference between parallel tests sharing one server, not this patch.

## Open
- Behaviour change: an error-only batch now returns `Ok(stream)` from `simple_query`/`query` and fails on the first `try_next` that hits end of stream; all callers (worker, catalog, health, seed) drain or `into_*` the stream, and the live suite passes.
- `RowCount` from DONEPROC is included; whether an `EXEC` of a proc reports a count twice (DONEINPROC + DONEPROC) is not checked — A-13 should verify when it renders "n rows affected".
- vendor `.gitignore` ignores its own `Cargo.lock` (not needed for a path dependency).
- Process note: the first `query.rs` patch was applied with a python script in bash instead of the edit tool.

KANBAN-DONE T-13
