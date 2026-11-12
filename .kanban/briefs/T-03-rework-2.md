# T-03 — UAT report page

You implement card T-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The report the owner reads after a UAT run.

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
`tests/uat/support.rs`, `examples/uat_report.rs`.

## Acceptance criteria
- [ ] after a UAT run plus `cargo run --example uat_report` the page lists every scenario with its steps and screenshots in order
- [ ] a failed scenario is marked failed and shows its last screenshot
- [ ] dark page, relative image paths, opens from `file://` with no network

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
# T-03 review — test-coverage (round 1)

`cargo test --example uat_report`: 1 test, passes. Only that one test exists.

Findings:

- examples/uat_report.rs:136 — no test for a passed scenario — AC1 "lists every scenario in order" and the `passed` branch (`pass` class, "passed" label, no `last` marker on the final shot) are never asserted. An inverted `Some(true)`/`Some(false)` mapping, or a `last` marker on a passing scenario, would pass the suite unnoticed: the existing test asserts only `html.contains("failed")`.
- examples/uat_report.rs:136 — no test for several scenarios in one log — AC1 "every scenario". Interleaved or consecutive scenarios, and the summary count ("N scenarios, M not passed"), are untested. A `parse` that merges or drops scenarios would not fail.
- examples/uat_report.rs:60 — no test for a scenario without a `passed` line (killed or aborted run → `None`, "no result", counted as not passed, last shot marked) — the crash case is the one the owner most needs to see. Likewise no test for a failed scenario with zero steps (no panic, no `last`).
- examples/uat_report.rs:136 — AC3 only half-asserted — `!html.contains("http")` catches external URLs, but nothing asserts the dark ground (`color-scheme:dark` / `#0A0F1F`) or that `src` stays relative when the log holds a `\`-path. Dropping the dark styling would pass.
- examples/uat_report.rs:136 — the single test bundles five behaviours (rerun-replace, order, failed mark, last marker, escaping); a failure names none of them. `html.find(..) < html.find(..)` on `Option` also passes when both are `None`, but the preceding `contains` asserts cover that. Low severity: split it.
- tests/uat/support.rs:130,142 — `log_line` and `relative` (strip_prefix + backslash normalisation → the "relative image paths" half of AC3) have no test. A wrong prefix would write absolute paths into the log, breaking the `file://` page; only a manual run shows it. `relative` is a pure helper, so it is not exempt.
- tests/uat/support.rs:455 — `Drop for Uat` (pass/fail via `std::thread::panicking()`, the core of AC2) is untested. Nothing proves a panicking scenario logs `passed:false` or that `start`/`step`/`passed` lines land in order. The parser test uses a hand-written log, so a drift between the writer's JSON keys and the reader's keys (`scenario`, `step`, `file`, `passed`, `start`) would pass every test. No round-trip test links writer and reader.
- tests/uat/support.rs:180 — `steps.jsonl` is append-only and never truncated at run start. The `start` line fixes same-name reruns, but a scenario deleted or renamed since an earlier run stays in the report forever. The report lists scenarios that no longer exist; nothing tests or documents this.




