# Review brief Q-10 — facet: test-coverage

You review ONE facet of card Q-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a table I open to get its own tab, reused when I open it again, so that browsing tables never overwrites the query I am typing.

## Scope

- `src/ui/tabs.rs`: `Tab.table`, `Tab.order`, `Tabs::open_table`
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- profile binding (Q-14)
- running the query (Q-24)

## Acceptance criteria

- [ ] `open_table` adds a tab titled `schema.table` with the editor text `query.sql()` and `table: Some(query)`, makes it active and returns its index
- [ ] opening the same database/schema/table again focuses that tab (no second tab), keeps its filters and order
- [ ] a different table opens a second tab; a free query tab is never reused for a table
- [ ] when the editor text of a table tab no longer equals its `TableQuery::sql()` after a frame, `table` becomes None (pure check in a `Tab` method, tested)
- [ ] `start` clears `order`; the tab's local sort survives switching tabs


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

# Q-10 review — test-coverage, round 1

fmt, clippy -D warnings, cargo test: all green (662 passed).

Findings:

- src/ui/tabs.rs:~702 (`a_table_opens_a_tab_of_its_own_and_never_takes_a_free_query_tab`) — only the table *name* differs between the two opens. `same_table` could drop the `database` or `schema` comparison and every test still passes. AC2/AC3 say "same database/schema/table": add cases `shop.sales.orders` vs `shop.hr.orders` (schema) and `shop` vs `other` database, same schema and table; each must open its own tab. Why it matters: a wrong reuse shows the user another schema's/database's rows in the tab.
- src/ui/tabs.rs:~676 (`open_table_adds_a_tab_...`) — asserts `index == 1`, active title, text and `table`, but not that `tabs.active` equals the returned index while a different tab was active before (only the default tab exists). A bug that returns the index without setting `active` on the new-tab path passes if `active` happens to be 1 already... here it would be 0 from `new`, so `active().title` does catch it; fine. No action. (Noted only: the free-query test also never asserts `active` after the second open; low value.)
- src/ui/tabs.rs:~701 — AC "a free query tab is never reused for a table" is covered only with a tab whose SQL differs from the table's. No test with a free tab whose title is `sales.orders` or whose editor text equals `query.sql()` and `table: None`. A reuse rule that matched by title/text would pass. Add one such case (e.g. a table tab edited into a free tab via `sync_table`, then `open_table` of the same table must add a new tab).
- src/ui/tabs.rs:~728 (`editing_the_sql_of_a_table_tab_...`) — covers only an edit to unrelated SQL. No assertion for a one-character edit or for restoring the exact SQL (text equal again → stays Some). Weak; a `!=` on a trimmed/prefix compare would pass. Add a trailing-space edit case.
- AC4 "after a frame": `sync_table` has no caller in the diff and no test or wiring for it. Pure method is tested as required; wiring is UI/out of the card's stated scope, so not a defect of this facet, but nothing guards that it is ever called.
- src/ui/tabs.rs:~756 (`start_clears_the_local_sort...`) — fine, but the tab has no sets; does not prove `order` is cleared on the *active* tab only (other tabs' order untouched). Add: second tab with an order, `start` on the first, assert the second keeps its order.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
