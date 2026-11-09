# M-01 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (Cargo.toml, .cargo/config.toml, src/**). Checks run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all three pass, with 0 tests.

## Findings
None actionable.

- `src/main.rs:1-18`: matches the brief. `fn main() -> eframe::Result`, a private unit struct `Blank`, and `eframe::App::ui` (the required method in eframe 0.37 `epi.rs:185`). No `unwrap`/`expect`, no `#[allow(..)]`, no clones or allocations.
- Every leaf module has exactly one `//!` line. Every `mod.rs` and `lib.rs` declares its children and carries a crate/module doc line. There is no dead code beyond the empty modules the card requires.
- `Cargo.toml` and `.cargo/config.toml` match the brief byte for byte. The absolute `target-dir` is mandated by the brief, so it is not a defect of this card.

VERDICT: accept
KANBAN-DONE M-01
