# R-07 — Performance suite: UI frame scenarios

You implement card R-07 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-07-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Frame-time scenarios for the widgets that scale with data.

## Constraints
- Widgets: `mssql_ui::ui::grid::show_grid` (with `GridView`), `ui::key_tree::KeyTree` (feed it a `KeysScanned`
  event after `request("")`), `ui::explorer::Explorer` (feed it `Explored` events for databases, schemas and
  objects after the requests it returns — read its tests for the sequence).
- Scrolling: send `egui::Event::MouseWheel` (or set the scroll offset through the `ScrollArea` state) each frame.
- egui_kittest API: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui_kittest-0.37.0/src/` (`Harness::new_ui`, `step`, `run_steps`).

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
Only `examples/perf_frames.rs`.

## Acceptance criteria
- [ ] scenarios and budgets (per frame): `grid_wide_scroll` (100 000 rows × 200 short columns, 60 frames scrolling down) p95 ≤ 8 ms; `grid_big_cells` (50 rows × 4 columns of 1 MB text each, 30 frames) p95 ≤ 16 ms; `key_tree_10k` (`KeyTree` with 10 000 keys under the root, expanded, 30 frames) p95 ≤ 4 ms; `explorer_10k` (an `Explorer` schema with 10 000 tables expanded, 30 frames) p95 ≤ 4 ms
- [ ] frames are run with `egui_kittest::Harness::new_ui` (no GPU rendering), timing each `harness.step()`; output format, `PERF_OUT`, `PERF_ONLY` and exit-0 behaviour exactly as `examples/perf_core.rs` (R-04) — if R-04 is not merged yet, use the format from `.kanban/briefs/R-04.md`
- [ ] `cargo run --release --example perf_frames` finishes in under 2 minutes; report the table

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
# R-07 review — test-coverage (round 1)

Findings:

- examples/perf_frames.rs:368 (tests module) / Cargo.toml:28-31 — the 7 tests never run under `cargo test`: examples default to `test = false` and only `bench_ingest` is opted in (the Cargo.toml comment says so itself). `cargo test -q` shows none of them; only `cargo test --example perf_frames` runs them (7 pass). Every guard (scroll check, expand sequence, p95 rank, JSON keys, `over` rule) is dead in the normal test run, so a regression in them goes unseen. Fix: add `[[example]] name = "perf_frames" test = true`. (Same gap exists for `perf_core`; out of this card's scope, worth noting.)
- examples/perf_frames.rs:~100-108 (PERF_ONLY / PERF_RUNS / PERF_OUT handling in `main`) — no test for unknown `PERF_ONLY` error, non-positive/garbage `PERF_RUNS` error, or `PERF_OUT` append. AC requires behaviour "exactly as perf_core"; perf_core has no such tests either, so low severity. A small pure helper for env parsing would be testable; optional.
- examples/perf_frames.rs: `the_wide_grid_scenario_scrolls_down` and siblings assert only `timings.len()`; the real guard is the scenario's `Err` on a missing on-screen marker. That does catch the intended bugs (no scroll, tree not expanded), so acceptable. Not tested: the negative path (scenario returns `Err` when the precondition fails). Optional.
- Scenario parameters (100 000 × 200, 50 × 4 × 1 MB, 10 000 keys/tables, budgets 8/16/4/4 ms, frame counts 60/30/30/30) are not asserted anywhere; a typo in `SCENARIOS` or the constants would pass all tests. Cheap fix: one test pinning name/n/frames/budget per scenario (n and columns for the grids). Low severity, but this is the card's core acceptance data.
- Wall-time AC (< 2 min) is not testable in `cargo test`; verified only by running the example — outside this facet.




