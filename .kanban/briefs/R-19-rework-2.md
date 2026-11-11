# R-19 — Elasticsearch in the connections tree; index tabs

You implement card R-19 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-19-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Finish the ES integration in the UI: the side tree and index tabs.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- Mirror the Redis path end to end: `KeyTree` in `Link`, `TreeAction::OpenKey`, `Tabs::open_key`, the
  `KeysScanned` arm. `grep -rn "OpenKey\|open_key\|KeysScanned" src` shows every place.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/ui/link.rs`, `src/ui/conn_tree.rs`, `src/ui/tabs.rs`, `src/ui/app.rs`, `src/ui/app/**`.

## Acceptance criteria
- [ ] an open ES profile shows its `IndexTree` in the connections tree; its `Send(cmd)` goes to that link's ES thread; `EsListed`/`EsListFailed` reach that link's tree; the tree resets on a new connection
- [ ] `Open(index)` → `tabs.open_index(profile_id, index)` (reuse per profile, title = index, script `GET /<index>/_search` + body `{"size": 1000, "query": {"match_all": {}}`) and runs it
- [ ] `TreeAction` gains what it needs following the existing `OpenKey` pattern (tested on the action handler)
- [ ] the table of hits sorts locally on header click like any free query tab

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




