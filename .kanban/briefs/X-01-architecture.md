# Review brief X-01 — facet: architecture

You review ONE facet of card X-01. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the app called Osprey, because it does more than SQL Server, and as a user I want my profiles and passwords to survive the rename.

## Scope

- package/binary/lib `osprey`, window title `Osprey`
- data dir `osprey`, one-time move from the legacy `mssql-ui` dir
- keychain service `osprey`, lazy per-entry migration from `mssql-ui`
- packaging, installers, workflows, README, architecture.md renamed; installers remove a previous mssql-ui install

## Out of scope

- new features or UI changes beyond the title
- the repository directory name
- `MSSQL_TEST_*` env vars, engine names, vendored tiberius

## Acceptance criteria

- [ ] `cargo build --release` produces `target/release/osprey`; the window title reads `Osprey`
- [ ] test: a legacy dir with `store.sqlite3`, `-wal` and `diagnostics/x` and no new dir ends with all of them in the new dir and the legacy dir empty or gone
- [ ] test: when the new dir already holds `store.sqlite3`, the legacy dir is left untouched
- [ ] test: a password stored only under service `mssql-ui` is returned by the read, then found under `osprey` and gone under `mssql-ui`
- [ ] `git grep -i 'mssql-ui\|mssql_ui' -- . ':!.kanban/reports' ':!.kanban/briefs' ':!.kanban/runs.jsonl' ':!.kanban/plans' ':!.kanban/reviews' ':!.kanban/[1-6]-*'` lists only the legacy-name constants, the installers' cleanup of the old install, and their tests
- [ ] `bash -n install.sh` passes; the workflows name archives `osprey-<ver>-<target>`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# X-01 review — architecture (r2)

fmt, clippy -D warnings, tests (1465 unit) pass; `bash -n install.sh` ok.

r1 findings:
- tests/live.rs `mssql_ui_*` literals — fixed. The AC grep now lists only `LEGACY_APP`, `LEGACY_SERVICE`, their tests, and the installers' old-install cleanup.
- db.rs `open_default` fails on a failed move — unchanged; the new test pins the error (names both dirs, keeps unmoved files), so it reads as intended. Not a defect.
- `Vault` trait — unchanged, private, now used by three more tests; no growth.
- Installer cleanup untested — flag only, unchanged.

New defects from the fix: none (commit 568eae7 only renames test literals and adds tests).

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
