# T-13 review — architecture (r2)

Since r1: `ff45e2f` (DONEPROC no longer counted; doc comment and Libraries row updated to match) and `b4f7503` (merge of `build`, conflict only in `tests/live.rs`). Non-vendor surface unchanged: `Cargo.toml` patch, `Cargo.lock`, Libraries row, `src/db/worker.rs` +2 (no-op arm), `tests/live.rs`. Threading unchanged. Vendor patch vs pristine `b265dee`: 5 files, +87 −17.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: green (lib 1321 passed; live tests ignored without `MSSQL_TEST_*`).

## r1 findings

- `vendor/tiberius/src/tds/stream/query.rs:120` (`forward_to_metadata`) — not fixed: neither `vendor/tiberius/src/lib.rs:4-9` nor the `architecture.md` Libraries row says a batch's first error now surfaces while iterating instead of from `query`/`simple_query`. r1 rated it non-blocking (every in-repo caller handles both paths); still non-blocking, still worth the one clause.
- `vendor/tiberius/tests/query.rs:546`, `:590` — not fixed; r1 allowed "leave as is". No change needed.

## New defects from the fix

- None. `ff45e2f` narrows `RowCount` to DONE/DONEINPROC in both `poll_next` and `surfaces`, and the doc comment and Libraries row match the code.

VERDICT: accept

KANBAN-DONE T-13
