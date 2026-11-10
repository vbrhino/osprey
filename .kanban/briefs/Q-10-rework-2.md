# Q-10 — Tabs: table tabs and local sort state

You implement card Q-10 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-10-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Extend `src/ui/tabs.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`. For this card `open_table` takes no profile id: signature
`pub fn open_table(&mut self, query: TableQuery) -> usize` (Q-14 adds the profile id).

## Constraints
- `Tab.order: Option<(usize, bool, Vec<u32>)>` = (column, descending, permutation).
- Saved tabs keep only title and SQL (a restored table tab is a free query tab).

## Boundaries
`src/ui/tabs.rs`; elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers).

## Acceptance criteria
- [ ] `open_table` adds a tab titled `schema.table` with the editor text `query.sql()` and `table: Some(query)`, makes it active and returns its index
- [ ] opening the same database/schema/table again focuses that tab (no second tab), keeps its filters and order
- [ ] a different table opens a second tab; a free query tab is never reused for a table
- [ ] when the editor text of a table tab no longer equals its `TableQuery::sql()` after a frame, `table` becomes None (pure check in a `Tab` method, tested)
- [ ] `start` clears `order`; the tab's local sort survives switching tabs

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Q-10 review — test-coverage, round 1

fmt, clippy -D warnings, cargo test: all green (662 passed).

Findings:

- src/ui/tabs.rs:~702 (`a_table_opens_a_tab_of_its_own_and_never_takes_a_free_query_tab`) — only the table *name* differs between the two opens. `same_table` could drop the `database` or `schema` comparison and every test still passes. AC2/AC3 say "same database/schema/table": add cases `shop.sales.orders` vs `shop.hr.orders` (schema) and `shop` vs `other` database, same schema and table; each must open its own tab. Why it matters: a wrong reuse shows the user another schema's/database's rows in the tab.
- src/ui/tabs.rs:~676 (`open_table_adds_a_tab_...`) — asserts `index == 1`, active title, text and `table`, but not that `tabs.active` equals the returned index while a different tab was active before (only the default tab exists). A bug that returns the index without setting `active` on the new-tab path passes if `active` happens to be 1 already... here it would be 0 from `new`, so `active().title` does catch it; fine. No action. (Noted only: the free-query test also never asserts `active` after the second open; low value.)
- src/ui/tabs.rs:~701 — AC "a free query tab is never reused for a table" is covered only with a tab whose SQL differs from the table's. No test with a free tab whose title is `sales.orders` or whose editor text equals `query.sql()` and `table: None`. A reuse rule that matched by title/text would pass. Add one such case (e.g. a table tab edited into a free tab via `sync_table`, then `open_table` of the same table must add a new tab).
- src/ui/tabs.rs:~728 (`editing_the_sql_of_a_table_tab_...`) — covers only an edit to unrelated SQL. No assertion for a one-character edit or for restoring the exact SQL (text equal again → stays Some). Weak; a `!=` on a trimmed/prefix compare would pass. Add a trailing-space edit case.
- AC4 "after a frame": `sync_table` has no caller in the diff and no test or wiring for it. Pure method is tested as required; wiring is UI/out of the card's stated scope, so not a defect of this facet, but nothing guards that it is ever called.
- src/ui/tabs.rs:~756 (`start_clears_the_local_sort...`) — fine, but the tab has no sets; does not prove `order` is cleared on the *active* tab only (other tabs' order untouched). Add: second tab with an order, `start` on the first, assert the second keeps its order.



