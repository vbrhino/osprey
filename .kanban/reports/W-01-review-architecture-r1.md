# W-01 review — architecture, r1

Scope checked: `git diff build...HEAD` = one new file, `scripts/tiberius-patch.sh` (+52). No other module, `Cargo.toml` or `lib.rs` touched. No threading surface.

Checks run:
- `diff`: rc 0, 5 files (`src/lib.rs`, `token_done.rs`, `token_info.rs`, `stream/query.rs`, `stream/token.rs`), +87/−17. Matches the card.
- `apply` on a fresh copy of registry `tiberius-0.13.0`: "applied cleanly"; `diff -r --exclude=.cargo-ok --exclude=Cargo.lock <copy> vendor/tiberius` shows no difference. Reproduces `vendor/tiberius` exactly.
- Proposal text exists at `~/Agent/ce/mssql-ui/tiberius-upstream-pr.txt`; names the three changes (INFO, row counts, every ERROR) and their tests. All five named tests exist in `tests/live.rs`.
- Script is small, no extra abstractions.

Findings:
- `scripts/tiberius-patch.sh:25` — the temp dir is cleaned with `trap ... RETURN` inside `patch_text`. The trap is shell-global and not reset, so it fires again on later function returns and under `apply` the `EXIT` trap is set separately — works today, but fragile. Minor; not a defect.
- `scripts/tiberius-patch.sh:19` — `--exclude=.cargo-ok --exclude=Cargo.lock` is hardcoded and assumes the vendor copy has no `.cargo_vcs_info.json` change. Holds today; nothing to do.
- `proposal:Test plan` — the upstream test plan says "port the three stream_items cases to tests/query.rs", but the tests listed live in `tests/live.rs` under other names. Wording only; no impact on the card.

No actionable defects.

VERDICT: accept

KANBAN-DONE W-01
