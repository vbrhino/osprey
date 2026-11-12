# X-01 implement r1

## Changed
- Cargo.toml/Cargo.lock: package `osprey`, repository `OWNER/osprey`; every `mssql_ui::` -> `osprey::` (src, tests, examples).
- src/main.rs: window title and `run_native` name `Osprey`.
- src/store/db.rs: `ProjectDirs` app `osprey`; `LEGACY_APP` const; private `move_legacy_data(legacy, current)` called from `open_default` before the store opens (error -> stderr + `StoreError::Io`). Two tests (full move incl. -wal and diagnostics/x; untouched when new store exists).
- src/diag/mod.rs: data dir `osprey`.
- src/store/secrets.rs: service `osprey`, `LEGACY_SERVICE`; private `Vault` trait (OS keychain impl, in-memory impl in tests); lazy per-entry migration on read; delete removes both services. Two tests.
- Packaging: `osprey.desktop` (git mv; Name=Osprey), Info.plist (Osprey / io.github.osprey / osprey), install.sh, install.ps1 (OSPREY_REPO, OSPREY_BASE_URL, Osprey dirs, old mssql-ui install removed), release.yml (`osprey-<ver>-<target>`, Osprey.app), README, .kanban docs, test temp-name prefixes.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> green (1461 passed). `bash -n install.sh` ok.
Grep of `mssql-ui|mssql_ui` leaves only: the two legacy consts, installer cleanup lines, and `mssql_ui_live*` / `mssql_ui_no_such_db` SQL Server test database/login/table names in tests/live.rs (kept per "test database names").

## Open
- Full `cargo build --release` not run (debug build produces target/debug/osprey).
- install.ps1 not executed (no PowerShell here).
- If the new data dir already has a `diagnostics/` while legacy has one and no store exists, the move fails and is reported (not merged).

KANBAN-DONE X-01
