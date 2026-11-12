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

# X-01 review — test-coverage (r2)

`cargo test -q` green (1465 passed). Checked against commit 568eae7.

Fixed:
- move failure path: `a_failed_move_names_both_dirs_and_keeps_what_has_not_moved` (db.rs) — ok.
- absent legacy dir: `no_legacy_data_dir_is_no_move_and_the_legacy_name_is_the_old_app_name` — ok, also pins `LEGACY_APP`.
- both services present: `a_current_password_wins_over_a_legacy_one_and_leaves_it_alone` — ok.
- failed write keeps legacy entry: `a_failed_write_to_the_current_service_keeps_the_legacy_entry` — ok.
- `LEGACY_SERVICE` literal pinned — ok.
- installer cleanup test: not added; accepted, the repo has no installer harness and `bash -n` passes.
- window-title assertion: minor, accepted.

Still open:
- src/store/secrets.rs `remove` — only the happy path is tested. "Current delete fails, legacy delete must still be attempted, first error returned" is untested; replacing the two calls with `?` passes every test and leaves a deleted profile's password in the old service. Add a Vault stub whose `delete(SERVICE, ..)` errors, then assert Err and that the legacy entry is gone.

Not required for accept (cheap while there): `read` returning `Some(password)` when the legacy delete fails (only logged).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
