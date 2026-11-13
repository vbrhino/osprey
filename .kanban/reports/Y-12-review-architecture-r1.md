# Y-12 review — architecture (r1)

Scope: `git diff build...HEAD` (4 commits, 14 files). `cargo fmt --check` clean; no change to `Cargo.toml`, `Cargo.lock`, `lib.rs`.

## Findings

- `src/ui/app/transfer.rs:363-399` (`store_imported_passwords`) — import writes passwords on a second path beside the profile-save flow (`src/ui/app/connection.rs:446-470`) and drops that flow's invariant: on `PasswordChange::Write` it never clears `session_passwords[id]`. `open_connection` (`connection.rs:178-180`) prefers the session password, so a *Replace* of a profile the user typed a password for this session connects with the **old** password, also when the file points the profile at another host — the old server's password goes to the new one. Why: credential sent to the wrong server; state owned by the save flow is bypassed. Fix: `self.session_passwords.remove(&id)` for every applied profile before writing (or route through one shared "profile saved, password changed" helper used by both paths).
- `src/ui/app/transfer.rs:366-370` — same bypass, second invariant: the save flow erases any entry under a **new** profile's account (`connection.rs:463-466`, "whatever sits under its account is a stranger's"); import of a new profile / *keep both* without password yields `PasswordChange::Keep` and erases nothing. Why: diverging rules for the same event (new profile saved). Fix: new ids get `Erase` when the file has no password.
- `src/store/transfer.rs:76-84, 334-336` — raw SQL on `db_settings` (`SELECT … WHERE profile_id = ?`, `DELETE … WHERE profile_id = ?`) outside `store/settings.rs`, which owns that table (P-02) and already has `confirm_writes`/`set_confirm_writes`. Why: table schema knowledge now in two modules; a migration of `db_settings` must find both. Fix: add the two queries as `Store` methods in `settings.rs` (e.g. `confirm_writes_of(profile_id)` / `clear_confirm_writes(profile_id)`); this is the card's own surface, no new public API beyond the store's.
- `.kanban/architecture.md` (module tree, public interfaces) — has no entry for Y-12: neither `store/transfer.rs` nor `ui/transfer.rs` is listed, no signatures, although the card log says "interface fixed in architecture.md". Not an implementer defect; overseer should add both files (and `store/vault.rs` `seal`/`unseal`, `TreeAction::Export`) to the tree so later cards see them.
- `src/ui/conn_tree.rs:115` — `ids: Vec<i64>` is built for every folder on every frame, used only when `Export…` is clicked. Why: per-frame allocation in the tree's draw path. Fix: collect inside the `clicked()` branch.

## Holds

- Threads: Argon2 seal/unseal runs on short-lived threads, results via `std::sync::mpsc`, `try_recv` per frame, repaint from the thread; store/keychain/unlocked-vault writes on the UI thread only on user actions — matches architecture.md "Threads and data flow".
- Crypto: one implementation; `vault.rs` refactor (`seal_with`/`open_with`, empty context = old layout) keeps existing vaults readable. No second cipher, no new crate.
- Visibility: new items are `pub(crate)`; only new `pub` item is the `TreeAction::Export` variant, needed for the menu entries in scope.
- No superfluous traits/generics; fn-pointer seam for `rfd` follows the existing `Keychain` pattern.

VERDICT: rework

KANBAN-DONE Y-12
