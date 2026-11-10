# N-12 — implement report (round 2)

Rework of the test-coverage findings. Only `src/store/secrets.rs` touched (+57 / -13).

## Changes

- **Error mapping moved into two pure functions** over the keyring result, so it is testable without a
  keychain:
  - `fn found(read: keyring::Result<String>) -> Result<Option<String>, SecretError>`
    — `Ok(p)` → `Some(p)`, `Err(NoEntry)` → `None`, any other error → `SecretError`.
  - `fn gone(deleted: keyring::Result<()>) -> Result<(), SecretError>`
    — `Ok(()) | Err(NoEntry)` → `Ok(())` (also lands the code-guidelines nit: one arm, "gone either way"),
    any other error → `SecretError`.
  - `password` / `delete_password` are now `found(entry(..)?.get_password())` /
    `gone(entry(..)?.delete_credential())`. Public surface unchanged.
- **Two new plain (not ignored) tests**, run by every `cargo test`, CI and Linux without a Secret Service:
  - `a_keychain_failure_that_is_not_a_missing_entry_keeps_its_text` — `found(Err(NoStorageAccess(…)))`
    and `gone(Err(Invalid(…)))` must give `Err` whose `to_string()` is exactly
    `keychain: <keyring error to_string()>`. Kills `Err(_) => Ok(None)` / `Err(_) => Ok(())`.
  - `a_missing_entry_reads_as_no_password_and_deletes_as_ok` — `Err(NoEntry)` → `Ok(None)` and `Ok(())`.
- **Ignored round trip now pins the names** (test-coverage finding 1): after `set_password`, it reads the
  item back through a raw `keyring::Entry::new("mssql-ui", "profile--1")` and asserts `"secret"` — literals,
  not `SERVICE`/`format!`, so renaming the service or the account breaks the test instead of orphaning
  every stored password. Still set → get → delete → get `None`, plus a second delete of a missing entry.
  Throwaway id `-1` (never a profile rowid), password `secret`, no hostname.

No public items beyond the architecture signatures, no `#[allow(..)]`, no `unwrap()`/`expect()` outside
tests, no dependency or `Cargo.toml` change.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green:
- `cargo fmt` — applied (wrapped two long lines); `cargo fmt --check` afterwards is clean.
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings.
- `cargo test -q` — lib: `166 passed; 0 failed; 3 ignored` (the two new tests pass, the keychain test is
  still the only ignored one here); `tests/live.rs`: `18 ignored`; `bench_ingest`: `2 passed`.

## Commit

`b8085d2 N-12: review round 1: error mapping in pure functions with unit tests, round trip pins service and account`
on this worktree's branch, not pushed.

## Open

- The ignored keychain round trip was not run here (it writes to this machine's Keychain); the overseer
  runs it and may see a Keychain access prompt. It is the only test that pins `SERVICE`/account against
  the real store.
- I did not get to prove the new tests bite by mutation: the local arbiter denied the command that
  temporarily weakened the `NoEntry`/error arms in `secrets.rs` (blocked before it ran; file untouched,
  verified green afterwards). The two new tests assert the exact error text, so a broadened
  `Err(_) => Ok(..)` arm fails them by construction.

KANBAN-DONE N-12
