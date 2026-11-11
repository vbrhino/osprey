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
KANBAN-DONE S-04
