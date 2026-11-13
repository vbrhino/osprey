# Review brief X-01 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# X-01 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code (`entry()` removed, `found`/`gone` still used), no needless clones on hot paths.

Findings (nits, none blocking):

- src/store/db.rs:~170 — `open_default` does `eprintln!("{error}")` and then returns the same error as `StoreError` — reported twice if the caller also shows it. Drop the `eprintln!` unless the caller is known to swallow it.
- src/store/db.rs:~205 — `LEGACY_APP` is declared between `impl Store` and `move_legacy_data`, away from `STORE_FILE`. Taste: group the two consts at the top.
- src/diag/mod.rs:203 — `"osprey"` app name is now a third literal (with db.rs `project_dirs` and the secrets service). Taste only; the acceptance grep does not require sharing.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
