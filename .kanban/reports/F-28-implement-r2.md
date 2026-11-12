# F-28 implement r2

## Changed
- `src/es/details.rs`: `doc_values` defaults to false for `text`/`match_only_text`/`annotated_text`/`binary`; one clone less; tests: nested-type parent with children, multi-index dedup + order, explicit refresh interval, size boundaries (0, 1023, 1024, 1 MiB, u64::MAX) and unreadable size -> `n/a`; stale test comment fixed.
- `src/ui/app/index_details.rs`: store is `HashMap<profile, HashMap<index, _>>` (no per-frame key allocation), `ask()` keeps map and id counter private, the two `impl App` blocks merged.
- `src/es/worker.rs`: 2 tests — one failed call blanks its figures and all four calls are GETs; all four failing -> `QueryFailed` with the first message.
- `src/ui/app/tests/index_tabs.rs`: happy-path test now clicks the Details slot (index tab), checks the drawn set and that hits stay alone; new test: failure not retried by itself, click re-asks, reconnect forgets.
- `tests/live_es.rs`: asserts documents, primary shards, replicas, alias (created via PUT `_alias`), fields, on a read-only profile.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
Live `cargo test --test live_es -- --ignored index_details` on 19200 — pass.

## Open
- Live fixture index has no multi-field; covered by the unit test.

KANBAN-DONE F-28
