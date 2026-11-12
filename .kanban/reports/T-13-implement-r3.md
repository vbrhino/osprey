# T-13 implement r3 — merge build

## Changed (commit `b4f7503`, merge of `build`)
- `tests/live.rs`: one conflict — both sides appended tests at the end of the file. Kept both: T-13's `stream_items` helper and its live tests, then build's `schema_read_returns_view_source_and_table_columns` … `every_row_of_deadlocks_carries_a_deadlock_report`.
- `.kanban/architecture.md`, `src/db/worker.rs`: auto-merged, no manual edits.
- Card work itself was complete in r2; nothing left.

## Vendor diff vs pristine (`git diff --stat b265dee HEAD -- vendor/tiberius`)
```
 vendor/tiberius/src/lib.rs                        |  9 ++++-
 vendor/tiberius/src/tds/codec/token/token_done.rs |  7 ++++
 vendor/tiberius/src/tds/codec/token/token_info.rs | 42 +++++++++++++++++++---
 vendor/tiberius/src/tds/stream/query.rs           | 43 ++++++++++++++++++-----
 vendor/tiberius/src/tds/stream/token.rs           |  3 --
 5 files changed, 87 insertions(+), 17 deletions(-)
```

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (lib 1321 passed, 0 failed across all binaries).
- Live, 127.0.0.1:14330, `cargo test --test live -- --ignored --test-threads=1`: 85 passed, 0 failed (includes build's new live tests on the patched driver).

## Open
- None.

KANBAN-DONE T-13
