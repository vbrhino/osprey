# T-08 review: code-guidelines (r2)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` clean (1304 unit tests pass). No `#[allow]` in `git diff build...HEAD -- src`.

r1 findings: both were "no action"; unchanged and still acceptable.

Delta since r1 (tests + merge of build's fit-to-window in src/ui/grid.rs): no new defect.
- src/ui/grid.rs:`show_grid` — per frame `GridFit` is cloned out of egui data (`base` Vec), compared with `widths`, and `widths.to_vec()`/`stretched` allocate again; small next to layout cost at 200 columns. Not a defect.
- `resize_handle` now returns the drag delta instead of taking `&mut f32`; cleaner, no dead code.

VERDICT: accept
KANBAN-DONE T-08
