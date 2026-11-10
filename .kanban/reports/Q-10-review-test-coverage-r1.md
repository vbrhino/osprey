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
KANBAN-DONE Q-10
