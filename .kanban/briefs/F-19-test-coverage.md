# Review brief F-19 — facet: test-coverage

You review ONE facet of card F-19. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want a table's columns, indexes, keys and size in one view, so that I understand a table without scripting it.

## Scope

- table tab gets a Details view: columns (type, nullable, default, identity), indexes (keys, includes, unique, filter), FKs in/out, triggers, row count, data/index MB

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK shows all column pairs; included columns apart from keys
- [ ] size falls back to row count without `VIEW DATABASE STATE`
- [ ] loads once per open; live test on demo_shop.sales.orders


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

# F-19 review — test-coverage (r1)

`cargo test -q` passes. The `#[ignore]` live tests were not run (no server).

## Findings

1. src/ui/app/details.rs:13 (no test) — A `Details::Failed` tab is asked for again on every frame, because only `Loading` and `Ready` stop `load_details`. No test covers a failed answer. The one app test only sends `TableDetails`, never `TableDetailsFailed`. A failed load (permission, dropped table) would send a request per frame, which breaks "loads once per open". Assert that `Failed` is filed under the tab and then pin the intended behaviour: no re-request, or exactly one on a deliberate retry.
2. src/ui/app/view.rs:144,503 (no test) — The Details slot appears only on table tabs, and a non-table tab on `ResultsTab::Details` falls back to `Set(0)`. Nothing tests either. A query tab that shows a Details tab, or a stuck `Details` slot after the tab changes, goes unnoticed.
3. src/ui/app/tests/details.rs:18 — "Loads once per open" is only half tested. The test never switches to another results tab and back after the answer arrives, so it would not catch a reload on tab switch. It does not check that a second table tab files its answer separately. It does not check that `awaiting_details` drops the answer of a closed tab.
4. src/ui/details_view.rs:84,94,100 — The pure helpers `index_label`, `count_text` and `megabytes_text` have no tests. Plausible bugs: PK and unique shown the wrong way round, and `None` rendered as `0` instead of a dash. The dash is how the size fallback shows in the UI, so "falls back to row count" has no UI-side test.
5. src/db/catalog.rs:1130 — `the_row_count_fallback_reads_no_database_state` only checks that the SQL text contains or lacks "dm_db". It would pass on a broken query. It also does not cover the fallback branch in `table_size`: permission flag 0 gives rows only, and flag 1 gives rows plus sizes. Only the ignored live test covers that branch. Pull the branch out as a pure function of (flag, rows) and test it, or accept that this criterion depends on the live test alone.
6. src/db/catalog.rs `fold_indexes` — Only a single index with 2 keys and 1 include is tested. These cases are not:
   - two indexes, which check the boundary on `last.name != row.name`
   - a row with `column: None`
   - `primary_key`, `unique` and `filter` carried over
   - the key order
   
   A fold that merges indexes or drops the filter would pass.
7. tests/live.rs:2712-2750 — The live test never asserts three things the story lists: the unique/PK flags, the filter, and triggers. The column default is also unasserted. Triggers have no test at all, in either the unit or the live tests, and the filter is untested too. Both are named in the scope. A wrong `tr.parent_id` join, or an ignored `filter_definition`, would go unnoticed.
8. tests/live.rs:2792 — The fallback assertion needs `DETAILS_LOGIN` to lack `VIEW DATABASE STATE`. The test never checks that precondition. A login that inherits the permission would make the fallback test pass without exercising the fallback. Add an assertion such as `HAS_PERMS_BY_NAME(..)=0` for that login.
9. src/ui/app/tests/details.rs:41 — The `asked[0] + 1` stale-id probe is good. There is no test for `Command::TableDetails` failing when the worker is not connected, which would exercise the `not connected` path in `handle`.

Criteria coverage:
- Composite FK: unit fold test plus live test. Covered, but the live test is ignored.
- Included columns apart from keys: unit test plus live test. Covered.
- Size fallback without `VIEW DATABASE STATE`: live test only (see 5 and 8).
- Loads once per open: partly covered (see 1 and 3).
- Live test on demo_shop.sales.orders: present.

## Judgement

Finding 1 is a real hole against the "loads once per open" criterion, and it points at a probable request-per-frame defect on failure. Findings 2 to 8 are gaps of lower weight.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
