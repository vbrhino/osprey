# Y-12 review — architecture (r2)

Scope: `git diff build...HEAD`, focus on `7dfc88f..HEAD` (`6799b3e`, `2debb7c`). `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `Cargo.toml`, `Cargo.lock`, `lib.rs` untouched.

## r1 findings
- Session password bypass — fixed: `src/ui/app/transfer.rs` `store_imported_passwords` drops `session_passwords[id]` on `Write`; `Erase` clears it via `erase_password`.
- Stale entry under a new id — fixed: `src/store/transfer.rs` `apply` gives new / keep-both / `Auth::None` profiles without a file password `Erase`; `Keep` only on replace to the same server. Matches the save flow in `connection.rs`.
- Raw `db_settings` SQL — fixed: `Store::confirm_writes_of` / `clear_confirm_writes` (`pub(crate)`) in `src/store/settings.rs`, owner of the table.
- Per-frame allocation in `conn_tree.rs` — fixed: ids collected inside the click.
- `architecture.md` has no Y-12 entry — still open; overseer task (add `store/transfer.rs`, `ui/transfer.rs`, `vault::seal`/`unseal`, `TreeAction::Export(Vec<i64>)`), not an implementer defect.

## Findings
None new. Threading unchanged (Argon2 on short-lived threads, `std::sync::mpsc`, `try_recv` per frame; store/keychain/vault writes on the UI thread on user action only). No new abstractions.

VERDICT: accept

KANBAN-DONE Y-12
