# R-02 review — test-coverage (r1)

Diff `build...HEAD`: `Cargo.toml` (+4 lines), `Cargo.lock`. No code, no tests added; none required (card scope is dependency pinning, "any code" out of scope).

## Checks run
- `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo test -q`: 851 passed, 0 failed (5+43+16 ignored, pre-existing).
- Criterion 1: `ureq = { version = "=3.4.3", default-features = false, features = ["rustls"] }` present in `[dependencies]` — exact.
- Criterion 2: `[dev-dependencies]` holds exactly `egui_kittest = { version = "=0.37.0", features = ["eframe", "snapshot", "wgpu"] }` — exact.
- Criterion 3 `cargo tree -d -e normal | grep -i rustls` output (only line; it is the crate `rustls-native-certs`, a child under the keyring duplicate, not a second rustls):
  ```
  │   └── rustls-native-certs v0.8.5
  ```
  `cargo tree -e normal -i rustls`: single `rustls v0.23.46` (redis, tokio-rustls/tiberius, ureq).

## Findings
- none actionable. A test asserting the Cargo.toml pins would only restate the manifest; the build itself (resolving `=` pins, features) is the check.

VERDICT: accept

KANBAN-DONE R-02
