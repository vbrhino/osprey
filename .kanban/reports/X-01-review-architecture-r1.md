# X-01 review — architecture (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass; `bash -n install.sh` ok.

Findings:
- tests/live.rs:44-55,2087,2708,3044,3472,3812,4440 (and more) — ~40 `mssql_ui_*` literals remain (login names, `mssql_ui_live` database, table names). The AC grep must list only legacy-name constants, installer cleanup and their tests; these are none of those. Rename them (they are test-created objects, no `MSSQL_TEST_*` env var involved) or the AC fails.
- src/store/db.rs:164-173 — `open_default` does `eprintln!` and returns the error; the app then cannot start when the legacy move fails (e.g. new dir holds a non-empty `diagnostics/` created earlier, so `rename` of the `diagnostics` dir fails). A failed one-time migration blocks the product; consider logging and opening the new dir, or at least confirm that is intended. Minor edge, not an AC defect.
- src/store/secrets.rs:15-37 — `Vault` trait + `Keychain` struct add an abstraction with one production impl; justified only as the test seam for the migration AC. Acceptable, but keep it private (it is) and do not extend it.
- install.sh/install.ps1 — old-install cleanup has no test (AC names "their tests"; installer tests, if any exist, were not updated to cover removal). Low risk; flag only.

Not findings: data-dir move logic, WAL/diagnostics moved whole, skip when new store exists, lazy per-entry keychain migration with delete of legacy, window title, archive names, architecture.md updated, no out-of-scope module changes.

VERDICT: rework

KANBAN-DONE X-01
