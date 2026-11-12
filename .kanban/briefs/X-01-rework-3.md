# X-01 — Rename the product to Osprey, migrate data dir and keychain

You implement card X-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/X-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The product is renamed from `mssql-ui` to **Osprey**: it serves SQL Server, Redis and Elasticsearch. Display
name `Osprey`; technical name (package, binary, data dir, keychain service, archives, desktop file) `osprey`.
Existing users must keep their profiles, settings, history, diagnostics and stored passwords without doing
anything.

## Constraints
- `Cargo.toml`: `name = "osprey"` (lib becomes `osprey`; fix every `use mssql_ui::` in src, tests, examples),
  `repository = "https://github.com/OWNER/osprey"`. Keywords and description may keep "sql-server"/"mssql":
  they describe an engine, not the product.
- Window title and `eframe::run_native` app name: `Osprey`.
- Data dir: `ProjectDirs::from("", "", "osprey")` in `src/store/db.rs` and `src/diag/mod.rs`. One migration,
  run before the store opens (`Store::open_default` or its caller): when the new data dir has no
  `store.sqlite3` and the legacy `ProjectDirs::from("", "", "mssql-ui")` data dir exists, move the legacy dir's
  entries (`store.sqlite3`, `store.sqlite3-wal`, `store.sqlite3-shm`, `diagnostics/`, anything else) into the
  new dir with `std::fs::rename`; when the new store already exists, touch nothing. A failure is reported
  (stderr and the store error path), never a panic, and never leaves both dirs half-filled without saying so.
  Keep the legacy app name in one `const` with a doc line saying what it is for.
- Keychain: service `osprey`. Lazy migration per entry in `src/store/secrets.rs`: a read that misses under
  `osprey` looks up the same account under the legacy service `mssql-ui`; when found, it writes it under
  `osprey`, deletes the legacy entry, and returns it. Delete removes the entry under both services.
  Writes go to `osprey` only.
- Rename product references: `packaging/linux/mssql-ui.desktop` -> `packaging/linux/osprey.desktop`
  (`Name=Osprey`, `Exec=osprey`, `Icon=osprey`), `packaging/macos/Info.plist` (bundle name Osprey, id
  `...osprey`, executable `osprey`), `install.sh`, `install.ps1` (env var `OSPREY_REPO`, `OSPREY_BASE_URL`;
  install dir `%LOCALAPPDATA%\Programs\Osprey`, `~/Applications/Osprey.app`, `~/.local/bin/osprey`),
  `.github/workflows/*.yml` (archive names `osprey-<ver>-<target>`), `README.md`, doc comments,
  `.kanban/architecture.md`. The installers also remove a previous `mssql-ui` install of the same kind
  (binary, desktop file, icon, shortcut, `.app`) so the user is not left with two.
- Keep: env vars `MSSQL_TEST_*`, the `mssql` engine names, `vendor/tiberius`, `scripts/tiberius-patch.sh`,
  test database names. These name SQL Server, not the product.
- The icon is already in `assets/icon/` (Osprey); do not change it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "X-01: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- Tests must not touch the real data dir or the real keychain under either service: give the migration a
  function that takes both dirs as parameters and test that with temp dirs; test the keychain lazy migration
  through the same seam the existing secrets tests use (see `src/store/secrets.rs` tests).

## Boundaries
Only the rename and the two migrations. No other behaviour change, no new features, no UI changes beyond the
title.

## Acceptance criteria
- [ ] `cargo build --release` produces `target/release/osprey`; the window title reads `Osprey`
- [ ] test: a legacy dir with `store.sqlite3`, `-wal` and `diagnostics/x` and no new dir ends with all of them in the new dir and the legacy dir empty or gone
- [ ] test: when the new dir already holds `store.sqlite3`, the legacy dir is left untouched
- [ ] test: a password stored only under service `mssql-ui` is returned by the read, then found under `osprey` and gone under `mssql-ui`
- [ ] `git grep -i 'mssql-ui\|mssql_ui' -- . ':!.kanban/reports' ':!.kanban/briefs' ':!.kanban/runs.jsonl' ':!.kanban/plans' ':!.kanban/reviews' ':!.kanban/[1-6]-*'` lists only the legacy-name constants, the installers' cleanup of the old install, and their tests
- [ ] `bash -n install.sh` passes; the workflows name archives `osprey-<ver>-<target>`

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; in `Cargo.toml` change only the package name, repository and description.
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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# X-01 review — test-coverage (r2)

`cargo test -q` green (1465 passed). Checked against commit 568eae7.

Fixed:
- move failure path: `a_failed_move_names_both_dirs_and_keeps_what_has_not_moved` (db.rs) — ok.
- absent legacy dir: `no_legacy_data_dir_is_no_move_and_the_legacy_name_is_the_old_app_name` — ok, also pins `LEGACY_APP`.
- both services present: `a_current_password_wins_over_a_legacy_one_and_leaves_it_alone` — ok.
- failed write keeps legacy entry: `a_failed_write_to_the_current_service_keeps_the_legacy_entry` — ok.
- `LEGACY_SERVICE` literal pinned — ok.
- installer cleanup test: not added; accepted, the repo has no installer harness and `bash -n` passes.
- window-title assertion: minor, accepted.

Still open:
- src/store/secrets.rs `remove` — only the happy path is tested. "Current delete fails, legacy delete must still be attempted, first error returned" is untested; replacing the two calls with `?` passes every test and leaves a deleted profile's password in the old service. Add a Vault stub whose `delete(SERVICE, ..)` errors, then assert Err and that the legacy entry is gone.

Not required for accept (cheap while there): `read` returning `Some(password)` when the legacy delete fails (only logged).




