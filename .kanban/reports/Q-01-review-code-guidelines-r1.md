# Q-01 review — code-guidelines, round 1

Diff `build...HEAD`: `Cargo.toml` +1 line, `Cargo.lock` +323 (generated, redis transitive deps).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green.
`cargo tree -d -e normal`: no `rustls` entry in the duplicate list (single rustls major). Duplicates listed are unrelated (bitflags, block2, core-foundation, miniz_oxide, objc2*, syn).
rustls lines in the tree: `rustls-native-certs v0.8.5` (shared by redis v1.8.1 and tiberius v0.13.0).

Findings:
- none. Line matches the existing exact-pin style (`=1.8.1`), `default-features = false`, no code touched, no `#[allow]`, no stray files.

VERDICT: accept

KANBAN-DONE Q-01
