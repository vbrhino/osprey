# R-02 implement r1

## Changed
- Cargo.toml: `ureq = { version = "=3.4.3", default-features = false, features = ["rustls"] }` in [dependencies]; new [dev-dependencies] with `egui_kittest = { version = "=0.37.0", features = ["eframe", "snapshot", "wgpu"] }`
- Cargo.lock: updated

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (2 passed, 16 ignored).

`cargo tree -d -e normal | grep -i rustls`:
```
│   └── rustls-native-certs v0.8.5
```
Only a child line of a duplicated crate (not a second rustls). Cargo.lock holds one `rustls` entry: 0.23.46.

## Open
Nothing.

KANBAN-DONE R-02
