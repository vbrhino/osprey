# R-07 implement r1

## Changed
- `examples/perf_frames.rs` (new; only file touched).
  - Scenarios: `grid_wide_scroll` (100k×200, 60 frames), `grid_big_cells` (50×4 cells of 1 MB, 30), `key_tree_10k` (30), `explorer_10k` (30).
  - Frame = one `Harness::step` (egui_kittest, no GPU), each timed.
  - Output/`PERF_OUT`/`PERF_ONLY`/exit 0 as `perf_core.rs`. `runs` column = frames; `PERF_RUNS` overrides frames per scenario. `over` = p95 > budget (budgets are p95).
  - Each scenario self-checks (grid scrolled, first key/table/big cell painted) and errors otherwise.
  - Scrolling uses `ui.scroll_with_delta_animation` (-300 pt/frame, no animation) inside the harness closure: `Event::MouseWheel` reached egui's input but ScrollArea did not move in kittest.
  - 7 unit tests (run with `cargo test --example perf_frames`; examples have `test = false` in Cargo.toml, which is out of bounds to edit, so plain `cargo test` skips them).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green. `cargo test --example perf_frames` — 7 passed.

`cargo run --release --example perf_frames` — 4 s run time (< 2 min):

| scenario | n | frames | median_ms | p95_ms | max_ms | budget_ms | |
|---|---|---|---|---|---|---|---|
| grid_wide_scroll | 100000 | 60 | 18.9 | 20.3 | 21.0 | 8 | OVER |
| grid_big_cells | 50 | 30 | 23.4 | 29.9 | 64.1 | 16 | OVER |
| key_tree_10k | 10000 | 30 | 25.8 | 29.4 | 31.7 | 4 | OVER |
| explorer_10k | 10000 | 30 | 27.3 | 30.1 | 31.9 | 4 | OVER |

## Open
- All four scenarios are over budget; reporting only, no hot-spot fixes (out of scope).
- Frame times include kittest's AccessKit tree update, which counts toward each `step`.

KANBAN-DONE R-07
