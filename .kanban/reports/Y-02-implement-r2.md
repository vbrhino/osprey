# Y-02 implement r2 (review round 2)

Commit `7a48186` on top of r1 (`2c296da`, `13f1b81`).

## Architecture findings
- `src/ui/app/paused.rs`: the row-count connection reads through `App::read_password`; locked vault or a store that asks → no count.
- `src/ui/app/passwords.rs`: Argon2id runs on a thread of its own (`App::derive` → `VaultJob`, `std::sync::mpsc`, `request_repaint` on finish). `show_secret_dialogs` polls with `try_recv` (`poll_vault_job`). Covers unlock/create, the switch into a vault, and the change of the master password. While a job runs the dialogs show a spinner with "Deriving the vault key…", have no buttons, and ignore Esc. Vault writes (XChaCha seal of a small file) stay on the UI thread.
- `src/store/mod.rs`: `pub(crate) mod vault`.
- One source of truth: `Secrets::store: Option<SecretStore>` (None = unchosen, reads as the OS keychain). `welcome_if_unchosen` and `answer_welcome` no longer read the DB again. `Settings::secret_store` is set from it.
- `architecture.md` section: overseer's call, not touched.

## Test-coverage findings
1. Debug: `src/ui/welcome.rs` test types the master password twice into `Welcome` before formatting. The `src/ui/unlock.rs` test covers `Unlock` and `ChangeMaster`, with every field typed.
2. First start goes through `App::with_env`, so through `start`. The welcome opens on the first frame (`welcome_due`), so the probe is swappable. Negative test: a made choice, and a store in memory, show no dialog.
3. Upgrade path: probe OK, keychain password, `Choose(Vault)` → in the vault, gone from the keychain.
4. `erase_on_unlock`: a profile deleted while locked loses its entry at unlock; others stay.
5. Save while locked → stored after unlock.
6. Reset → file gone, `vault` None, queue cleared, modal in create mode, `VAULT_RESET` shown.
7. `answer_change_master`: a wrong current password keeps the modal open. The right one, then `write_password`, still opens with the new master.
8. Session: os → session holds the passwords in memory, the keychain is empty, and `read_password` asks with `SESSION_ONLY`.
9. Leaving a locked vault: unlock first (`AfterUnlock::Switch`), store unchanged until then; afterwards the password is in the keychain and gone from the vault.
10. An unknown stored `secret_store` text reads as None. Passes or lanes of 0 or 17 are `NotAVault`.

## Code-guidelines findings
- `secrets::account` is `pub(crate)`; the `profile_account` wrapper is gone.
- `Vault::store(&[(&str, &str)])`: borrows, so the clones and the manual zeroize loop in `put` are gone. `Vault::password` takes the entry out of the map instead of cloning it.
- `drop_moved(&self)`; the first error is kept without allocating for later ones.
- `read_password(&self)`.

## Files
`src/store/{mod,secrets,settings,vault}.rs`, `src/ui/{welcome,unlock}.rs`, `src/ui/app.rs`, `src/ui/app/{ai,paused,passwords}.rs`, `src/ui/app/tests/passwords.rs`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: fmt and clippy clean. lib: 1503 passed, 5 ignored. All other targets ok. Live and UAT suites not run (ignored, need servers).

## Left open
- `architecture.md` has no Y-02 section, and line 28 still rejects a vault. This is for the overseer. New `pub` items: `SecretStore` (+`ALL`/`label`/`parse`), `Store::secret_store`/`set_secret_store`, `Settings::secret_store`, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`. Everything else is `pub(crate)` or private.
- Brief conflict, unchanged from r1: Constraints allow the crypto crates in `Cargo.toml`, Standards say "no new dependency". I followed Constraints.
- Leaving the vault leaves an empty vault file; a later switch back opens it with its master password.

KANBAN-DONE Y-02
