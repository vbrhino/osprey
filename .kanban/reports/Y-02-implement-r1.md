# Y-02 implement r1

## Changed
- `Cargo.toml`/`Cargo.lock`: `argon2 =0.6.0` (no defaults; `alloc`, `zeroize`), `chacha20poly1305 =0.11.0` (no defaults; `alloc`, `getrandom`, `zeroize`; XChaCha is in the base crate), `zeroize =1.9.1`. Randomness via `aead`'s `Generate` (getrandom 0.4 it already pulls); no separate `getrandom` dep.
- `src/store/vault.rs` (new): `OSV1` file = magic, Argon2id m/t/p (LE u32), 16-byte salt, 24-byte nonce, XChaCha20-Poly1305 seal of JSON `account -> password`, header as AAD. Fresh nonce per write; atomic write (temp file `vault.osv.tmp`, `create_new`, 0600 on unix, fsync, rename; temp removed on failure). Key in `Zeroizing<[u8;32]>`, master password never kept. AEAD failure = `wrong master password`. Header cost bounded (≤1 GiB, ≤16 passes/lanes) so a tampered file cannot ask for unbounded memory. Hand-written `Debug` on `Vault`/`Entries` (no key, no password). Change master = new salt, re-seal.
- `src/store/settings.rs`: `SecretStore { Os, Vault, Session }`, `Store::secret_store()` / `set_secret_store()` (`app_settings.secret_store`).
- `src/store/db.rs`: `Store::dir()` (pub(crate)): the vault sits next to the store file → `<data dir>/vault.osv` in the app, a temp dir in UAT, none for an in-memory store.
- `src/store/secrets.rs`: `os_status()` (wraps `keyring::Entry::store_status()`), `profile_account()`.
- `src/ui/welcome.rs` (new): password storage dialog: probe result, one line per option, preselects current / `os` when the probe is Ok / else `vault`; vault asks a new master twice (≥8 chars) or the existing vault's master once. Not cancellable on first start.
- `src/ui/unlock.rs` (new): unlock modal (create mode when no vault file), "Forgot? Reset vault" with confirm; change-master modal.
- `src/ui/app/passwords.rs` (new): `Secrets` state on `App`; `read_password` / `write_password` / `erase_password` dispatch to the chosen store; welcome on first start (store file without `secret_store`, also for existing users); unlock with pending action (connect, save, switch) and deletes queued until unlock; `switch_store`: read all → write all (vault = one atomic write; keychain one by one, rolled back on failure) → store the choice → delete old. Failure names the profile and leaves the old store and choice untouched.
- `src/ui/app/connection.rs`: connect/save/delete go through the dispatch; `Lookup::Locked` opens the unlock modal, Cancel stops the connect.
- `src/ui/password_prompt.rs`: prompt takes its note (`NO_KEYCHAIN`, `SESSION_ONLY`, vault "not in the vault").
- `src/ui/settings.rs`: "Passwords: <store>" + `Password storage` button; `Change master password` when the vault is the store. `SettingsAction::{PasswordStorage, ChangeMasterPassword}`.
- `src/ui/app.rs`, `src/ui/app/ai.rs`, `src/ui/mod.rs`: wiring.
- Tests: `src/store/vault.rs` (A/B master + file unchanged; fresh nonce + no plaintext; read-only dir keeps old vault and leaves no temp; 0600; change master; unbounded cost refused; Debug), `src/store/settings.rs` (choice persists), `src/ui/unlock.rs` (Debug of dialogs), `src/ui/app/tests/passwords.rs` (kittest welcome with failing probe → vault preselected, then Continue creates vault and stores choice; kittest locked vault → unlock modal, Cancel connects nothing; right master resumes connect, wrong keeps asking; os→vault moves and deletes; unwritable vault leaves keychain and choice; refused keychain write rolls back and keeps vault). `tests/uat/support.rs` seeds `secret_store = os`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → fmt clean, clippy clean, lib 1494 passed / 5 ignored, all other targets ok. Live/UAT suites not run (ignored, need servers).

## Left open
- Brief contradictions resolved: Constraints allow the four crates in `Cargo.toml`, Standards say "no new dependency" → followed Constraints. `architecture.md` has no Y-02 signatures and still lists the vault as rejected / "never falls back to a file"; not edited (overseer's call).
- New `pub` items (beyond architecture): `store::settings::SecretStore` (+`ALL`, `label`, `parse`), `Store::secret_store`, `Store::set_secret_store` (pub because UAT seeds it), `Settings::secret_store` field, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`, `pub mod store::vault` (its items are `pub(crate)`). Everything else is `pub(crate)`/private.
- `Keychain` keeps its fixed shape and stays the OS backend seam; fn pointers cannot hold a vault key, so the store choice and vault live in `App` (`passwords.rs`) behind one dispatch. The OS probe is a private `App` field (default `os_status`), called only when the welcome opens.
- An in-memory store (tests, `with_env` with `open_in_memory`) shows no welcome and has no vault: it cannot keep the choice.
- Leaving the vault leaves an empty vault file behind; a later switch back opens it with its master password.
- A password the vault lacks prompts for the session (note says so) instead of connecting with an empty password.
- Argon2 (64 MiB, t=3) runs on the UI thread once per session at unlock/create.

KANBAN-DONE Y-02
