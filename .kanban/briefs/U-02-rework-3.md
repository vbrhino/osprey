# U-02 — Panels and grid follow the window size

You implement card U-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/U-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner feedback (2026-11-12): when the app starts small and is made larger, the columns/panels keep their small width.

## Pointers
`src/ui/app/view.rs` (panels, `SidePanel` default widths), `src/ui/grid.rs` (widths computed once per set).

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`src/ui/app/**`, `src/ui/grid.rs`.

## Acceptance criteria
- [ ] kittest: start at 900×600, resize to 1800×1000 → the left and right panels and the editor/grid area all grow (widths compared before/after)
- [ ] a panel resized by hand keeps its new fraction after a window resize (test)
- [ ] a grid opened at 900 px wide fills a 1800 px window after the resize, unless the user resized a column (test)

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
# U-02 review — test-coverage, round 2

`cargo test -q layout`: 5 pass.

Round-1 findings:

- Right panel not dragged — fixed. The drag test loops over both panels and asserts the drag moved the width.
- `fit.base != widths` reset untested — fixed. `a_new_result_fills_the_window_again_after_a_column_was_dragged` swaps in a 4-column result after a drag and asserts it fills the room.
- Column-drag test did not assert the drag took effect — fixed (`dragged < before - 10`).
- AC sizes 1800×1000 — fixed.
- Unfixed: src/ui/grid.rs:146 — `stretched` still has no unit test. `grid.rs` has a `mod tests` (line 531) but nothing touches `stretched`. Zero-sum guard, `.max(1.0)` (never narrower than sampled), empty slice and proportional scale are only reached through the grow case. A change to `.max(1.0)` or to the guard passes all five kittests. Add a unit test next to the helper.

New defects from the fixes: none.




