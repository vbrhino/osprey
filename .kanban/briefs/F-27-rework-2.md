# F-27 — Elasticsearch search profile view

You implement card F-27 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-27-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Read-only (`POST _search`).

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
`src/es/` (pure parse), `src/ui/app/**`.

## Acceptance criteria
- [ ] a bool query with two clauses shows both with times (fixture)
- [ ] the toggle does not alter the editor text
- [ ] a response without a profile section shows a message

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
# F-27 review — test-coverage, round 1

Ran `cargo test -q profile`: 95 passed. All three acceptance criteria have a test; findings are edge gaps and one weak test.

## Findings

- src/es/reply.rs:608 (`a_profiled_search_adds_the_profile_set_after_the_hits`) — the only `shape` test uses a body without a profile section, so it asserts just the *message* fallback. No test that `shape` appends the real tree (columns `shard`/`query`/..., rows after the hits). If `shape` pushed `message_set()` always, or the wiring dropped the real set, tests stay green. Also asserts `len()==2` twice by building the same shape twice (redundant). Fix: feed `bool_profile()`-like body through `shape` and assert `sets[1]` has the `time_ms` column and 3 rows.
- src/ui/app/tests/es.rs:390 — test name/comment claim "only an Elasticsearch connection offers the toggle" and that the toggle is gated on `Kind::Elastic` in `run.rs`, but nothing tests the negative: no test that a SQL/non-Elastic connection shows no "Profile" checkbox, and none that `profile_search = true` on a non-Elastic connection sends the script unchanged. Removing the `Kind::Elastic` guard in `run.rs:346` (would corrupt a SQL script through `with_profile`'s fallback or, worse, profile a non-ES run) or `elastic` in `view.rs` passes all tests.
- src/ui/app/tests/es.rs:390 — no test that toggle *off* sends the text unchanged (the default path). If `run` always called `with_profile`, only this test (which sets it on) runs; the baseline would break unseen. Add toggle-off assertion: `requests[0].body` is `None`.
- src/es/profile.rs:216 — `with_profile` fallback "script that does not parse stays as it is" (documented in the doc comment) is untested. A regression returning `String::new()` or a partial rewrite on parse error would lose the user's text sent.
- src/es/profile.rs:216 — `with_profile` multi-request ordering of a non-search followed by a search is covered, but a request with a *pre-existing* `"profile": false` (overwritten to true) is not; `insert` overwrite is the behaviour and unpinned. Minor.
- src/es/profile.rs (`profile_set`) — untested branches that carry the "percent" acceptance: (a) `total == 0` → `0.0` (division guard; a regression gives `NaN`/`inf` text); (b) several root nodes in one shard or several `searches` entries (percent is of the sum of roots; only one root is tested); (c) depth ≥ 2 indentation (`"  ".repeat(depth)`; only depth 1 asserted); (d) missing `time_in_nanos`/`type`/`description`/`id` defaults. One extra fixture with a grandchild, two roots and a zero-time shard covers a–c.
- src/es/profile.rs:242 `percent_is_per_shard` — would still pass if `total` were summed per `searches` entry instead of per shard, and both shards use a single root of 100%, so it does not distinguish "per shard" from "per root". Weak: use two roots in one shard (e.g. 1:3 → 25/75) alongside a second shard.
- src/es/profile.rs `asks_profile` — only exercised indirectly; no case for `"profile": false`, `"profile": "true"` (string) or a non-search path with `profile:true`. A regression to `body.get("profile").is_some()` stays green; user then gets an unwanted extra "message" set for every search whose body mentions `profile` falsy.

## VERDICT: rework
(Real gaps: `shape` never tested with a real profile; the Kind-gate and toggle-off paths of the UI wiring are unpinned; `percent_is_per_shard` does not catch the bug it names.)


