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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# T-08 review — test coverage (r1)

Checked: `git diff build...HEAD` (3 commits). `cargo test -q` passes. Perf in release: `grid_wide_scroll` p95 1.77 ms, `grid_wide_hscroll` p95 1.74 ms, both under the 8 ms budget. UAT (`tests/uat`) needs live databases, so it was not run.

AC coverage:
- AC1 (perf): met by the measurement above. `the_wide_grid_scenario_scrolls_right` only proves that the scenario scrolls. That is enough for its purpose.
- AC2 (dragged width kept): `a_dragged_width_survives_scrolling_the_column_out_and_back` would fail if the width stopped living in `widths` or came back on the wrong column. Good.
- AC3 (arrow to an off-screen column): covered, but the assertion is weak (finding 2).

## Findings

1. `src/ui/grid.rs:401` (`visible_columns`) and `:389` (`column_lefts`) — these pure helpers have no direct test. The edge cases are untested:
   - a column only partly visible at the left or right edge;
   - a view that starts exactly on a column boundary;
   - a view past the last column;
   - zero columns.

   Why it matters: an off-by-one in either `partition_point` predicate (`<=` vs `<`, or using start instead of end) would leave out the partly visible edge column and leave a blank strip on screen. No current test fails for that:
   - `:820` only checks that fewer than 20 cells are drawn.
   - The arrow test and the drag test both settle on fully visible columns.

   The brief exempts `show*`, not its pure helpers. Add a table test on `visible_columns(&column_lefts(..), Rangef)` covering those cases.

2. `src/ui/grid.rs:1340` (`an_arrow_to_a_column_out_of_view_scrolls_it_into_view`) — the check `(0.0..1_200.0).contains(&(cell.x + 50.0))` does not prove what its message says ("the whole of column 11 is on screen"):
   - `center("v11")` is the centre of a left-aligned label (about left + 10), not the centre of the column.
   - The lower bound of 0 can never fail.

   So a column with its right edge clipped by up to about 40 pt still passes. That would catch an error in the scroll target of `spacing` size, or other small offsets in `columns_left`/`lefts`. Assert instead that the column's right edge is ≤ 1200, i.e. the label's left edge plus the column width minus padding. A rule x from `drawn.rules` works too.

3. `src/ui/grid.rs:420` — the minimum clamp on a drag (dragging narrower than `MIN_COLUMN_WIDTH`) is untested. If the clamp is removed, `widths` holds a negative or tiny value. Drawing still clamps it, so the screen looks right, but the next drag wider has to make up the hidden deficit first, and the handle feels stuck. A test that drags column 0 left by about 200 and asserts `widths[0] == MIN_COLUMN_WIDTH` would catch this.

4. `src/ui/app/view.rs:641` — no app-level test shows that a drag reaches `self.widths[index]`. If the drag landed in the `flat` fallback, or in a copy of the widths, it would be dropped every frame and the grid test (which owns its own `widths`) would still pass. This is low risk because the plumbing is two lines. Optional.




