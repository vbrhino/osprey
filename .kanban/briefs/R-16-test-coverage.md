# Review brief R-16 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# R-16 review — test-coverage, round 1

Ran `cargo test --lib es::` (91 pass) and `--test live_es` (6 ignored, no env). Protocol tests cover every `from_conn` criterion, `Debug` included. Findings:

- `src/es/worker.rs:228` — **the cancel check between requests has no test.** `execute_clears_the_cancel_flag_before_it_starts` covers only the reset at line 148, and it runs on a worker with no cluster, so the loop never runs. Delete the `if uplink.cancel.load(..)` block and every test still passes. This is an AC item: a cancelled multi-request script would keep sending requests, writes included. Fix: give `fake_cluster` a gate that holds the first answer, set `worker.cancel` while it waits, then assert the script ends in `QueryFailed { message: "cancelled" }` and the second request never reaches `seen`.
- `src/es/worker.rs:419` — **the 64 MiB limit has no test.** Map `BodyExceedsLimit` to `other.to_string()`, or drop `.limit(BODY_LIMIT)`, and nothing fails. This is an AC item, and its user-facing message `TOO_LARGE` goes unchecked. Fix: have the fake cluster send `BODY_LIMIT + 1` bytes (a cheap write on loopback) and assert `QueryFailed { message == TOO_LARGE }`.
- `src/es/worker.rs:477-486` — **two of the three `cat_as_json` branches have no test.** Only `?v` → `&format=json` is checked. Untested:
  - A `_cat` path with no query string (`?format=json` branch).
  - A path that already names `format` (must stay unchanged).
  
  A bug that always appends `&format=json`, or that adds a second `format` to `?format=txt`, would pass. The AC says explicitly "when the query has no `format`". Fix: add both cases to `execute_shapes_every_response_and_counts_all_rows`, or as a request-line assertion in a small extra test.
- `src/es/worker.rs:222` — **`allow_write` is only tested in `#[ignore]` live tests** (`allow_write_lets_one_post_through`). Normal `cargo test` never runs it. A regression to `let guarded = open.config.read_only;` passes CI. Fix: add a sibling of `read_only_refuses_a_write_and_skips_the_rest` with `allow_write: true` that asserts the `DELETE` reaches `seen` and the query ends in `QueryDone`.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
