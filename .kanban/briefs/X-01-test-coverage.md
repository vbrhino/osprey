# Review brief X-01 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# X-01 review — test-coverage (r3)

Checked commit 0af1e76; secrets tests pass (8 passed).

Fixed:
- `remove` both-attempted: `a_failed_current_delete_still_removes_the_legacy_entry_and_reports_the_failure` — fails if `?` replaces the two calls; asserts Err and legacy entry gone.
- optional: `a_failed_legacy_delete_after_the_move_still_returns_the_password` — also covered.

No new defects in the added tests.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
