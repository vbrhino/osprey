# R-17 — Elasticsearch: index tree

You implement card R-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The Elasticsearch side tree, interface in the section `Engines, Elasticsearch, test suites` of `.kanban/architecture.md` (`ui/index_tree.rs`).

## Constraints
Mirror `src/ui/key_tree.rs` (structure, pending tracking, test helpers). Icons: `icons::TABLE` for an index,
`icons::LIST` for an alias.

## Working rules
- Each session has 25 minutes. Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`),
  so the next session continues from there.
- Edit files with your edit/write tool, never with a long heredoc in bash (that call can hang).

## Boundaries
`src/ui/index_tree.rs`, `src/ui/mod.rs` (one line).

## Acceptance criteria
- [ ] `request()` returns `ListIndices` once until answered or failed; `apply` takes only the awaited `EsListed { index: None }` / failure
- [ ] `show`: a filter box (substring, case-insensitive), then indices and aliases sorted by name, each with its detail in weak text; expanding a row sends `ListFields` once (pending tracked per index) and lists the fields (name + type weak); a failure shows its message and re-requests on the next expand
- [ ] a click on an index or alias name returns `Open(name)`; long lists use `ScrollArea::show_rows`
- [ ] tested with egui frames like `src/ui/key_tree.rs` tests (read them as the model)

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
# R-17 review — test-coverage, round 1

7 index_tree tests pass.

## Findings

1. `src/ui/index_tree.rs` `reset_forgets_the_listing_the_fields_and_the_filter` — name promises more than it checks. After `reset()` + `request()` the tree is `Loading`, so `show` draws only the filter box and "loading…" whatever `fields`, `open` or `filter` still hold. Dropping `fields.clear()`, `open.clear()` or `filter.clear()` from `reset` keeps it green. The trailing `!any(contains('a') && TABLE)` assert is vacuous. Fix: after reset, answer the new listing with the same index, draw, and assert it is collapsed (no field rows, no `ListFields` suppressed on re-expand) and that the filter text is gone (an unrelated index shows).
2. Per-index pending tracking (AC: "pending tracked per index") — only one index is ever expanded. A bug that shares one pending id across indices, or has `store` ignore the `index` key, passes. Missing: expand `a` and `b` (two distinct `ListFields` ids); answering `b`'s id with `index: Some("a")` returns false and stores nothing; answering each correctly fills only its own index's rows.
3. `apply` for fields: no stale-id or unawaited-index case. The first test covers stale ids and wrong-kind answers for the listing only. An `EsListed { index: Some("x") }` for an index never requested, or with a wrong id, is untested. Dropping the `id == request_id` check in the fields branch of `store` goes unnoticed.
4. `apply` on `EsListFailed` with a stale or wrong id is untested (only the matching failure is). A failure for another request would wrongly replace a Ready listing.
5. Failed index listing: `show` renders the error and `request()` re-requests; `request` retry is tested, but nothing asserts the failure message is drawn instead of the list. Small UI branch; low priority.
6. `NO_FIELDS` branch of `rows` (empty mapping → "no fields" note) has no test. A regression to an empty expanded row, or to "loading…" forever, would go unseen.
7. Filter test only checks one hit and one miss. Not covered: the filter applies to aliases, and an empty filter lists everything again after clearing. Low priority.

AC coverage otherwise: the request-once and failed-listing retry, sort, detail text, case-insensitive filter, expand once, fields name+type in mapping order, failed fields retry, `Open` without expand for index and alias, and `show_rows` virtualisation with scroll-to-last are all tested and would fail on a break.




