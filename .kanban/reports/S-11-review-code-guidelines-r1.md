# S-11 review: code-guidelines r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green.

- src/main.rs:9 — `if let Ok(icon) = ...` silently drops a decode error on an `include_bytes!` asset that is always present — hides a broken icon; `.expect("embedded icon is valid PNG")` is simpler and drops the mutable `viewport` rebinding (taste, not blocking).
- .github/workflows/release.yml:25 — `macos-13` runner is retired by GitHub — x86_64-apple-darwin job would not start; use `macos-14` with `--target x86_64-apple-darwin` (cross-compiles on arm64). Outside the Rust facet, flagged for the functional reviewer.

No dead code, no `#[allow]`, no needless clones.

VERDICT: accept

KANBAN-DONE S-11
