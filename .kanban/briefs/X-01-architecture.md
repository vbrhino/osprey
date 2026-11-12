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

# X-01 review — architecture (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass; `bash -n install.sh` ok.

Findings:
- tests/live.rs:44-55,2087,2708,3044,3472,3812,4440 (and more) — ~40 `mssql_ui_*` literals remain (login names, `mssql_ui_live` database, table names). The AC grep must list only legacy-name constants, installer cleanup and their tests; these are none of those. Rename them (they are test-created objects, no `MSSQL_TEST_*` env var involved) or the AC fails.
- src/store/db.rs:164-173 — `open_default` does `eprintln!` and returns the error; the app then cannot start when the legacy move fails (e.g. new dir holds a non-empty `diagnostics/` created earlier, so `rename` of the `diagnostics` dir fails). A failed one-time migration blocks the product; consider logging and opening the new dir, or at least confirm that is intended. Minor edge, not an AC defect.
- src/store/secrets.rs:15-37 — `Vault` trait + `Keychain` struct add an abstraction with one production impl; justified only as the test seam for the migration AC. Acceptable, but keep it private (it is) and do not extend it.
- install.sh/install.ps1 — old-install cleanup has no test (AC names "their tests"; installer tests, if any exist, were not updated to cover removal). Low risk; flag only.

Not findings: data-dir move logic, WAL/diagnostics moved whole, skip when new store exists, lazy per-entry keychain migration with delete of legacy, window title, archive names, architecture.md updated, no out-of-scope module changes.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
