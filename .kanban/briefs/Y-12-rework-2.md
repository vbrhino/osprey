# Y-12 — Export and import connection profiles (passwords optional, encrypted)

You implement card Y-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner requirement: move or share connection profiles between PCs. Export selected profiles to a file;
import it elsewhere. Passwords travel only encrypted with an export password the user picks, or not at all.

## Constraints
- File `<name>.osprey-profiles`, JSON: `{"format": "osprey-profiles", "version": 1, "profiles": [...],
  "secrets": null | {...}}`. A profile entry holds every `Profile` field (`src/store/profiles.rs`) except
  `id`: folder, name, environment, kind, cfg (host, port, database, user, trust_cert, encrypt, read_only),
  ai_local_only, color, auth. Never the session or store password in plain text.
- With passwords: `secrets` = the passwords keyed by entry index, sealed with the export password using the
  vault primitives in `src/store/vault.rs` (Argon2id + XChaCha20-Poly1305, own salt and nonce, same cost
  as a new vault). Reuse its seal/open functions; no second crypto implementation. Export password typed
  twice; empty not allowed. A profile whose password cannot be read now (locked vault: unlock first via
  the existing flow; not stored: skipped, listed in the result) is exported without one.
- Export UI: in the connection tree, a context menu on a folder or profile `Export…`, and a menu entry
  `Export profiles…` with checkboxes per profile (folders select their profiles); a checkbox `Include
  passwords (encrypted)`; a native save dialog (`rfd` if already a dependency, else the path field the
  app uses for other file output; check before adding a crate).
- Import UI: `Import profiles…`: pick the file; a wrong format/version is an error, nothing changed. If
  `secrets` is set, ask the export password (wrong password = error, retry, nothing changed). Then a
  preview list: per profile `new` / `same name exists` with a choice `skip` (default for existing),
  `replace`, `keep both` (name gets ` (2)`). Apply in one store transaction. Imported passwords go into
  the store chosen on this PC (`write_password`; a locked vault is unlocked once first; session store:
  kept for the session). Without secrets: profiles ask their password on first connect (Y-11 saves it).
- Read-only gate and write-confirm settings of a profile travel with it unchanged; an import never makes a
  profile more permissive than in the file.

## Boundaries
New `src/store/transfer.rs` (format, seal/open, apply), a small UI module for the export/import dialogs,
menu entries, tests. No sync, no cloud, no settings/history/AI keys/favorites in the file.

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
- [ ] test: export then import into an empty store yields equal profiles (all fields but id)
- [ ] test: the file without passwords contains no password; with passwords no password appears in plain text and a wrong export password opens nothing
- [ ] test: a tampered sealed block is rejected and changes nothing
- [ ] test: import with 'skip' leaves an existing profile untouched, 'replace' overwrites it, 'keep both' adds '<name> (2)'
- [ ] test: a read-only profile imports read-only
- [ ] kittest: export dialog with Include passwords asks the export password twice and refuses a mismatch
- [ ] kittest: importing a file with passwords into a vault store writes them to the vault; connecting needs no prompt (live SQL)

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





### test-coverage
# Y-12 review: test-coverage (round 1)

Scope: `git diff build...HEAD`. `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` are green (1562 passed, live kittest ignored).

## Findings

1. `src/store/transfer.rs:715-736`: the "keep both" AC says it adds `<name> (2)`, but the only keep-both case seeds `orders (2)` first and asserts `orders (3)`. A `free_name` that starts at 3 (`(3u32..)`), or one that always appends ` (3)`, still passes. Nothing asserts the plain `(2)` outcome the AC names. Add a case with only `orders` saved that expects `orders (2)`.
2. `src/store/transfer.rs:645-670`: the "tampered sealed block … changes nothing" test checks only that the in-memory `Bundle` keeps no password. No test shows the store is untouched. Nothing checks that, after a failed unseal, `ImportDialog::choices()` is empty or `apply` writes no row. A dialog that previewed or applied on `Err` (for example `poll_transfer_job` calling `preview_import` regardless of `opened`, `src/ui/app/transfer.rs:311-314`) would import the profiles without their passwords, and no test would fail. Add a test that drives `answer_import(Unseal(wrong))`, then `Import`, and asserts `store.profiles()` is unchanged.
3. `src/ui/app/transfer.rs:363-400` (`store_imported_passwords`): the `PasswordChange::Erase` and `Keep` branches have no test at app level. `transfer.rs:769-783` checks only the enum `apply` returns. If the wiring dropped or ignored `Erase`, the stored password would still be sent to the new host on the next connect, which is the very risk that test's comment names, and nothing would fail. Add a non-live app test: seed a password, import a replace that moves the host without a password, then assert `read_password` finds none.
4. `src/ui/app/tests/transfer.rs:116-204`: the only test of the vault write (`store_imported_passwords` vault branch, `AfterUnlock::Import`) is `#[ignore]` because the "no prompt" half needs live SQL. The vault half (passwords land under `account(new id)` after unlock) needs no server, yet it never runs in CI. If the passwords were written under the file index or under the old ids, CI would stay green. Split the vault assertion into a non-ignored kittest, and keep only the connect step live.
5. `src/store/transfer.rs:253-258` (`Choice::default_for`): this pure helper is untested. If `Exists` defaulted to `Replace`, one click on Import would silently overwrite every profile whose name already exists. Assert `default_for(Exists) == Skip` and `default_for(New) == KeepBoth`.
6. `src/store/transfer.rs:296-349` (`apply`): the doc promises "all of them or none", but nothing tests it. A failure partway through (for example a second entry that violates a constraint) is never shown to roll back the earlier rows. If `transaction.commit()` moved inside the loop, or `store.save_profile` used its own connection outside the transaction, no test would fail. The other ACs are covered.
7. `src/ui/app/transfer.rs:152-172` (`answer_export`): with "Include passwords" and a locked vault, the export must unlock first (`AfterUnlock::Export`). No test covers this path. If the `from_vault` check broke, the file would be written with every password silently missing, and the status line would be the only trace. Add an export kittest on a locked vault store.

The covered ACs (round-trip of all fields including confirm_writes, the file with no plain password, a wrong export password, a flipped tag or a moved host rejected, skip and replace, read-only over writable, and the mismatch kittest) each have a test that would fail on a plausible regression.



