# F-05 implement r2

## Changed (review: test-coverage)
- `src/es/reply.rs` — matcher also accepts the 7.x wording; unit test uses the body captured from the live 9.5 cluster, covers query string, trailing slash, other 400 body, other route/status, and asserts the cell text.
- `src/es/worker.rs` — non-live test: explain 400 through `execute` ends in one message row + QueryDone.
- `src/diag/mod.rs` — test that the four `.es` scripts request the paths/columns the card names (state, settings, stats, heap, disk).
- `tests/live_es.rs` — test index gets 0 replicas (green cluster); one live test per script checking columns/settings content (shards state, indices stats + 3 settings, nodes heap/disk) and the explain message row via the worker; replaces the single loop test.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
`live_es` on 127.0.0.1:19200 — 12 passed.

## Open
- Nothing.

KANBAN-DONE F-05
