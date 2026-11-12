# X-01 review — architecture (r2)

fmt, clippy -D warnings, tests (1465 unit) pass; `bash -n install.sh` ok.

r1 findings:
- tests/live.rs `mssql_ui_*` literals — fixed. The AC grep now lists only `LEGACY_APP`, `LEGACY_SERVICE`, their tests, and the installers' old-install cleanup.
- db.rs `open_default` fails on a failed move — unchanged; the new test pins the error (names both dirs, keeps unmoved files), so it reads as intended. Not a defect.
- `Vault` trait — unchanged, private, now used by three more tests; no growth.
- Installer cleanup untested — flag only, unchanged.

New defects from the fix: none (commit 568eae7 only renames test literals and adds tests).

VERDICT: accept

KANBAN-DONE X-01
