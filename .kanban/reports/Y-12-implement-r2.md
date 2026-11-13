# Y-12 implement r2 (rework round 2)

Commits: `6799b3e` (fixes), `2debb7c` (tests), on top of r1.

## Architecture findings
- Session password bypass: `src/ui/app/transfer.rs` `store_imported_passwords` removes `session_passwords[id]` for every profile whose password is written. An erased password already clears it through `erase_password`. A typed password no longer beats the imported one.
- Stale entry under a new id: `src/store/transfer.rs` `apply`:
  - A new or keep-both profile without a password in the file → `PasswordChange::Erase`, the same rule as the save flow.
  - An `Auth::None` profile → `Erase`.
  - `Keep` happens only for a replace that reaches the same server (kind, auth, host, port, user).
- Raw `db_settings` SQL moved to `src/store/settings.rs`: `Store::confirm_writes_of(profile_id)` and `Store::clear_confirm_writes(profile_id)`, both `pub(crate)`.
- Per-frame allocation: `src/ui/conn_tree.rs` collects the folder ids only inside the `Export…` click.
- `architecture.md` has no entry for Y-12. That is for the overseer: add `store/transfer.rs`, `ui/transfer.rs`, `vault::seal`/`unseal` and `TreeAction::Export(Vec<i64>)` to the tree.

## Code-guidelines points (accepted review; the cheap ones taken)
- No vault write when there is nothing to write.
- `same_name` no longer clones the whole profile.
- `free_name` is an explicit loop, with no dead `unwrap_or_default`.
- The export password is moved out of the dialog with `mem::replace`, and the repeat is cleared, so no copy is made.
- `hex` and `exported_text` no longer allocate per byte or format twice.

## Test-coverage findings
1. Keep both, plain `(2)`: `store::transfer::tests::skip_keeps_replace_overwrites_and_keep_both_adds_a_numbered_copy` imports twice into a store holding `orders`, and expects `orders (2)` then `orders (3)`.
2. Failed unseal changes nothing: `ui::app::tests::transfer::a_wrong_export_password_imports_nothing` runs `Unseal(wrong)` then `Import`, and asserts no preview and the store unchanged.
3. Erase/Keep wiring at app level: `a_replace_erases_a_password_of_another_server_and_overrides_a_typed_one` is a kittest that picks "replace" in the preview combo.
   - A host change erases the stored keychain password.
   - A sealed password replaces the stored one and clears the typed session password.
4. Vault write in CI: `importing_a_file_with_passwords_into_a_locked_vault_unlocks_it_once_and_writes_them` is not ignored. It goes through File → Import profiles…, the export password, Import and Unlock. A profile saved beforehand makes the new id differ from the file index.
   - Live, connect only: `an_imported_vault_password_connects_to_the_live_server_without_a_prompt` (`#[ignore]`). It reuses the same import helper.
5. `an_import_starts_by_skipping_existing_names_and_adding_new_ones` (`Choice::default_for`).
6. All or none: `an_import_that_fails_on_one_profile_saves_none_of_them`. A temp trigger refuses the second profile, and no row remains.
7. Locked-vault export: `an_export_with_passwords_from_a_locked_vault_unlocks_it_first`. It asserts `AfterUnlock::Export`, that nothing is written before the unlock, and that the file opens to the vault password.

Also: `a_profile_without_a_password_keeps_a_stored_one_only_when_replaced_on_the_same_server` now covers the keep-both → `Erase` rule.

## AC → test
- Round trip: `store::transfer::tests::export_then_import_into_an_empty_store_gives_every_field_back`
- No plain password / wrong export password: `a_file_holds_no_plain_password_and_only_the_export_password_opens_the_sealed_ones`
- Tampered seal: `a_changed_seal_or_a_changed_profile_opens_no_password`, plus `ui::app::tests::transfer::a_wrong_export_password_imports_nothing`
- Skip / replace / keep both: `skip_keeps_replace_overwrites_and_keep_both_adds_a_numbered_copy`
- Read-only: `a_read_only_profile_imports_read_only_also_over_a_writable_one`
- Export dialog kittest: `ui::app::tests::transfer::the_export_dialog_with_passwords_asks_the_export_password_twice_and_refuses_a_mismatch`
- Vault import kittest (live SQL):
  - `importing_a_file_with_passwords_into_a_locked_vault_unlocks_it_once_and_writes_them` (CI)
  - `an_imported_vault_password_connects_to_the_live_server_without_a_prompt` (live, run with `--lib … --ignored`)

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (lib: 1568 passed, 6 ignored; all other targets ok).
- Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --lib app::tests::transfer -- --ignored --test-threads=1` → 1 passed.

## Open
- The seal's associated data is the re-serialised `profiles` JSON. If one build has serde_json `preserve_order` and the other does not, a file passed between them would read as a wrong password. Same build on both PCs: no issue. `cargo tree` shows `preserve_order` is not enabled.
- The preview offers no skip for a `new` profile.

KANBAN-DONE Y-12
