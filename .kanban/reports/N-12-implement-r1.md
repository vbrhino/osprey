# N-12 — implement report (round 1)

## Changed

- `src/store/secrets.rs` (only file touched, 68 lines added to the stub)
  - `const SERVICE: &str = "mssql-ui"` — service for every entry.
  - `SecretError(pub String)` with `#[error("keychain: {0}")]` — exactly the architecture signature.
  - private `entry(profile_id) -> Result<Entry, SecretError>` — `keyring::Entry::new(SERVICE, "profile-<id>")`.
  - private `keychain_error(keyring::Error) -> SecretError` — carries the platform text.
  - `set_password`, `password` (`Err(NoEntry)` → `Ok(None)`), `delete_password` (`Err(NoEntry)` → `Ok(())`);
    every other `keyring::Error` becomes `SecretError(error.to_string())`.
  - one `#[ignore]` test: set → get → delete → get `None` → delete again, on throwaway id `-1`
    (negative, so never a profile rowid). Password value `secret`, no hostname in code or tests.
  - No password is ever formatted: only `keyring::Error`'s own `Display` text reaches `SecretError`.

No public items beyond the architecture signatures; no new dependency; no `#[allow(..)]`; no
`unwrap()`/`expect()` outside the test module.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green:
- `cargo fmt` — no changes needed after the write.
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings.
- `cargo test -q` — lib: `164 passed; 0 failed; 3 ignored`; `tests/live.rs`: `18 ignored`;
  example `bench_ingest`: `2 passed`. Total 0 failed.

The ignored keychain test was NOT run (it writes to this machine's Keychain; left for the overseer,
which may see a Keychain access prompt).

## Commit

`7c46f13 N-12: store: passwords in the OS keychain` on branch of this worktree (not pushed).

## Open

- Nothing left open in the file. The round-trip test's result on the real Keychain is the overseer's
  run to record.

KANBAN-DONE N-12
