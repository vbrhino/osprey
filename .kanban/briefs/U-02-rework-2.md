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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# U-02 review — test-coverage, round 1

Ran `cargo test -q layout`: 4 pass. All three acceptance criteria have a test that fails if the behaviour breaks.

Findings:

- src/ui/grid.rs:146 — `stretched` is a pure helper with no unit test — its edge cases (sum 0 → unchanged, room < sum → never narrower, empty slice, proportional scale) are only reached indirectly through the grow case. A change to `.max(1.0)` (columns shrinking below sampled) or to the zero-sum guard would pass all four kittests. Add a unit test next to it.
- src/ui/app/tests/layout.rs:90 — only the left panel is dragged; the right panel's fraction path (`"side"` salt, `SIDE_WIDTH`) has no hand-drag test — a wrong salt or a shared key in the right panel would drop the user's drag undetected. AC2 says "a panel". Parametrise the drag test over both panels.
- src/ui/grid.rs:224 — `fit.base != widths` reset (new result set → `dragged` cleared) is untested — if it breaks, a column drag in one result freezes every later result at its first width. Add: drag a column, replace the result set with different sampled widths, assert the grid fills the window again.
- src/ui/app/tests/layout.rs:124 — the column-drag test never asserts that the drag changed the width (`dragged` vs the width before the drag) — if the drag silently stops working (hit-test offset after a layout change) the test still passes whenever the grid did not stretch, and it no longer checks the "dragged" branch. Assert `dragged < before - 10`.
- src/ui/app/tests/layout.rs:63 — AC1 states 900×600 → 1800×1000; test grows to 1800×600 only. Height is irrelevant to the code, so low risk, but the editor/grid "area" is measured as the central panel width, not the editor area. Minor; use the AC sizes.
- No test for shrinking the window after growth (panels re-fit smaller, grid back to sampled minimum without a horizontal gap or overflow). Not in an AC; optional.




