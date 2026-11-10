# Review brief N-11 — facet: test-coverage

You review ONE facet of card N-11. You do not fix anything; you do not commit.

## The card
## Story

As a user with credentials for several clients and environments, I want my connection profiles saved by folder and environment, so that I pick a connection instead of typing it, and no password ever lands in the file.

## Scope

- `src/store/profiles.rs`: `Environment`, `Profile`, the three `Store` methods, tests

## Out of scope

- passwords (N-12)
- UI (N-17)

## Acceptance criteria

- [ ] `save_profile` with `id: None` inserts and returns the new id; with `Some(id)` updates that row and returns it
- [ ] the password is never written: after saving a profile whose `cfg.password` is `secret`, no column of the file contains `secret`, and `profiles()` returns it empty
- [ ] `profiles()` round-trips every other field (folder, name, environment, host, port, database `None` and `Some`, user, trust_cert, encrypt, read_only)
- [ ] `profiles()` is ordered by folder, then environment (`Local` … `Production`), then name
- [ ] `Environment::label` / `parse` round-trip the five labels `local dev tst acc prod`; an unknown label in the file loads as `Production` (the safe guess)
- [ ] `delete_profile` removes the row; deleting a missing id is Ok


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

# N-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q store::profiles` (8 passed).

## Findings

- `src/store/profiles.rs:211` — the update path only checks `name` and `host`. If a column is missing from the `ON CONFLICT … DO UPDATE SET` list (environment, port, database, user, trust_cert, encrypt, read_only, folder), the test still passes. The round-trip test (`:256`) only inserts. — The criterion "with `Some(id)` updates that row" covers every field, and a column missing from SET is the likeliest bug in that upsert: an edited profile would keep its old environment, for example prod shown as dev, or keep its old `read_only`. Fix: in the update test, change every field, including `database` `Some`→`None`, and compare the whole `Profile`.
- `src/store/profiles.rs:305` — no two profiles in the ordering test share both folder and environment, so the name tie-break is never used. Sorting by `(folder, environment)` alone still passes, because the sort is stable and rows come back in insertion order. — The criterion says "then name". Fix: add two profiles with the same folder and environment, inserted with their names in reverse order.
- `src/store/profiles.rs:380` — the delete test stores only one row. `DELETE FROM profiles` without its `WHERE` would also pass. — The criterion says "removes the row", meaning that row only. Deleting every profile when the user removes one loses data. Fix: save two profiles, delete one, and assert that the other remains.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
