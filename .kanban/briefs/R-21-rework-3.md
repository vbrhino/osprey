# R-21 — Key tree: cached children, only visible rows drawn

You implement card R-21 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-21-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
`perf_frames` measured `key_tree_10k` at p95 19,6 ms per frame (budget 4 ms): the tree rebuilds `children()` (two BTreeMaps over all keys) and draws every row each frame.

Measure before and after with `PERF_ONLY=key_tree_10k cargo run --release --example perf_frames` and put both tables in the report.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
Only `src/ui/key_tree.rs`.

## Acceptance criteria
- [ ] `children(..)` is computed when a scan answer is applied (or a filter changes), cached per prefix, not every frame
- [ ] a long list of rows under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing key tree tests pass unchanged; a new test proves the cache is refreshed when a new scan answer for the same prefix arrives
- [ ] `key_tree_10k` p95 ≤ 4 ms (baseline 19,6 ms); report before/after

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
# R-21 review — test-coverage, round 2

Ran: fmt, clippy `-D warnings`, `cargo test -q` — green (891 passed).

## Round-1 findings

- Cache not tested (AC1) — fixed: `a_listed_prefix_is_cut_once_until_a_scan_answer_changes_it` counts cuts via the `cfg(test)` counter; would fail if the cache were bypassed. Weak spot: the last assert is `tree.cuts > 2` (not `== 3`), so a bug that recuts more than needed after an answer passes. Not a defect.
- Same-prefix answer — fixed enough: `request` refuses a Ready prefix, so the only same-key replacement is Failed→Loading→Ready, which is never cached. The existing test plus the cut-counter test cover the reachable cases.
- Open folder out of view — fixed: `an_open_folder_out_of_view_keeps_its_children` (asserts children drawn, no folders below).
- Mid-list scroll — fixed: contiguity and "view in the middle" asserts added to the key scroll test.
- `reset()` — fixed by removing the redundant clears (comment explains why); nothing left untested.
- **`.truncate()` / one-row key — NOT fixed.** src/ui/key_tree.rs (show_node, `Key` arm: `KIND_WIDTH`, `name_width`, `allocate_ui_with_layout`) — the constant-row-height guard grew into new layout code, still with no test: no test uses a long key name (grep for `repeat(`/long names finds none; all scroll-test keys are `keyNNN`). Mutation: drop `.truncate()` or the `allocate_ui_with_layout` width cap → every test still passes, while a long key then wraps/widens, row height ≠ measured `row`, and the skipped-rows spacer lands rows wrong. Add: a long list that includes a ~400-char key name (and a key with empty type), scroll to the bottom, assert the last key is reachable and the visible keys stay contiguous (or the long key draws as one row).




