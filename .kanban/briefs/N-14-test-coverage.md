# Review brief N-14 — facet: test-coverage

You review ONE facet of card N-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to star tables per database, so that the ones I use show up first in the explorer.

## Scope

- `src/store/favorites.rs`: `TableRef`, the two `Store` methods, tests

## Out of scope

- UI (N-16)

## Acceptance criteria

- [ ] `set_favorite_table(key, t, true)` twice keeps one row; `false` removes it; removing a missing one is Ok
- [ ] `favorite_tables(server)` groups by database, each list sorted by schema then name, and never returns another server's favorites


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

# N-14 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/store/favorites.rs`); `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` all green (5 new tests pass).

## Findings

- `src/store/favorites.rs:137` (`unstarring_removes_only_the_one_table`) — every star in the fixture is on `example.test`, so a DELETE that drops `server_name = ?` from its WHERE still passes; the test comment claims it catches "a DELETE keyed on less than all four columns", but it only catches three of the four. — Unstarring `master.dbo.Orders` on one server would silently unstar the same table on every other server, and no test fails. Fix: add a star `("other.example.test", "master", dbo.Orders)` to the fixture and expect it to survive.

AC coverage otherwise:
- star twice keeps one row: `starring_a_table_twice_keeps_one_star` fails on a plain `INSERT`.
- unstar of a missing star is Ok: `unstarring_a_table_that_is_not_starred_is_ok`.
- grouping by database, sorted by schema then name: `favorite_tables_groups_by_database_and_sorts_each_list_by_schema_then_name` fails on a wrong map key, swapped schema/name columns or `ORDER BY name`.
- server isolation on read: `favorite_tables_never_returns_another_servers_stars` fails without the `server_name` filter, and an unknown server returns an empty map.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
