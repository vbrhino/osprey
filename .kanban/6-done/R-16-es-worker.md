---
id: R-16
title: Elasticsearch: config, worker thread, live tests
type: build
complexity: hard
tier: opus
depends_on: [R-02, R-12, R-14, R-15]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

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

- [x] `EsConfig::from_conn`: bare host → `http://host:port` (`https` with `encrypt`); a host starting with `http://`/`https://` is the base URL as given (trailing `/` trimmed); user+password → `Basic`, empty user + password → `ApiKey <password>`, both empty → no auth; `trust_cert` → `insecure`; database → `default_index`; `Debug` prints auth as `***` (tested)
- [x] Connect: `GET /` → `Connected { server: "Elasticsearch <version.number>" }` (`OpenSearch …` when `version.distribution` is `opensearch`) and `ContextChanged(DbKey { server_name: base_url, database: default_index })`; failure → `ConnectFailed` with the reason
- [x] Execute: `parse_console`; per request, on a read-only config without `allow_write`, `es::readonly::check_read_only` before sending (refusal → `QueryFailed`, rest skipped); `_cat` paths get `format=json` when the query has no `format`; body sent as `application/json` (`application/x-ndjson` for `_msearch`, `_bulk`); response > 64 MiB → `QueryFailed`; non-2xx → `QueryFailed` with `error.type: error.reason`; else `es::reply::shape` → `ResultStarted`/`Rows` per set; one `QueryDone` with the total rows; the cancel flag is checked between requests; 30 s timeout
- [x] ListIndices / ListFields → `EsListed` / `EsListFailed` (items as the architecture says; `.`-indices hidden)
- [x] live tests (`ES_TEST_*`, `#[ignore]`, skip when unset, each test creates and deletes its own index `mssql-ui-test-<name>` with direct ureq calls): connect shows the version; a search returns its hits with `_id`; read-only refuses `DELETE /<index>` and the index still exists; `allow_write` lets one `POST /<index>/_doc` through; ListIndices lists the test index; ListFields lists its fields with types

## Artifacts

- brief (= plan): `.kanban/briefs/R-16.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/R-16-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the user's fourth request (Elasticsearch engine, modularity review, performance suite, UAT suite).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 overseer: tier pinned to opus (owner: Claude takes what the local model is not expected to do).
- 2026-11-11 15:05 kanban-flow: implement on opus
- 2026-11-11 15:14 kanban-flow: facets accept after 2 round(s) on opus; merged; functional review: overseer
- 2026-11-11 15:30 overseer: functional accept — live_es 6/6; UAT: connect shows Elasticsearch 9.5.3 → 6-done
