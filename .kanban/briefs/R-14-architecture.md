# Review brief R-14 — facet: architecture

You review ONE facet of card R-14. You do not fix anything; you do not commit.

## The card
## Story

As a user of a read-only Elasticsearch connection, I want only reading requests to reach the cluster, so that I cannot change data by accident.

## Scope

- new `src/es/readonly.rs`

## Out of scope

- the worker (R-16)

## Acceptance criteria

- [ ] allowed, table-driven: every endpoint of both allow lists in the architecture, with and without an index part (`/_search`, `/orders/_search`, `/orders,customers/_count`, `/shop-*/_search`), GET/HEAD/POST as the lists say; `GET /`; `GET /orders`; `GET /_cat/indices?v`; `POST /_sql?format=txt`
- [ ] refused, table-driven, reason naming method and endpoint: PUT/DELETE/PATCH on anything; `POST /orders/_doc`; `POST /_bulk`; `POST /orders/_update_by_query`; `POST /orders/_delete_by_query`; `POST /_reindex`; `POST /orders/_update/1`; `GET /orders/_flush`; `POST /_refresh`; `POST /_cache/clear`; `POST /orders/_forcemerge`; `POST /orders/_close`; `POST /_async_search`; `POST /orders/_pit`; `POST /_search/scroll`; `GET /orders/_search?scroll=1m`; `POST /_sql/close`; `POST /_query/async`; `POST /orders/_mapping`; `GET /../_bulk`; `GET /orders/%5Fbulk` (percent-encoded `_bulk`)
- [ ] a mutation that removes any one allow-list entry fails a test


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
