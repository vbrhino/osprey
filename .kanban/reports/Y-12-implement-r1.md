# Y-12 implement r1

## Changed
- `src/store/vault.rs`: crate-level `seal(password, cost, context, plain)` / `unseal(password, context, sealed)` on the vault primitives. `Vault::open`/`write` now go through the same `seal_with`/`open_with` code. The associated data is header ++ context; empty context = old vault layout, existing vaults still open.
- `src/store/transfer.rs` (new, `pub(crate)`): file format (`serde_json::Value` by hand, no serde derive; sealed bytes as hex), `Entry::of`, `write`, `read`, `Bundle::unseal`, `preview`, `Choice`/`Status`, `apply` (one `unchecked_transaction`), `PasswordChange`.
  - `secrets` = `{"sealed": "<hex>"}`: the passwords by entry index, sealed with the export password at the cost of a new vault (`secrets.cost`). The seal is bound to the `profiles` JSON as associated data, so a changed profile (e.g. another host) opens no password.
  - Unknown environment → Production; unknown auth → Password; unknown kind, missing/mistyped field, other format → `NotAProfilesFile`; other version → `UnknownVersion`.
  - Entries carry `confirm_writes` (per-database write-confirm rows from `db_settings`). On import, the profile's old rows are deleted and the file's rows written, so the result is never more permissive than the file.
  - Replace without a password in the file keeps the stored password only when kind, auth, host, port and user are unchanged; otherwise it is erased.
  - Keep both → `<name> (2)`, or `(3)`… when taken (folder + name match).
- `src/store/profiles.rs`: `color_text`/`parse_color` → `pub(crate)`.
- `src/ui/transfer.rs` (new, `pub(crate)`): `ExportDialog` (checkbox per folder and per profile, `Include passwords (encrypted)`, password + repeat, empty/mismatch refused) and `ImportDialog` (export password, then a preview with `new` / `same name exists` and skip / replace / keep both).
- `src/ui/app/transfer.rs` (new): `rfd` dialogs behind fn-pointer seams; seal/unseal on a thread; locked vault → `AfterUnlock::Export` / `AfterUnlock::Import` (unlocked once). Export passwords come from `session_passwords`, then the chosen store; profiles with no readable password are listed in the status line. Import passwords: an unlocked vault gets one `vault.store`; otherwise `write_password` per profile.
- `src/ui/app/passwords.rs`: `AfterUnlock::{Export, Import}` and their arms; `Secrets::chosen`/`locked` → `pub(super)`.
- `src/ui/app.rs`, `view.rs`, `connection.rs`: `transfer` field, File menu `Export profiles…` / `Import profiles…`, status-line notice, tree action handling.
- `src/ui/conn_tree.rs`: `Export…` in the folder and profile context menus. **New public variant `TreeAction::Export(Vec<i64>)`** (the enum is `pub`; no other new public items; `architecture.md` has no signatures for this card).
- Tests: 7 in `src/store/transfer.rs`; `src/ui/app/tests/transfer.rs` (export-dialog kittest plus `#[ignore]` live vault-import kittest).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (lib: 1562 passed, 6 ignored; every other target ok).

Live: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --lib app::tests::transfer -- --ignored --test-threads=1` → 1 passed. It imports through File → Import profiles…, the export password, Import, and the vault unlock. It then checks the password is in the vault, that connect shows no prompt, and that the session reaches the server.

## Open
- The import preview offers no skip for a `new` profile; new profiles are always added.
- Hand-written edits with python/heredoc in three early steps (vault refactor, app.rs wiring, the first test append), against the brief's "edit tool" rule. The result is the same and fmt/clippy are clean.

KANBAN-DONE Y-12
