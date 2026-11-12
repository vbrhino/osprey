# A-16 implement r1

## Changed
- `src/es/console.rs`: request lines may be indented; `"""…"""` literals become JSON strings (lines inside an open literal are never request lines or comments). Test for indented line replaces the old "indented is body" test; new test for triple quotes.
- `src/es/worker.rs`: `send` percent-encodes non-ASCII path bytes (UTF-8); `list_indices` counts all indices with one `POST /*,-.*/_search` (terms agg on `_index`), Lucene count as fallback per index; test updated to assert a single count request.
- `tests/live_es.rs`: live test `GET /индекс/_search`; helper encodes the index segment.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1058 passed).
`ES_TEST_*` live_es `--ignored`: 8 passed.

## Open
- Card scope also names per-request timeout setting and socket-aborting cancel; no acceptance criterion, not done.

KANBAN-DONE A-16
