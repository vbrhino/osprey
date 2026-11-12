# W-01 implement r2

## Changed
- `scripts/tiberius-patch.sh`:
  - `apply` uses `patch --forward`: an already-patched tree is no longer reversed; it reports and exits 1 (was: silent un-patch, "applied cleanly").
  - new `check` mode: applies onto a copy of pristine 0.13.0 and `diff -r` against `vendor/tiberius`; repeatable AC2.
  - single `EXIT` trap for the temp dir (replaces the global `RETURN` trap).
- Proposal (outside repo): upstream test-plan sentence now names the real `tests/live.rs` tests.

## Checks
- `check`: ok, apply on pristine reproduces vendor/tiberius. `diff`: 5 files.
- second `apply` on a patched tree: exit 1, tree unchanged (only `.rej` files added).
- drifted tree (edited `token_done.rs`): exit 1, `token_done.rs.rej` written.
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

## Open
- Live tests not run (port 1433 off-limits). No automated shell test beyond `check`.

KANBAN-DONE W-01
