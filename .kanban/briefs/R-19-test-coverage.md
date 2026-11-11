# Review brief R-19 — facet: test-coverage

You review ONE facet of card R-19. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to browse an open Elasticsearch connection in the tree and open an index with one click, so that it works like the SQL and Redis connections.

## Scope

- `src/ui/link.rs`: `Link.indices: IndexTree`
- `src/ui/conn_tree.rs`: index tree under an open ES profile
- `src/ui/tabs.rs`: `Tab.index`, `Tabs::open_index`
- `src/ui/app/**`: routing

## Out of scope

- filtering/sorting index tabs on the server

## Acceptance criteria

- [ ] an open ES profile shows its `IndexTree` in the connections tree; its `Send(cmd)` goes to that link's ES thread; `EsListed`/`EsListFailed` reach that link's tree; the tree resets on a new connection
- [ ] `Open(index)` → `tabs.open_index(profile_id, index)` (reuse per profile, title = index, script `GET /<index>/_search` + body `{"size": 1000, "query": {"match_all": {}}`) and runs it
- [ ] `TreeAction` gains what it needs following the existing `OpenKey` pattern (tested on the action handler)
- [ ] the table of hits sorts locally on header click like any free query tab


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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
