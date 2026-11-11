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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# R-21 review — test-coverage, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green. Existing tests unchanged (diff only adds 3 tests).

## Findings

- src/ui/key_tree.rs:241-243 / 266-271 — AC1 "cached per prefix, not every frame" has no test. Mutation: make `show_level` always call `children(keys, prefix)` and ignore `frame.listed` → every test still passes (the stale-cache test passes trivially because recompute is always fresh). Only perf_frames (an example, not a test) guards the cache. Why it matters: the card's core behaviour can regress silently. Fix: a test that proves a second frame without a new answer does not recut (e.g. a `#[cfg(test)]` cut counter on `children`, or assert `tree.listed` holds the prefix after a frame and is empty after `apply`).
- src/ui/key_tree.rs:~965 (`a_new_scan_answer_for_a_prefix_replaces_its_cached_children`) — only covers the case where the cached prefix `user:` was cut from the covering root scan and then a scan of its own arrives. No case of a second answer replacing a first answer for the *same* scan key (e.g. root `""` answered twice, or a `ScanFailed` → retry → `KeysScanned` on the same prefix). The AC wording is "new scan answer for the same prefix". Add: answer `""`, draw, re-request the same prefix (failed-folder retry path via `request`), answer with different keys, assert the drawn rows. Also: invalidation is global (`listed.clear()`), no test shows a *different* prefix's cache stays valid or gets refreshed — acceptable, but the mutation "clear only `listed[prefix]`" would break the covering-scan case and is caught only by this one scenario.
- src/ui/key_tree.rs:380-385, 313-336 — the "open folder is always drawn" rule (`frame.open`) has no test. Mutation: drop the `open.contains` branch (treat open folders as `header`-height rows) → a long list with an open folder in the middle gets its children skipped/mis-spaced; no test fails. Both scroll tests use only collapsed rows. Add: long folder list, open one near the top (or in the middle), scroll so it is partly off-screen, assert its children and the last folder still reachable.
- src/ui/key_tree.rs:386-398 — `.truncate()` on key labels (guards the constant-row-height assumption) is untested: a very long key name wrapping to several lines would shift the spacer maths. Add a test with a 400-char key in a long list and assert last row still reachable (or the label draws on one line). Mutation: remove `.truncate()` → no test fails.
- src/ui/key_tree.rs:160-165 — `reset()` clearing `listed`/`open` is not covered: `reset_forgets_…` draws after reset with no scan, so the cache is never read; removing the two `clear()` calls keeps it green. `listed.clear()` is also redundant with `store`'s clear; `open.clear()` has no observable effect. Either test an observable effect or drop the redundant lines.
- src/ui/key_tree.rs (scroll tests) — `scrolling_down_…_reaches_its_last_row/_folder` assert `key399` visible and `key000` gone after a 10 000-pt wheel, which clamps to the bottom. They do not check a mid-list position (wrong `pitch`/spacing off by `item_spacing` would still land at the clamped bottom if the total height is only slightly off). They would not catch a spacer error of a few px, nor rows drawn twice/skipped mid-list. Add a mid-scroll assertion: after scrolling by a known amount, the first drawn row is the expected index and rows are contiguous (no gap/duplicate).
- AC4 (`key_tree_10k` p95 ≤ 4 ms) — verified only by the example `perf_frames`, reported in `.kanban-out/R-21-implement-r1.md` (before 20.2 ms p95, after 0.08–0.15 ms). Not a test; acceptable as measured AC, but nothing guards it in CI. Informational.

## Not findings
- Drawing code (`show_children`, `show_node`) is exempt; no private-helper tests were added; the three new tests each catch a real bug class (stale cache, wrong spacer, wrong folder-header pitch).




