# Y-02 — Credential store choice and encrypted vault

You implement card Y-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
On WSL (and any Linux without a Secret Service) the OS keychain is unavailable: saving a password says
"keychain: no default store has been set" and every connect prompts. The owner wants passwords stored safely,
encrypted, impossible to leak, on every platform. Add a choice of credential store, made once in a welcome
dialog, and an encrypted Osprey vault for systems without a usable OS keychain.

## Constraints
- Setting `secret_store` in `app_settings`: `os` | `vault` | `session`.
  - `os`: today's behaviour (keyring, service `osprey`, legacy lazy migration kept).
  - `vault`: file `<data dir>/vault.osv`, written atomically (temp file + rename, mode 0600 on unix).
    Format: magic `OSV1`, Argon2id params (m=64 MiB, t=3, p=1) and 16-byte salt in the header, then one
    XChaCha20-Poly1305 sealed blob (24-byte random nonce, header as associated data) holding a JSON map
    account -> password. New nonce on every write. Key derived once per app session from the master
    password, kept in memory in a `zeroize`-on-drop wrapper; the master password itself is never kept.
    Wrong master password = AEAD failure = "wrong master password", nothing else revealed.
  - `session`: passwords live in memory for the app session only (today's prompt fallback).
- New dependencies allowed (edit `Cargo.toml` for these only, exact `=` pins, latest stable):
  `argon2`, `chacha20poly1305` (feature for XChaCha), `zeroize`, `getrandom` if needed.
- Welcome dialog on first start (no `secret_store` setting yet), also reachable from Settings ->
  "Password storage". It probes the OS keychain (`keyring::Entry::store_status()`), shows what is
  available, preselects `os` when the probe is Ok and `vault` otherwise, and explains each option in one
  line. Choosing `vault` asks for a new master password twice (min. 8 chars). The existing store gets the
  setting; existing users with saved profiles also see the dialog once, with `os` preselected if it works.
- Unlock: the first time a password is needed in a session with `vault`, a modal asks the master password
  (with "Forgot? Reset vault" that deletes the vault file after a confirm and says profiles will ask their
  passwords again). Cancel = the connect stops, as Esc on the password prompt does today.
- Switching store in Settings moves every saved password from the old store to the new one (read all
  profile accounts, write them, delete the old ones after all writes succeed); a failure leaves the old
  store as it was and says which profile failed.
- The `Keychain` fn-pointer struct in `src/ui/app.rs` becomes the seam for the chosen store; keep the app
  code calling it unaware of which store is behind it, except the unlock and welcome dialogs.
- Settings shows "Change master password" for the vault (re-encrypt with a new salt).

## Boundaries
Credential storage, its dialogs, settings, tests. No change to how profiles or connections work beyond
asking the chosen store. Never log or print a password or the derived key.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] test: a vault written with master password A opens with A and returns every password; with B it fails with 'wrong master password' and leaves the file unchanged
- [ ] test: two writes of the same map produce different ciphertexts (fresh nonce) and the file never holds a password in plain text (grep the bytes)
- [ ] test: a write that fails halfway (temp dir made read-only before rename) leaves the previous vault readable
- [ ] test: switching os -> vault moves every profile password and deletes them from the old store only after all writes succeed; a failing write leaves the old store complete
- [ ] kittest: first start without `secret_store` shows the welcome dialog; with the OS probe failing, `vault` is preselected
- [ ] kittest: connecting a password profile with `vault` and a locked vault shows the unlock modal; Cancel stops the connect
- [ ] no password, master password or key appears in any `Debug` output (test the Debug of the vault and settings types)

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

### architecture
# Y-02 review — architecture (round 1)

Scope: `git diff build...HEAD` (2c296da, 13f1b81). Verify log green (fmt, clippy, 1494 unit tests).

## Findings

- `src/ui/app/paused.rs:241` — the row-count connection of a paused run still reads `(self.keychain.password)(id)` directly, bypassing `App::read_password`. With `secret_store = vault` the OS keychain holds nothing (moved out on switch), so the count connects with an empty password, or reads a stale keychain password the user no longer uses. The brief requires the app code to be unaware of the store behind the seam; this is the one caller left on the old path. Fix: read via the chosen store (vault unlocked → vault; locked → no count, as an error does today).
- `src/ui/app/passwords.rs:281-286` (`answer_unlock`), `:375-384` (`open_target_vault`, from `switch_store`/`answer_welcome`), `:331-334` (`answer_change_master`) — Argon2id at m=64 MiB, t=3 runs inside `update()` on the UI thread: unlock, create, switch to vault, and change master (two derivations back to back). That freezes the window for roughly 0.3–1 s per derivation, longer on the WSL laptops this card targets. It breaks the rule that the UI never blocks. Fix: derive (and seal/write) on a worker thread and send the `Result<Vault, VaultError>` back over `std::sync::mpsc`. The modal shows "Unlocking…" and polls with `try_recv`, as the count and DB threads already do.
- `.kanban/architecture.md:16,28,1193` (overseer, not the implementer) — the design does not describe Y-02. Line 28 still lists "a master-password vault" as out of scope. No signatures cover the new public items: `pub mod store::vault`, `SecretStore`, `Store::secret_store`/`set_secret_store`, `Settings::secret_store`, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`. The card log says "interface fixed in architecture.md", but no such interface is there. Add the section so later cards build on the real design.
- `src/store/mod.rs:11` — `pub mod vault` exports a module whose items are all `pub(crate)`. Use `pub(crate) mod vault`, as `ui/mod.rs` does for `unlock`/`welcome`.
- `src/ui/app/passwords.rs:57-66, 199-207, 240-245` — the store choice lives in three places: `Secrets::store` (forced to `Os` when unchosen), `Settings::secret_store` (`Option`), and the DB row. Because of that, `welcome_if_unchosen` and `answer_welcome` query the DB again to learn whether a choice was made. Making `Secrets::store` an `Option<SecretStore>` gives one source of truth and drops those re-reads. Not blocking.




### test-coverage
# Y-02 review — test-coverage, round 1

Scope: `git diff build...HEAD` (2c296da, 13f1b81). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (1494 + suites).

AC 1–3 (vault master A/B, fresh nonce + no plaintext, torn write) and AC 6 (locked vault → unlock modal, Cancel stops) have tests that fail on the bug they name. Gaps:

## Findings

1. `src/ui/unlock.rs:276` — Debug AC: `Welcome::new(...)` is built with an empty `master`/`repeat`, so a derived `Debug` on `Welcome` (which holds the typed master password, `welcome.rs:50-51`) would still pass the test. Type `master-secret` into `welcome.master`/`welcome.repeat` before formatting. This is the one dialog that takes a new master password on first start.

2. `src/ui/app/tests/passwords.rs:49` — kittest AC "first start shows the welcome dialog": the test builds the app with `App::with_worker` and calls `welcome_if_unchosen()` itself. The only production call is `App::start` (`src/ui/app.rs:410`). Delete that line and every test stays green, so the first-start dialog is never shown. Build through `App::with_env`, or a test seam that runs `start`. Add a negative case: a store with `secret_store` set, or an in-memory store (`Store::dir` is None), shows no dialog.

3. `src/ui/app/passwords.rs:256` — first start for an existing user (`secret_store` unset, keychain works, profiles saved) treats the keychain as `from` and moves its passwords. This is the upgrade path. Untested: if `from` ends up `None`, those users silently lose every saved password when they pick vault or session. Test: OS probe OK, `seed_password`, `answer_welcome(Choose(Vault, master))`, then check the password is in the vault and gone from the keychain.

4. `src/ui/app/passwords.rs:174-183, 315-326` — `erase_on_unlock` has no test. A profile deleted or switched to `Auth::None` while the vault is locked should lose its vault entry on unlock. If the queue is dropped or never drained, the password of a deleted profile stays in the vault forever. Test: locked vault holding `profile_account(id)`, `erase_password(id)`, `answer_unlock(Unlock(master))`, then check the entry is gone.

5. `src/ui/app/passwords.rs:160-163, 333-337` — no test covers saving a password while the vault is locked (`AfterUnlock::Save`). If the deferred write is lost, the profile form reports success (`Ok(())`) but the password is not stored. Test: save a password profile with a locked vault, unlock, then check `vault.password(..)`.

6. `src/ui/app/passwords.rs:281-294` — "reset" is a scope item with no test at any level. A reset that leaves `secrets.vault` populated, or leaves `erase_on_unlock` set, writes to a deleted file or erases the wrong entries in the next vault. One that does not switch the modal to create mode asks for a master password that no longer exists. Test: `answer_unlock(Reset)` → file gone, `secrets.vault` None, `unlock` in create mode, `VAULT_RESET` shown.

7. `src/ui/app/passwords.rs:347-371` — "change master password" is tested only at `Vault::change_master`. `answer_change_master` is untested: a wrong current password should keep the modal open with the error, and a right one should replace `secrets.vault` with the re-keyed vault. If the old `Vault` stays in memory after the change, the next write uses the old salt/key and the new master password no longer opens the file. Assert `Vault::unlock(path, new)` still works after a following `write_password`.

8. `src/ui/app/passwords.rs:128-131, 156-159, 442, 498-503` — the `session` store has no test at all: no read path (prompt with `SESSION_ONLY`), no write into `session_passwords`, no switch to or from it. It is one of the three AC'd settings values. Minimum: switching `os → session` keeps nothing in the keychain only after the session map holds every password, and `read_password` under `Session` asks.

9. `src/ui/app/passwords.rs:257-260, 338-341` — leaving a locked vault (`vault → os` from the welcome dialog) goes through `ask_unlock(Switch)` and then `switch_store` after unlock. Untested: if the switch is dropped after unlock, the store choice is lost; if it runs before unlock, `collect` fails with "the vault is locked".

10. `src/store/settings.rs:112` / `src/store/vault.rs:116-117` — minor edge cases: an unknown stored `secret_store` text reads as None, and passes/lanes of 0 or above 16 are `NotAVault`. Neither is tested; only the memory bound is. Cheap one-line additions to the existing tests.



