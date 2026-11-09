# M-05 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/conn/config.rs` (+93). No `Cargo.toml`, `lib.rs` or `mod.rs` changes. `ConnConfig` fields, derives (`Clone, Debug, PartialEq, Default`), `to_tiberius(&self) -> tiberius::Config` and `display_name(&self) -> String` match `.kanban/architecture.md` exactly. Built with `Config` setters, no ADO string, SQL login only. No threading surface in this card; no extra traits, generics or abstractions.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (18 passed, 1 ignored): green.

## Findings

- src/conn/config.rs:10 — doc says "1433 is the default", but `#[derive(Default)]` (fixed by architecture) yields `port: 0`. — Misleads M-11 (`ConnectForm::new`) into trusting `ConnConfig::default()` for a usable port. Non-blocking: reword to "SQL Server listens on 1433 by default", or leave the 1433 default to the form.

VERDICT: accept

KANBAN-DONE M-05
