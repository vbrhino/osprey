# F-28 implement r1

## Changed
- `src/es/details.rs` (new): `details_sets(settings, mapping, aliases, stats)` → 3 sets: summary (docs, store size human-readable, shards, replicas, refresh), fields (dotted nested/multi-field paths, type, analyzer, index, doc_values), aliases (filter, routing). 4 unit tests.
- `src/es/protocol.rs`: `EsCommand::IndexDetails { query_id, index }`.
- `src/es/worker.rs`: `index_details` — four GETs, answered as `ResultStarted`/`Rows`/`QueryDone` under `query_id`; failure only when all four fail.
- `src/ui/app/index_details.rs` (new): per-(connection, index) store, event interception, `load_index_details`, Details drawing.
- `src/ui/app.rs`, `src/ui/app/view.rs`: store field/forget on reconnect, event hook, Details slot also on index tabs (failed → retry on click).
- Tests: 1 app test (`tests/index_tabs.rs`), 1 live test (`tests/live_es.rs`, read-only profile).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1221 lib tests).
Live: `cargo test --test live_es -- --ignored index_details` on 19200 — pass.

## Open
- Architecture lists no F-28 signatures; new public items: `details_sets`, `EsCommand::IndexDetails`.
- Fixture index has no multi-field; multi-field dotted paths are covered by the unit test only.

KANBAN-DONE F-28
