# A-13 implement r2 — blocked

## Changed
Nothing. No tracked file touched, no commit.

## Why blocked
Dependency T-13 (patched tiberius) is not landed on this branch:
- no `vendor/tiberius`, no `[patch.crates-io]` in `Cargo.toml` (`tiberius = "=0.13.0"` from the registry), no `.cargo/config.toml`
- T-13 card still in `.kanban/3-review-plan/`; no T-13 commit in `git log`
- same gap as r1: stock tiberius drops `Info`/`Done*` and keeps only the first error

Vendoring tiberius here is outside this card's Boundaries and `Cargo.toml` is forbidden for A-13.

## Needed
Land T-13 (implement + merge/rebase into `kanban/A-13`), then requeue A-13. `architecture.md` must also gain the Messages event / `Tab` field signatures.

KANBAN-BLOCKED A-13
