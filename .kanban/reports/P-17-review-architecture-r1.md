# P-17 review — architecture, round 1

Checked: `git diff build...HEAD` touches only `src/ui/palette.rs` (no mod.rs/lib.rs/Cargo.toml change).
Public signatures match architecture.md: `Palette::{new, open, show}`, `PaletteAction` (3 variants), `rank`.
`cargo fmt --check`, `clippy --all-targets -D warnings` clean; `cargo test -q`: 322 passed.
No threading/channel concerns: pure UI, no DB access, `show` takes `&[CatalogObject]`.

Findings:
- src/ui/palette.rs:152 — `impl Default for Palette` is not in the fixed interface — required by clippy `new_without_default`; harmless, no action.
- src/ui/palette.rs:260-262 — private helpers (`same`, `starts_with`, `contains`, `lower`) are small and unallocating; no over-engineering found.

No actionable findings.

VERDICT: accept

KANBAN-DONE P-17
