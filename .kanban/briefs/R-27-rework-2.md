# R-27 — The UI hides what an engine cannot do

You implement card R-27 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-27-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Polish found by the overseer's Elasticsearch UAT run (2026-11-11): Explain shown on ES tabs, an empty database picker, `60043 docs` for 20 000 orders (nested documents counted), truncated index names without a full name.

Verify with the UAT suite: `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' cargo test --test uat -- --ignored --test-threads=1` (8 scenarios stay green).

## Boundaries
`src/ui/app/**`, `src/ui/index_tree.rs`, `src/es/worker.rs` (the count requests).

## Acceptance criteria
- [ ] the Explain button is not shown on a tab whose link kind has `caps().explain == false` (Redis, Elasticsearch); still shown for SQL Server (tested)
- [ ] the connection bar's database picker is not shown when `caps().databases == false`; for Elasticsearch the bar shows the default index as weak text when set (tested)
- [ ] the index tree's doc count is the number of top-level documents (`GET /_cat/count/<index>?format=json` per listed index, in the same ListIndices round), not Lucene docs including nested ones (tested with a fake response)
- [ ] an index or alias name the tree truncates keeps its full name as hover text and as accessible label (tested: the label of the `shop-orders-2026` row contains the full name)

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
# R-27 review — test-coverage, round 1

Mutation check: replaced `response.on_hover_text(full).clicked()` with `response.clicked()` in `name_and_detail`; `a_row_is_labelled_with_the_full_name` still passed. Tree restored afterwards (`git status` clean).

Findings:

- src/ui/index_tree.rs:494 (`a_row_is_labelled_with_the_full_name`) — passes without the change. egui's AccessKit value of a truncated label is already the full text, so the test asserts pre-existing behaviour. The new `on_hover_text(full)` is not covered at all. A regression that drops the hover text or passes the wrong `full` (e.g. the icon-prefixed name, or `detail`) stays green. AC4 ("hover text and accessible label", tested) is not met. Fix: assert the hover text itself (hover the row with a pointer event and read the tooltip shapes/text), and assert that the `full` passed for an index row is `item.name` without the icon prefix.
- src/ui/index_tree.rs:494 — also asserts `value().contains(..)` on any node. The node's value would also contain the name via the icon-prefixed label, so it cannot tell "full name" from "name cut to the width". Weak even as an a11y check.
- src/es/worker.rs:~1000 (`list_indices_hides_dot_names_and_groups_aliases`) — the `_cat/count` fallback (`top_level_docs` returns `None` on a failed call, bad JSON or empty `count`, so the Lucene count stays) has no test. The fallback is an explicit design choice; breaking it (e.g. `?` on the error, so the whole listing fails) goes unnoticed. Add a case with a 500/empty answer from `_cat/count` and assert the `_cat/indices` count is kept.
- src/es/worker.rs:~978 — the fake responses are consumed in sequence (indices, aliases, count). The count call now sits between the aliases call and the end, but `list_indices` issues it per index inside the loop, before the alias request is made in production order only if the fake queue is positional. The test does not assert the request paths (`/_cat/count/orders-1?format=json&h=count`), so a wrong path, a missing `encode_index`, or the count call going to the dotted index passes. Assert the recorded request path (the `_seen` handle is discarded) and add a second index to prove one call per listed index.
- src/ui/editor.rs:881 — only Elastic is tested. AC1 names Redis too (`caps().explain == false`); the test sets the engine by `Kind`, but nothing proves the gate is the capability rather than `kind == Elastic`. Add `Kind::Redis`, or loop over every `Kind` and compare with `kind.caps().explain`, including `Mssql` → shown (the "still shown for SQL Server" half of the criterion is only implied by the default `explain: true`, not tested after `set_engine(Kind::Mssql)`).
- src/ui/editor.rs:128 / src/ui/app/panels.rs:272 — switching a tab's editor from Elastic back to Mssql (or opening a new tab) must re-enable Explain; `set_engine` is called per frame so it works, but no test covers the reverse direction. Low risk, covered by the Mssql loop suggested above.
- src/ui/app/tests/es.rs:373 (`the_es_bar_names_the_default_index_without_a_database_picker`) — the name says it asserts the weak default-index text, but it only asserts that a click on "orders" opens no picker; "shown as weak text" is not asserted (the label could be strong text and pass). The case where the default index is empty (nothing shown) is untested. The Redis side of the bar (`databases == false`) is untested. The SQL Server side (picker still there) is covered only by existing tests, not named here.




