# A-07 implement r1

## Changed
- `src/store/db.rs`: migration 4 recreates `profiles` with `INTEGER PRIMARY KEY AUTOINCREMENT` (ids and data copied; deleted ids never reused). New test `a_version_three_file_keeps_profile_ids_and_never_hands_out_a_deleted_id_again`; version asserts 3 -> 4.
- `src/ui/app/connection.rs`: `save` of a new profile (id None) without a password deletes any keychain entry under its account.
- `src/ui/app/tests/connection.rs`: test `a_new_profile_without_a_password_does_not_inherit_a_stale_keychain_entry`.

## Deviation
Card scope says UUID account; architecture.md binds `Keychain`/`secrets` signatures to `i64` and Cargo.toml may not change (no uuid crate). AUTOINCREMENT gives the same stable identity: account stays `profile-<id>`, so existing entries stay reachable with no keychain migration.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1299 passed).

KANBAN-DONE A-07
