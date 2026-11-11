# Review brief S-04 — facet: test-coverage

You review ONE facet of card S-04. You do not fix anything; you do not commit.

## The card
## Story

As a user who is no Elasticsearch expert, I want to search an index by typing words and clicking filters, so that I find documents without writing a query.

## Scope

- `src/ui/app/**`: index tabs show the filter bar with the search box; actions build and run the request

## Out of scope

- aggregations UI
- saving searches

## Acceptance criteria

- [ ] opening an index asks `ListFields` for it when the tree has no fields yet; chips use the mapping type (`operators`)
- [ ] search box + Enter, or Apply: the editor gets `query.console(types)` and it runs; a translator error shows in the status line and sends nothing (tested)
- [ ] header click on an index tab cycles the server order and re-runs; on a text field without keyword the status says so (tested)
- [ ] header menu `Filter on column` adds a chip with the type's default operator and focuses it; cell menu Filter on this value / Exclude add Equals / NotEquals and run (tested with a fake ES handle)
- [ ] a UAT scenario `finding_paid_orders_of_one_customer_without_a_query`: open `shop-orders-2026`, add chip `customer_id = 42` and `status` = `paid`, Apply → the status shows the hit count and every visible `status` cell reads `paid`; then type `Gent` in the search box of `shop-customers` → only customers in Gent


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

# S-04 review — test-coverage, round 1

Checked: `git diff build...HEAD`. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` pass (1004 unit tests; the UAT is `#[ignore]`).

## Findings

- `src/ui/app/tests/index_tabs.rs` (no test) — **AC4: `Filter on this value` (Equals) has no test.** Only `Exclude this value` is tested (`exclude_this_value_runs_the_cell_as_must_not`). The AC names both. If `exclude` were hard-coded to `true`, or Equals were wired to the wrong menu item, nothing would fail. Add a test: click "Filter on this value" on a cell, then assert an Equals chip and one Execute with the clause in `filter`/`must`.
- `src/ui/app/tests/index_tabs.rs:262` — **the value-filter test cannot catch a mapping-type bug.** `add_index_value_filter` prefers the mapping type over the grid's guess (`search.rs:204`). The test clicks `status`, where the grid's guess and the mapping are both `keyword`. A version that passed `type_name` straight through would still pass. Use a numeric cell instead: `customer_id` is `double` in the grid and `integer` in the mapping. Assert that the chip type is `integer` and the request carries `42`, not `"42"` or `42.0`.
- `src/ui/app/search.rs:81-85` — **AC1 "asks `ListFields` … when the tree has no fields yet": the "tree already has fields" branch has no test.** Every test opens the index without expanding it in the tree. Two plausible bugs would pass all tests: dropping the `in_tree` check (an extra ListFields on each first open), and `index_types` ignoring the tree's listing. Add a test that expands the index in the tree, answers its fields, then opens the tab. Assert that no ListFields is sent and the request is typed by the tree's mapping.
- `src/ui/app/search.rs:46-71` — **`IndexFields::apply` is untested apart from the happy answer.** Its documented behaviour has three parts, and none has a test:
  - a failed listing (`EsListFailed`) is asked again on the next open;
  - an answer under another request id (for example the tree's own listing) is not filed;
  - `forget` on reconnect drops the cached mapping.

  A swapped condition (`==` vs `!=` at :61) or a missing `forget` call would leave a stale or never-retried mapping. The chips would then silently get grid types (`"42"` as a string), which is exactly the bug AC1 exists to prevent. Add at least one test for the failed-then-retried case and one for the reconnect case.
- `src/ui/app/tests/index_tabs.rs:216` — **AC3 "cycles the server order": the third click (order off) is not tested.** The test covers ascending, then descending. A `cycle_order` that toggled between asc and desc forever, or a `sort_index_tab` that could not clear the order, would pass. Add a third click and assert `order == None` and a request without `sort`.
- `src/ui/app/view.rs:510-533` — **Remove and Clear on an index tab have no tests.** Both are new branches. Clear also wipes `query.search`, which is new behaviour, and Remove reaches the index filters through `or_else`. A Clear that left the search text, or a Remove that touched nothing on an index tab, would re-run the old request with no failing test. Add one test: chip plus search text, click Clear, assert an empty search and one Execute of the bare request.
- `tests/uat/es.rs:113` — **`wait_for("285 rows in")` hard-codes the dataset size.** The AC asks for "only customers in Gent". The loop over other cities already checks that. The literal 285 ties the scenario to one seed, and a re-seed fails it for a reason that has nothing to do with the feature. Assert that the row count changed (`!sees("1000 rows in")`, as the orders half does) instead.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
