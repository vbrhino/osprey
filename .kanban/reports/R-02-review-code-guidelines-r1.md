# R-02 review — code-guidelines (r1)

Diff `build...HEAD`: `Cargo.toml` +4, `Cargo.lock` regenerated. No code touched.

Checks run:
- `cargo fmt --check` ok
- `cargo clippy --all-targets -- -D warnings` ok
- `cargo test -q` ok
- `cargo tree -d -e normal | grep -i rustls` → only `rustls-native-certs v0.8.5` (a different crate, not a duplicate rustls). `cargo tree -e normal -i rustls` → single `rustls v0.23.46` (redis, tokio-rustls/tiberius, ureq).
- Working tree clean.

Findings: none.

- Cargo.toml:23 — `ureq` line identical to AC.
- Cargo.toml:25-26 — `[dev-dependencies]` holds exactly `egui_kittest`, as in AC.
- No `#[allow]`, no dead code, no code changes.

VERDICT: accept

KANBAN-DONE R-02
