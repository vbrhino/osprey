# T-08 — Grid lays out only visible columns

You implement card T-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/T-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Review of Z-14: cost is ~0.07 ms per column per frame on every repaint; 12 columns run at 2 ms.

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
`src/ui/grid.rs`, callers in `src/ui/app/view.rs`, `examples/perf_frames.rs`.

## Acceptance criteria
- [ ] `grid_wide_scroll` p95 ≤ 8 ms at 200 columns; new `grid_wide_hscroll` ≤ 8 ms
- [ ] a test drags a column wider, scrolls it out and back, and finds the width kept
- [ ] arrow key to an off-screen column scrolls it into view (tested)
- [ ] UAT stays green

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
# T-08 review — test coverage (r2)

Delta since r1: `cb3cd5c`. It shortens two test comments and changes the hscroll check in `examples/perf_frames.rs:295` from `first > 0` to `first > frames`. `cargo test -q` is green. `grid_wide_hscroll` p95 is 1.8 ms.

The new hscroll check is sound: at 300 pt per frame and columns of at least 32 pt, the first visible column index far exceeds the frame count. It adds no new defect.

## r1 findings

1. `src/ui/grid.rs:401` / `:389`: `visible_columns` and `column_lefts` still have no table test. The edge cases are still untested: a column only partly visible at either edge, a view starting exactly on a column boundary, a view past the last column, and zero columns. **Not fixed.**
2. `src/ui/grid.rs:1336` (`an_arrow_to_a_column_out_of_view_scrolls_it_into_view`): the assertion is unchanged, `(0.0..1_200.0).contains(&(cell.x + 50.0))` on the centre of the label. A column 11 with its right edge clipped by up to about 40 pt still passes. **Not fixed.**
3. `src/ui/grid.rs:420`: dragging narrower than `MIN_COLUMN_WIDTH` is still untested. **Not fixed.**
4. `src/ui/app/view.rs:641`: still no app-level test for drag persistence. This was optional, so it does not block.




