# M-01 review — architecture (r1)

Scope checked: `git diff build...HEAD` (commit d35bab7), against `.kanban/architecture.md` and `.kanban/briefs/M-01.md`.

- `Cargo.toml` `[dependencies]` and `[profile.release]`: identical to the brief (diffed).
- `.cargo/config.toml`: as in the brief.
- Module tree: every file of `architecture.md` (except `examples/`, `tests/`) exists, with one `//!` line and no logic; `lib.rs` and every `mod.rs` declare exactly the listed children.
- `main.rs`: private unit struct `Blank`, empty `CentralPanel`, `run_native("mssql-ui", …)` as in the brief. No public items, traits, generics or abstractions added.
- No threading code yet, so there is no threading rule to check.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean.

Findings: none.

VERDICT: accept
KANBAN-DONE M-01
