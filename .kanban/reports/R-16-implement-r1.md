# R-16 implement r1

Commits: `defd3cb` (config, commands, worker, events), `27cab0e` (live tests).

## Files

| file | change |
|---|---|
| `src/es/protocol.rs` | new: `EsConfig` (+ `from_conn`, redacting `Debug`), `EsCommand`; private base64 for basic auth (no new dependency) |
| `src/es/worker.rs` | new: `EsHandle`, `spawn`; connect, execute, ListIndices, ListFields; unit tests against an in-process fake HTTP server |
| `src/es/mod.rs` | `pub mod protocol; pub mod worker;` |
| `src/db/protocol.rs` | `Event::EsListed`, `Event::EsListFailed` |
| `src/ui/app.rs` | one ignore arm in `apply_event` |
| `src/ui/session.rs` | **outside the brief's boundary**: a second exhaustive `Event` match; the two variants are added to its existing ignore arm. Forced by the new variants, no behaviour change |
| `tests/live_es.rs` | new: 6 `#[ignore]` tests, skip when `ES_TEST_*` unset, own index `mssql-ui-test-<name>` per test, created/deleted by direct ureq calls |

## Verification

- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green: clippy clean; lib 936 passed / 0 failed / 5 ignored; every other target passed.
- `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD=… cargo test --test live_es -- --ignored` — 6 passed (Elasticsearch 9.5.3).

## Choices beyond the architecture's literal wording (for R-17)

- Alias list URL is `/_cat/aliases?format=json&h=alias,index&s=alias` (extra `s=alias` for a sorted tree).
- Items: indices first (`index · <docs> docs · <health>`), then aliases. An alias over several indices is one item `alias → a, b`, not one per `_cat` row.
- Fields of an alias over several indices: deduped by dotted path, sorted, type from the first index. Multi-fields (`name.keyword`) are listed; plain objects without `type` are walked, not listed.
- Index name in `ListFields` is percent-encoded outside `[A-Za-z0-9-._+,*]`.
- A 2xx body that is not JSON is shaped as a JSON string; an empty one (HEAD) as `null` (no sets).
- Non-2xx without `error.type`/`error.reason`: `<status>: <error string>` or `<status>: <first 300 bytes>` (cut on a char boundary).
- NDJSON bodies get a closing `\n` when missing (Elasticsearch refuses the last line otherwise).

## Left open

- Implemented, no test: the 64 MiB body refusal (`ureq::Error::BodyExceedsLimit` → message) and the cancel check between requests (only the flag reset before a query is tested).
- Some test comments and `///` docs run two lines (same pattern as `src/kv/`).

KANBAN-DONE R-16
