# R-19 review — test-coverage (round 1)

`cargo test -q`: 963 passed, 0 failed. No project files touched.

## Findings

1. src/ui/app/tests/es.rs `a_tree_command_goes_to_the_thread_of_its_own_profile` — only ONE ES link is open, so `send_es` routed to the active/first link passes just as well. The test name claims "own profile, not whichever is on screen" but cannot fail on that bug. Open two ES links (ids 31, 32) with separate fake threads and send for the non-active one; assert the other thread got nothing.
2. src/ui/app.rs (`EsListed`/`EsListFailed` arm, ~l.597) — AC "reach that link's tree" has no test that fails on misrouting. `answer_listing` uses one link; routing to the wrong profile_id passes. Needs a two-link test (answer for B, assert A's tree unchanged). `EsListFailed` is not tested at all: no test that the failure reaches the tree (error state shown / listing re-requested policy).
3. AC "the table of hits sorts locally on header click like any free query tab" — no test. Nothing in the diff (or `tests/sort.rs`) drives a local sort on an ES index tab (tab with `index: Some`, ES result set). A regression where `sort_local` bails for ES/index tabs would go unseen. Add one: open_index_tab, feed a result set, sort a column, assert order.
4. src/ui/tabs.rs `open_index_reuses_the_index_tab_of_its_connection_only` — does not assert `tab.index == Some("orders")`, the title (= index), `profile_id`, or that the second call selects the existing tab (active after reopening an earlier tab). `first == again` would hold even if the second call didn't select it. The app-level test checks `index` for one case only. Add title and select-on-reuse assertions.
5. src/ui/app/panels.rs `open_index_tab` — reuse at app level is untested: a second `OpenIndex` for the same index should not add a tab but should re-run the search. Only the first click is tested. Also the card's `Open(index)` → `OpenIndex` mapping and `Send(cmd)` → `TreeAction::Es` mapping in `show_profile` (conn_tree.rs) is drawing code, exempt, but nothing tests that a non-ES link does NOT get the ES branch or `request()`; low risk.
6. src/ui/app/connection.rs `send_es` — the `Backend::Sql|Kv` arm (`fail_unsupported`) and the `send` error arm (`thread_stopped`) are untested. A bug swallowing a stopped thread would not be caught.
7. src/ui/tabs.rs ~l.1105 — the new test's comment was inserted between the key-tab test's comment and its `#[test]`, so the "A key tab reused across connections…" comment now sits above the index comment, detached from `open_key_reuses…`. Misleading, fix the placement.
8. src/ui/app/tests/es.rs `a_new_connection_resets_the_index_tree` — passes, and would fail if `indices.reset()` were removed (good), but does not assert the old index is gone from the tree, only that a re-request happens. Acceptable; minor.

## Verdict
Findings 1–3 are AC edge cases that no test would catch breaking (routing per link, local sort of hits).

VERDICT: rework

KANBAN-DONE R-19
