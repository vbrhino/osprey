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


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# X-01 review — architecture (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass; `bash -n install.sh` ok.

Findings:
- tests/live.rs:44-55,2087,2708,3044,3472,3812,4440 (and more) — ~40 `mssql_ui_*` literals remain (login names, `mssql_ui_live` database, table names). The AC grep must list only legacy-name constants, installer cleanup and their tests; these are none of those. Rename them (they are test-created objects, no `MSSQL_TEST_*` env var involved) or the AC fails.
- src/store/db.rs:164-173 — `open_default` does `eprintln!` and returns the error; the app then cannot start when the legacy move fails (e.g. new dir holds a non-empty `diagnostics/` created earlier, so `rename` of the `diagnostics` dir fails). A failed one-time migration blocks the product; consider logging and opening the new dir, or at least confirm that is intended. Minor edge, not an AC defect.
- src/store/secrets.rs:15-37 — `Vault` trait + `Keychain` struct add an abstraction with one production impl; justified only as the test seam for the migration AC. Acceptable, but keep it private (it is) and do not extend it.
- install.sh/install.ps1 — old-install cleanup has no test (AC names "their tests"; installer tests, if any exist, were not updated to cover removal). Low risk; flag only.

Not findings: data-dir move logic, WAL/diagnostics moved whole, skip when new store exists, lazy per-entry keychain migration with delete of legacy, window title, archive names, architecture.md updated, no out-of-scope module changes.





### test-coverage
# X-01 review — test-coverage (r1)

The three named criteria (full legacy move, current store untouched, password migration) each have a test that fails if the behaviour breaks. `cargo test -q` passes, `bash -n install.sh` ok.

Findings:
- src/store/db.rs:~215 `move_legacy_data` — the failure path (a rename or create_dir_all error: error names both dirs, unmoved files stay in legacy, `open_default` returns the error) has no test. Plausible bug: a swallowed error or a half-move that deletes legacy. Test: current path is a file, or a legacy entry collides with a non-empty dir in current, then assert Err, message contains both dirs, legacy files still present.
- src/store/db.rs:~215 — no test for "legacy dir absent → Ok, nothing created" (`!legacy.is_dir()` branch). A first-run user would otherwise get an empty current dir or an error. Cheap to add.
- src/store/secrets.rs:~92 `read` — no test that a password present under both services returns the current one and leaves the legacy entry alone. A bug that prefers legacy (or overwrites current with legacy) passes today.
- src/store/secrets.rs:~92 `read` — no test that a failing `set` to the new service returns Err and keeps the legacy entry (data-loss guard: delete must not run after a failed set). Needs a failing Vault stub.
- src/store/secrets.rs:~92 `read` — no test that a failed legacy delete still returns `Some(password)` (only logs). Also covers `NoEntry` on neither service → `None`; the existing `found`/`gone` tests cover only the helpers.
- src/store/secrets.rs:~112 `remove` — test covers only the happy path. The "first failure reported, but both deletes attempted" behaviour (current fails, legacy must still be tried) is untested; swapping to `?` would pass.
- install.sh / install.ps1 — the old-install cleanup (`rm -f mssql-ui` bin/desktop/icon, `mssql-ui.app`) has no test, and the script mentions `OSPREY_BASE_URL` "(tests)" but the repo has no installer test. The card's grep criterion allows "their tests" for the cleanup; none exist. Add a shell test that seeds a fake old install in a temp HOME, runs install.sh against a local base URL, and asserts the old files are gone and the new ones present, plus the archive-name regexp matching `osprey-<ver>-<target>` and not `mssql-ui-*`. Without it the cleanup and archive pattern can break silently.
- src/main.rs:~10 — window title `Osprey` is not asserted anywhere; AC1 is only manual. Low risk (title is a literal in two places); acceptable if a constant shared by `with_title`/`run_native` is not worth it. Minor.
- src/store/db.rs:~340 (`default_path` test) asserts the dir `osprey`, good; but nothing asserts `LEGACY_APP == "mssql-ui"` / `LEGACY_SERVICE == "mssql-ui"`. A typo in either legacy constant silently disables migration and no test fails (the migration tests pass their own paths/seed with the constant itself in secrets.rs, and the db tests never use `LEGACY_APP`). Add a literal assertion, as done for `profile--1` in the ignored keychain test.




