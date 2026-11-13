# Y-02 review — architecture (round 2)

Scope: `git diff build...HEAD`, with the focus on `7a48186` (fixes for round 1).

## Round-1 findings
- `paused.rs:242` count via `read_password` — fixed. A locked vault or a store that asks → no count.
- Argon2id off the UI thread — fixed. `App::derive` runs it on its own thread, sends over `std::sync::mpsc` and repaints when done. `poll_vault_job` uses `try_recv` (`passwords.rs:290-340`). It covers unlock/create, the switch into a vault and the master-password change. While a job runs, the dialogs disable their buttons and ignore Esc, so a second job cannot start. This matches the thread pattern of `aggregate.rs`, `export.rs` and `sort.rs`.
- `pub(crate) mod vault` — fixed.
- One source of truth for the choice — fixed. `Secrets::store: Option<SecretStore>` feeds `Settings::secret_store`. `welcome_if_unchosen` and `answer_welcome` no longer read the DB again.

## Findings
- `.kanban/architecture.md:16,28` (overseer, not the implementer) — still open from round 1. There is no Y-02 section, and line 28 still lists the vault as out of scope. The new `pub` items are not in the design: `SecretStore`, `Store::secret_store`/`set_secret_store`, `Settings::secret_store`, `SettingsAction::{PasswordStorage, ChangeMasterPassword}`. Add them at merge. Not a defect in the card's code.

VERDICT: accept
KANBAN-DONE Y-02
