# R-16 — Elasticsearch: config, worker thread, live tests

You implement card R-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The Elasticsearch twin of `src/kv/worker.rs`: its own thread, `EsCommand` in, the shared `Event` out.

## Constraints
- Test servers on this machine: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200.
Never use port 1433 (a tunnel to a client's server), 6379 or 9200.
- Mirror `src/kv/protocol.rs` and `src/kv/worker.rs` (read both first) for the thread, handle, notify and cancel.
- ureq 3.4.3: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ureq-3.4.3/src/` — an `Agent` from `Agent::config_builder()` with
  `timeout_global(Some(30 s))`, `http_status_as_error(false)`, TLS `disable_verification(insecure)`;
  read bodies with `body_mut().with_config().limit(64 * 1024 * 1024).read_to_string()`.
- Adding the two `Event` variants breaks the exhaustive match in `src/ui/app.rs` (`apply_event`): add one arm
  `Event::EsListed { .. } | Event::EsListFailed { .. } => {}` next to the `KeysScanned` arm.
- Live run: `ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' cargo test --test live_es -- --ignored`
  (user `elastic`).

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/es/*`, `src/db/protocol.rs`, one arm in `src/ui/app.rs`, `tests/live_es.rs`.

## Acceptance criteria
- [ ] `EsConfig::from_conn`: bare host → `http://host:port` (`https` with `encrypt`); a host starting with `http://`/`https://` is the base URL as given (trailing `/` trimmed); user+password → `Basic`, empty user + password → `ApiKey <password>`, both empty → no auth; `trust_cert` → `insecure`; database → `default_index`; `Debug` prints auth as `***` (tested)
- [ ] Connect: `GET /` → `Connected { server: "Elasticsearch <version.number>" }` (`OpenSearch …` when `version.distribution` is `opensearch`) and `ContextChanged(DbKey { server_name: base_url, database: default_index })`; failure → `ConnectFailed` with the reason
- [ ] Execute: `parse_console`; per request, on a read-only config without `allow_write`, `es::readonly::check_read_only` before sending (refusal → `QueryFailed`, rest skipped); `_cat` paths get `format=json` when the query has no `format`; body sent as `application/json` (`application/x-ndjson` for `_msearch`, `_bulk`); response > 64 MiB → `QueryFailed`; non-2xx → `QueryFailed` with `error.type: error.reason`; else `es::reply::shape` → `ResultStarted`/`Rows` per set; one `QueryDone` with the total rows; the cancel flag is checked between requests; 30 s timeout
- [ ] ListIndices / ListFields → `EsListed` / `EsListFailed` (items as the architecture says; `.`-indices hidden)
- [ ] live tests (`ES_TEST_*`, `#[ignore]`, skip when unset, each test creates and deletes its own index `mssql-ui-test-<name>` with direct ureq calls): connect shows the version; a search returns its hits with `_id`; read-only refuses `DELETE /<index>` and the index still exists; `allow_write` lets one `POST /<index>/_doc` through; ListIndices lists the test index; ListFields lists its fields with types

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# R-16 review — test-coverage, round 1

Ran `cargo test --lib es::` (91 pass) and `--test live_es` (6 ignored, no env). Protocol tests cover every `from_conn` criterion, `Debug` included. Findings:

- `src/es/worker.rs:228` — **the cancel check between requests has no test.** `execute_clears_the_cancel_flag_before_it_starts` covers only the reset at line 148, and it runs on a worker with no cluster, so the loop never runs. Delete the `if uplink.cancel.load(..)` block and every test still passes. This is an AC item: a cancelled multi-request script would keep sending requests, writes included. Fix: give `fake_cluster` a gate that holds the first answer, set `worker.cancel` while it waits, then assert the script ends in `QueryFailed { message: "cancelled" }` and the second request never reaches `seen`.
- `src/es/worker.rs:419` — **the 64 MiB limit has no test.** Map `BodyExceedsLimit` to `other.to_string()`, or drop `.limit(BODY_LIMIT)`, and nothing fails. This is an AC item, and its user-facing message `TOO_LARGE` goes unchecked. Fix: have the fake cluster send `BODY_LIMIT + 1` bytes (a cheap write on loopback) and assert `QueryFailed { message == TOO_LARGE }`.
- `src/es/worker.rs:477-486` — **two of the three `cat_as_json` branches have no test.** Only `?v` → `&format=json` is checked. Untested:
  - A `_cat` path with no query string (`?format=json` branch).
  - A path that already names `format` (must stay unchanged).
  
  A bug that always appends `&format=json`, or that adds a second `format` to `?format=txt`, would pass. The AC says explicitly "when the query has no `format`". Fix: add both cases to `execute_shapes_every_response_and_counts_all_rows`, or as a request-line assertion in a small extra test.
- `src/es/worker.rs:222` — **`allow_write` is only tested in `#[ignore]` live tests** (`allow_write_lets_one_post_through`). Normal `cargo test` never runs it. A regression to `let guarded = open.config.read_only;` passes CI. Fix: add a sibling of `read_only_refuses_a_write_and_skips_the_rest` with `allow_write: true` that asserts the `DELETE` reaches `seen` and the query ends in `QueryDone`.



