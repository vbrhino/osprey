# P-20 — Plan view: operator tree with cost bars

You implement card P-20 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-20-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/plan_view.rs` as in `.kanban/architecture.md`.

## Boundaries
Only `src/ui/plan_view.rs`.

## Acceptance criteria
- [ ] `cost_share` = own_cost / total, clamped to 0..=1; total 0 → 0
- [ ] `show_plan`: the statement (first line, hover full), then a collapsing tree, all open; each node: op (logical in weak text when it differs), object, `est rows` / `actual rows` (actual in red when > 10× or < 0.1× the estimate), a cost bar with %; nodes ≥ 25% in bold; warnings as ⚠ with text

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
# P-20 review — test-coverage, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all green (490 passed).

## Findings

- src/ui/plan_view.rs:101 (`rows_are_off`) — no test at the 10× / 0.1× boundary. The criterion is strict (`> 10×`, `< 0.1×`). A mutation `>`→`>=` or `<`→`<=` passes every test: the red tests use 100× and 0.001×, the near case 5×. Add exactly 10× and exactly 0.1× (not red) and just beyond them (red).
- src/ui/plan_view.rs:100 — the doc says "a tenth or less" but the code and criterion say strictly below a tenth. Fix the doc; the boundary test above pins the behaviour.
- src/ui/plan_view.rs (`rows_are_off`) — estimate 0 is untested. `actual > 0` with est 0 is red, and est 0 / actual 0 is not red. A drawn plan can have `estimated_rows == 0.0`, so a change in the zero handling goes unnoticed.
- src/ui/plan_view.rs:108 (`rows`) and the `est … rows` text — never asserted. `est 5.0 rows` / `est 100 rows` and the one-decimal rule are untested. Nothing fails if `est` is dropped or shows the wrong value. Two cases (<10 and ≥10) cover it. `rows` is a pure helper, so it is not exempt.
- src/ui/plan_view.rs:61 — `actual_rows: None` is untested: no "actual" run may be drawn. Every test either sets actual or ignores the text. Add one negative assertion.
- src/ui/plan_view.rs:47 / test `an_expensive_node_is_drawn_strong` — the criterion says "in bold"; the test and code only use `strong_text_color`, a colour, not a weight. The test passes whether or not the node is bold. Either the implementation or the criterion is out of line; the test cannot tell.
- tests `cost_share_*` — no plain mid-range case (e.g. 2.5 of 10 → 0.25) at the unit level. The bar test covers it indirectly, so low priority.

## Tests that catch nothing
None. The clamp, zero-total, first-line/hover, open-by-default, weak-logical, red-rows, percent and warning tests each guard a distinct plausible bug.




