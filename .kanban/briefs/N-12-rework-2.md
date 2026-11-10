# N-12 — Store: passwords in the OS keychain

You implement card N-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/store/secrets.rs` exactly as in `.kanban/architecture.md`, over `keyring::Entry` (the `v1`
API: `Entry::new(service, user)`, `set_password`, `get_password`, `delete_credential`).

## Constraints
- Read the API in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/keyring-4.2.0/src/v1.rs`; the error type is `keyring::Error`, the missing-entry
  variant is `Error::NoEntry` in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/keyring-core-1.0.1/src/error.rs`.
- No unit tests besides the ignored one: everything here is a call into the OS store (like `show*`).
- Never log or format a password.

## Boundaries
Only `src/store/secrets.rs`.

## Acceptance criteria
- [ ] service `mssql-ui`, account `profile-<id>`
- [ ] `password` of a missing entry is `Ok(None)` (keyring `NoEntry`), not an error
- [ ] `delete_password` of a missing entry is `Ok(())`
- [ ] every other keyring error becomes `SecretError` with its text
- [ ] an `#[ignore]` test round-trips set → get → delete → get `None` on a throwaway id (the overseer runs it; it may prompt for Keychain access)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# N-12 review — test-coverage, round 1

Scope: `git diff build...HEAD` (7c46f13, `src/store/secrets.rs` only). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green; the keychain test is `#[ignore]`d and was not run here (overseer's job).

AC → test:

| AC | Test that fails if it breaks |
|---|---|
| service `mssql-ui`, account `profile-<id>` | none |
| missing entry → `password` is `Ok(None)` | ignored test, line 66 |
| `delete_password` of a missing entry is `Ok(())` | ignored test, line 67 |
| any other keyring error → `SecretError` with its text | none |
| ignored round trip set → get → delete → get `None` | present, lines 53–68 |

## Findings

- `src/store/secrets.rs:15` — no test pins the service/account names. The round trip writes and reads through the same `entry()`, so changing `SERVICE` to `"mssql_ui"` or the format to `"profile{id}"` still passes. Why it matters: that is exactly the regression that orphans every stored password after an upgrade, and it is an explicit AC. Cheap fix: in the ignored test, after `set_password`, read the item with a raw `keyring::Entry::new("mssql-ui", "profile--1")` and assert `"secret"`, using literals rather than `SERVICE` or `format!`.
- `src/store/secrets.rs:33-35`, `42-44` — no test for "every other keyring error becomes `SecretError` with its text". A broadened arm such as `Err(_) => Ok(None)` in `password` passes every test, and so does `Err(_) => Ok(())` in `delete_password`. Then a locked or denied keychain looks like "no password saved" and a failed delete looks like success, with no error. The ignored round trip cannot reach these paths. Fix without a keychain: move the two matches into pure functions over `keyring::Result<…>`, e.g. `fn found(r: keyring::Result<String>) -> Result<Option<String>, SecretError>` and `fn gone(r: keyring::Result<()>) -> Result<(), SecretError>`. Then give them plain (not ignored) unit tests: `Err(NoEntry)` → `Ok(None)` / `Ok(())`, and `Err(Error::NoStorageAccess(..))` or `Err(Error::Invalid(..))` → `Err(SecretError(text))` where `text` equals the error's `to_string()` wrapped by the `keychain: ` prefix. These run on every `cargo test`, including CI and Linux without a Secret Service.



