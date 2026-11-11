# R-02 review — architecture, round 1

Scope checked: `git diff build...HEAD` = `Cargo.toml` (+4) and `Cargo.lock` only. No code touched.

- `[dependencies]` gains exactly `ureq = { version = "=3.4.3", default-features = false, features = ["rustls"] }`. OK.
- New `[dev-dependencies]` holds exactly `egui_kittest = { version = "=0.37.0", features = ["eframe", "snapshot", "wgpu"] }`. OK.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: green.
- `cargo tree -d -e normal | grep -i rustls` output (only substring match; no duplicate `rustls` itself):
  ```
  │   └── rustls-native-certs v0.8.5
  ```
  `cargo tree -e normal -i rustls`: one version, `rustls v0.23.46`, used by redis, tokio-rustls (tiberius) and ureq.
- Threading rules: not applicable (no code).

Findings: none.

VERDICT: accept

KANBAN-DONE R-02
