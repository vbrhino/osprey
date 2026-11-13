# Y-02 review — architecture (round 1)

Scope: `git diff build...HEAD` (2c296da, 13f1b81). Verify log green (fmt, clippy, 1494 unit tests).

## Findings

- `src/ui/app/paused.rs:241` — the row-count connection of a paused run still reads `(self.keychain.password)(id)` directly, bypassing `App::read_password`. With `secret_store = vault` the OS keychain holds nothing (moved out on switch), so the count connects with an empty password, or reads a stale keychain password the user no longer uses. The brief requires the app code to be unaware of the store behind the seam; this is the one caller left on the old path. Fix: read via the chosen store (vault unlocked → vault; locked → no count, as an error does today).
- `src/ui/app/passwords.rs:281-286` (`answer_unlock`), `:375-384` (`open_target_vault`, from `switch_store`/`answer_welcome`), `:331-334` (`answer_change_master`) — Argon2id at m=64 MiB, t=3 runs inside `update()` on the UI thread: unlock, create, switch to vault, and change master (two derivations back to back). That freezes the window for roughly 0.3–1 s per derivation, longer on the WSL laptops this card targets. It breaks the rule that the UI never blocks. Fix: derive (and seal/write) on a worker thread and send the `Result<Vault, VaultError>` back over `std::sync::mpsc`. The modal shows "Unlocking…" and polls with `try_recv`, as the count and DB threads already do.
- `.kanban/architecture.md:16,28,1193` (overseer, not the implementer) — the design does not describe Y-02. Line 28 still lists "a master-password vault" as out of scope. No signatures cover the new public items: `pub mod store::vault`, `SecretStore`, `Store::secret_store`/`set_secret_store`, `Settings::secret_store`, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`. The card log says "interface fixed in architecture.md", but no such interface is there. Add the section so later cards build on the real design.
- `src/store/mod.rs:11` — `pub mod vault` exports a module whose items are all `pub(crate)`. Use `pub(crate) mod vault`, as `ui/mod.rs` does for `unlock`/`welcome`.
- `src/ui/app/passwords.rs:57-66, 199-207, 240-245` — the store choice lives in three places: `Secrets::store` (forced to `Os` when unchosen), `Settings::secret_store` (`Option`), and the DB row. Because of that, `welcome_if_unchosen` and `answer_welcome` query the DB again to learn whether a choice was made. Making `Secrets::store` an `Option<SecretStore>` gives one source of truth and drops those re-reads. Not blocking.

VERDICT: rework
KANBAN-DONE Y-02
