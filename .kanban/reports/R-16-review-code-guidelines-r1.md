# R-16 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q` green (936 passed, live tests ignored). No `#[allow]`, no `unwrap`/`expect` outside tests, no `Cargo.toml` change. Public surface (`EsConfig`, `EsCommand`, `EsHandle`, `spawn`) matches `.kanban/architecture.md`. `src/ui/session.rs` ignore arm is beyond the card's `app.rs` scope but required for exhaustive match.

Findings (minor, taste-level):
- src/es/worker.rs:226 — query body is an immediately-invoked closure returning `Result<bool, String>` — a named fn would read better; works as is.
- src/es/worker.rs:514 — `out.push_str(&format!(..))` allocates per byte; `write!` into `out` avoids it. Cold path.
- src/es/worker.rs:336 — `path.clone()` could be avoided by building `nested` first and moving `path` into the item. Cold path.

No defects in this facet.

VERDICT: accept

KANBAN-DONE R-16
