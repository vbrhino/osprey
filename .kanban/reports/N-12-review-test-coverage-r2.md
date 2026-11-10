# N-12 review — test-coverage, round 2

Scope: b8085d2 against the round 1 findings. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green: the 2 new `secrets` unit tests pass and the keychain test is still ignored. I did not run the ignored test; the overseer does.

## Round 1 findings

- Service/account not pinned: **fixed**. `src/store/secrets.rs:106-107` reads the item back through the literal names `keyring::Entry::new("mssql-ui", "profile--1")`. Renaming `SERVICE` or changing the `profile-{id}` format now fails the ignored round trip.
- Other keyring errors not tested: **fixed**. The two matches are now the pure functions `found` (`:24`) and `gone` (`:33`).
  - `:67` covers a non-missing error on both paths, `NoStorageAccess` and `Invalid`. Each case asserts `Err` with the text `keychain: <original text>`, so swallowing the error with `Err(_) => Ok(None)` / `Ok(())`, or dropping its text, now fails.
  - `:84` covers `NoEntry` → `Ok(None)` / `Ok(())`.
  - Both tests run without a keychain.
  - The wiring of `password` and `delete_password` (`:48-55`) is still covered by the ignored round trip.

## New defects from the fix

None.

VERDICT: accept
KANBAN-DONE N-12
