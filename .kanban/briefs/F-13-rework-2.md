# F-13 — Aggregates on a selection

You implement card F-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Grid helpers.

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
`src/model/` (pure), `src/ui/app/view.rs`.

## Acceptance criteria
- [ ] numeric cells give sum and avg; mixed cells give count only; NULLs excluded (tested)
- [ ] a 1 000 000-cell selection is computed off the UI thread or incrementally without stalling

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
# F-13 review — test-coverage (r1)

Suite passes (`cargo test -q`). Findings:

1. src/model/aggregate.rs:164 (tests) — no multi-column block test. Every model and app test uses one column, so a bug in `cols` handling (only first column, off-by-one end, ignored range) passes. The status bar sums rectangles; the 2-D case is untested.
2. src/ui/app/aggregate.rs:80 — reversed corners untested. `from.row.min(to.row)..max+1` (and cols) is only exercised with from <= to. Swapping to `from..to+1` passes every test; Shift+Up/Left or Shift-click above the anchor would then sum nothing. Same for `in_block` (src/ui/grid.rs, no direct test, also no reversed-corner test, and the highlight is never asserted).
3. src/ui/app/aggregate.rs:42 `drain_aggregates` — stale-answer discard untested. A test that changes the block (or sort/query) before the old thread answers and asserts the old result is not filed would catch dropping the `*asking == answer.asking` check; nothing does.
4. src/ui/app/aggregate.rs:53 `track_aggregate` — recompute on change untested: no test that a new extent, a sort (`sorted`), or a new `query_id` starts a new thread/clears the result. Removing `sorted` or `query_id` from `Asking` leaves all tests green (stale sums after sort/rerun).
5. src/ui/app/aggregate.rs:97 `aggregate_text` — hiding when `asking.tab`/`asking.slot` differs from the one on screen untested.
6. src/model/aggregate.rs — number edge cases missing: negatives (min/max init with INFINITY, sign), whitespace-trimmed `" 5 "`, text first then numbers (`numeric` flag latching), all-text block distinct. `mixed_cells_give_count_only` doesn't assert `distinct`; first test only asserts distinct for numbers. `describe` positive path (min/max/avg text) is asserted only through one app test with loose `contains` on sum/avg; min/max never.
7. src/ui/grid.rs (arrow_move) — Shift+arrow when a block already exists (growing from `extent`, not `current`) and plain arrow while a block exists (`Extend(None)` plus selection move from `extent.unwrap_or(current)`) are untested; the plain-arrow case moves from the far corner, not the selected cell, which no test pins either way.
8. Acceptance 2 (1 000 000 cells off UI thread): only indirectly covered by the 3-cell app test (proves a thread answers). No test pins that `track_aggregate`/frame does not compute inline (e.g. frame returns with `result == None` for a large set before drain). Removing the `thread::spawn` and computing inline would keep all tests green. The "computing…" state is never asserted.
9. src/ui/app/tests/aggregate.rs — the end-of-test `extent = None` check conflates two causes; fine, but app test only covers col 1 / unsorted, so the sort-order mapping through `order_of` in the app is untested (model test covers `order` only).




