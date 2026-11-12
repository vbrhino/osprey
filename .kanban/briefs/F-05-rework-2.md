# F-05 — Diagnostics: Elasticsearch shards, allocation, index details

You implement card F-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Elasticsearch diagnostics on the F-01 library.

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`diagnostics/elasticsearch/*`, `src/es/reply.rs` if a shape is needed, `tests/live_es.rs`.

## Acceptance criteria
- [ ] shards: `GET /_cat/shards?format=json` with state; allocation explain (`GET /_cluster/allocation/explain`, a 400 "no unassigned shards" becomes a one-row message); indices with settings (shards, replicas, refresh) and stats; nodes with heap and disk
- [ ] all pass the gate; live test on 19200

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
# F-05 review: test-coverage (r1)

Findings:

- src/es/reply.rs:27, 601 — The 400 matcher and its only test rest on an invented body. The fixture is "There are no unassigned shards in this cluster." and the matcher is `contains("no unassigned shards")`. From memory, real Elasticsearch answers "unable to find any unassigned shards to explain [...]". I could not check this live: 19200 returned 401 without credentials. If the real text differs, a healthy cluster still shows an error. Nothing would fail, because the fixture was written to fit the matcher. Fix: pin the fixture to a body captured from the live cluster, or match on a stable field (status 400 plus the `illegal_argument_exception` type and the route) as well as the text.
- tests/live_es.rs:362-382 — The live test never reaches the 400 path. `TestIndex` creates the index with default settings (1 replica). On a single-node scratch cluster that leaves an unassigned replica, so explain returns 200 with a real explanation. The row-count check passes either way. No test shows that the worker turns the 400 into the one-row message, so the acceptance criterion "400 becomes a one-row message" is covered only by the unit test of the pure helper. Fix: add a live case with `number_of_replicas: 0` on every index, or assert the message column and text when the cluster is green.
- src/es/worker.rs:260 — The new branch in `execute` has no non-live test. If the call were dropped or the arguments swapped (`answer.body` against `req.path`), only an `#[ignore]` live test could notice, and it cannot see the 400 case (previous finding). Nothing runs it in `cargo test`.
- src/es/reply.rs:601-606 — The helper test omits edge cases the code handles: a path with a query string (`?x=1`), a trailing slash (`/_cluster/allocation/explain/`), and a different 400 body on the same route (the "stays an error" comment promises this, but the test only varies the body to `{}`). A bug in the `split('?')` / `trim_end_matches` logic would go undetected. The cell text is also never asserted, only the row count and column name.
- src/diag/mod.rs:230-232 — The loader test checks titles only. It does not check engine, kind, or that each bundled `.es` file parses into the requests the card names (`/_cat/shards`, `/_cluster/allocation/explain`, `/_cat/indices` plus `_settings`, `/_cat/nodes`). Editing a script path, the `h=` columns or the `format=json` would pass. The criteria name state, settings (shards, replicas, refresh) and heap/disk, and nothing asserts those columns are requested. The live test checks only `total_rows > 0` per script.
- tests/live_es.rs:362-382 — `total_rows > 0` is weak for `indices.es`, which runs two requests. If the second (`_settings`) returned nothing, the script would still pass. The test also does not check that the shards result has a `state` column, that nodes has heap and disk, or that settings has refresh_interval, number_of_shards and number_of_replicas. That is the content the card asks for.
- tests/live_es.rs:362-382 — The test mixes two concerns in one case (read-only passthrough and explain message). With the loop over all diagnostics, a failure points at a title but not at which assertion mattered. It also skips the "live test on 19200" intent for the 400 case, as noted above.



