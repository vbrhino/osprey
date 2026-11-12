# W-01 implement r1

## Changed
- `scripts/tiberius-patch.sh` (new, executable): `diff` = vendor/tiberius vs pristine registry tiberius-0.13.0 (excl. `.cargo-ok`, `Cargo.lock`); `apply <dir>` patches a tree, exit 1 + `.rej` on conflict. Pristine from `$TIBERIUS_PRISTINE` or cargo registry.
- `/Users/rhino/Agent/ce/mssql-ui/tiberius-upstream-pr.txt` (outside repo): motivation, API, the three changes (info, row counts, every error) with their live tests.

## Checks
- `diff`: 5 files, +87/-17 (git numstat on same trees).
- `apply` on a fresh copy of registry 0.13.0: applied cleanly, `diff -r` vs `vendor/tiberius` identical.
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

## Open
- Nothing. Live tests (`--ignored`) not run (port 1433 is off-limits).

KANBAN-DONE W-01
