# F-28 — Elasticsearch index details

You implement card F-28 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-28-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
GET endpoints only (all on the allow list).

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
`src/es/` (pure), `src/ui/app/**`, `tests/live_es.rs`.

## Acceptance criteria
- [ ] nested and multi-fields show with dotted paths (fixture)
- [ ] sizes human-readable
- [ ] works on a read-only profile; live test on 19200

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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# F-28 review — test-coverage (r1)

`cargo test -q` passes. Findings:

- src/es/details.rs:197 (fields test) — fixture has only `object` parents (`properties` without `type`) and `fields`. A mapping with `"type":"nested"` plus `properties` is not covered, though the criterion says "nested". Both branches of `collect_fields` run for a nested field (its own row, then its children). A bug that skips children of typed parents would pass. Add a `nested` field with children.
- src/es/details.rs:197 — no test for the multi-index (alias) case that the doc comment promises: a field listed once (`dedup_by`) and sorted. Removing sort/dedup would not fail any test.
- src/es/details.rs:~215 (settings test) — the comment says "falling back to a blank", but the code falls back to `1s (default)`. The test only covers the default path; an explicit `index.refresh_interval` (e.g. `30s`, `-1`) is never asserted. A wrong key or ignored value passes. Add an explicit-value case.
- src/es/details.rs:~205 (sizes test) — `human_size` boundaries untested: exactly 1024 (`1.0 KiB`), 1023, and the cap at PiB (`unit < UNITS.len()` loop; an off-by-one would panic on index). Also a non-numeric `store.size` → `n/a` is untested. The criterion "sizes human-readable" rests on a single value (1.5 MiB).
- src/es/worker.rs:~302 (`index_details`) — no test of the failure policy: one call fails → `n/a` figures, all four fail → `QueryFailed`. The worker tests already have a mock `TcpListener` (worker.rs:662), so it is testable. Likewise there is no test that only GETs are issued (the read-only claim rests on the live test alone).
- src/ui/app/index_details.rs:57 (`apply`) — only the happy path is tested. Missing: `QueryFailed` → `Failed`, then `retry_failed` re-asks; an event for another profile or an unknown query id passes through unchanged; `forget` on reconnect. These are real bugs in routing logic (an answer swallowed or leaked into the hits).
- src/ui/app/tests/index_tabs.rs:~480 — the happy-path test sends `ResultStarted` with empty columns and never asserts the set content or that the Details slot appears for an index tab (`view.rs` slot push, line 151). Removing that `|| tab.index.is_some()` would not fail any test.
- tests/live_es.rs:~470 — live test is `#[ignore]` and never asserts `Documents` (docs.count), aliases, or the `Primary shards` row. The "read-only" proof is only that the call succeeds. No alias is created, so the alias set and the `_alias` path are unexercised live. Acceptable but thin; add a docs-count assertion and one alias.




