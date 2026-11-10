# N-12 review — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/store/secrets.rs` (+68), the file `architecture.md` assigns to N-12. No `Cargo.toml`, `lib.rs` or `store/mod.rs` change (`pub mod secrets;` already present; `keyring = "=4.2.0"` already pinned, default `v1` → macOS Keychain / Linux Secret Service, per vendored `keyring-4.2.0/src/v1.rs`).

- Public surface matches `architecture.md:290-296` exactly: `SecretError(pub String)` with `#[error("keychain: {0}")]`, `set_password`, `password -> Option<String>`, `delete_password`.
- Service `mssql-ui`, account `profile-<id>`: `secrets.rs:6,15`.
- `NoEntry` → `Ok(None)` / `Ok(())`; every other `keyring::Error` (including `Entry::new` failures such as `NoDefaultStore`) → `SecretError(error.to_string())`.
- Threading: plain synchronous calls, no thread, channel or shared state; fits "store and keychain calls run on the UI thread, only on discrete user actions" (`architecture.md:44`). Callers own that rule.
- No extra abstraction: two private helpers (`entry`, `keychain_error`), no trait, no generics.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean (round-trip test ignored as specified).

No findings.

VERDICT: accept
KANBAN-DONE N-12
