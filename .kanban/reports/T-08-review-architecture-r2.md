# T-08 review — architecture (r2)

Delta since r1: merge `ad7b2d1` (build's fit-to-window `GridFit`/`stretched` kept, rewired onto the card's own resize handle). `git diff build...HEAD` still touches only `src/ui/grid.rs`, `src/ui/app/view.rs`, `examples/perf_frames.rs`. No `Cargo.toml`, `lib.rs`/`mod.rs`, other module or threading change. Gates: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (lib 1304 passed).

## r1 findings
- `.kanban/architecture.md:883` (was `:881`) still says `widths: &[f32]`, but the code takes `&mut [f32]`. This is an overseer doc fix; the card should not touch it. Unchanged, non-blocking.
- `src/ui/app/view.rs:825-830`: the per-frame `flat` fallback still loses a drag when the widths and column count don't match. Unchanged, non-blocking, same as r1.

## Merge resolution (new code)
- `resize_handle` now returns a delta. `show_grid` applies it after the scroll area: `widths ← given`, then the dragged column, then `GridFit { dragged: true }`. Widths are still written only into the caller's `&mut [f32]`, so the r1 contract holds. `GridFit` is a private struct with no trait or generic. It is needed to keep build's fit-to-window, so it is not over-engineering. No defect found.

VERDICT: accept
KANBAN-DONE T-08
