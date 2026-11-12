# T-08 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches `src/ui/grid.rs`, `src/ui/app/view.rs` (sole caller), `examples/perf_frames.rs` (AC names `grid_wide_hscroll`). No `Cargo.toml`, `lib.rs`/`mod.rs`, other module or threading change. No new traits, generics or types; helpers are private free fns. Gates: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (lib 1228 passed).

## Findings (non-blocking)

- `.kanban/architecture.md:881` — still lists `show_grid(.., widths: &[f32], ..)`; code has `&mut [f32]` as the card scope demands. Doc and code disagree. Overseer to update architecture.md to `widths: &mut [f32]` (card did right not to touch it).
- `src/ui/app/view.rs:636-644` — when `self.widths[index]` does not match the set's column count, the grid gets a per-frame `flat` vec; a drag in that state writes into the temporary and is lost next frame. Transient (until widths are resampled), and `show_grid` itself is correct. Worth one comment line, or note it for the card that owns width sampling.

VERDICT: accept
KANBAN-DONE T-08
