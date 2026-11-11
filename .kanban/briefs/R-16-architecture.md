# Review brief R-16 — facet: architecture

You review ONE facet of card R-16. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to connect to Elasticsearch and run console requests, so that I can query my cluster from the same tool.

## Scope

- new `src/es/protocol.rs`, `src/es/worker.rs`
- `src/db/protocol.rs`: `Event::EsListed`, `Event::EsListFailed`
- `src/ui/app.rs`: one ignore arm for the two events
- new `tests/live_es.rs`

## Out of scope

- UI: tree, profile kind, tabs (R-17..R-19)

## Acceptance criteria

- [ ] `EsConfig::from_conn`: bare host → `http://host:port` (`https` with `encrypt`); a host starting with `http://`/`https://` is the base URL as given (trailing `/` trimmed); user+password → `Basic`, empty user + password → `ApiKey <password>`, both empty → no auth; `trust_cert` → `insecure`; database → `default_index`; `Debug` prints auth as `***` (tested)
- [ ] Connect: `GET /` → `Connected { server: "Elasticsearch <version.number>" }` (`OpenSearch …` when `version.distribution` is `opensearch`) and `ContextChanged(DbKey { server_name: base_url, database: default_index })`; failure → `ConnectFailed` with the reason
- [ ] Execute: `parse_console`; per request, on a read-only config without `allow_write`, `es::readonly::check_read_only` before sending (refusal → `QueryFailed`, rest skipped); `_cat` paths get `format=json` when the query has no `format`; body sent as `application/json` (`application/x-ndjson` for `_msearch`, `_bulk`); response > 64 MiB → `QueryFailed`; non-2xx → `QueryFailed` with `error.type: error.reason`; else `es::reply::shape` → `ResultStarted`/`Rows` per set; one `QueryDone` with the total rows; the cancel flag is checked between requests; 30 s timeout
- [ ] ListIndices / ListFields → `EsListed` / `EsListFailed` (items as the architecture says; `.`-indices hidden)
- [ ] live tests (`ES_TEST_*`, `#[ignore]`, skip when unset, each test creates and deletes its own index `mssql-ui-test-<name>` with direct ureq calls): connect shows the version; a search returns its hits with `_id`; read-only refuses `DELETE /<index>` and the index still exists; `allow_write` lets one `POST /<index>/_doc` through; ListIndices lists the test index; ListFields lists its fields with types


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
