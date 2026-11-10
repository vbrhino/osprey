# Q-01 review — architecture (r1)

Scope: `git diff build...HEAD` = `Cargo.toml` (+1 line), `Cargo.lock` (+323, redis and its transitive crates).

Checks:
- `Cargo.toml:22` is exactly the brief line and matches architecture.md line 22 and 716 (`=1.8.1`, no default features, `tls-rustls`, `tls-rustls-insecure`, `tls-rustls-webpki-roots`).
- No code, module, `lib.rs` or `mod.rs` touched; no threading concerns apply. Sync client fits the one-thread-per-connection model.
- `cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test -q` are green.
- `cargo tree -i rustls -e normal`: a single `rustls v0.23.46`, shared by `redis v1.8.1` and `tokio-rustls v0.26.6` (tiberius). No second rustls major.
- `cargo tree -d -e normal` lists only bitflags, core-foundation and syn duplicates; none from redis' TLS stack. `rustls-native-certs v0.8.5` is shared by redis and tiberius.

Findings: none.

VERDICT: accept

KANBAN-DONE Q-01
