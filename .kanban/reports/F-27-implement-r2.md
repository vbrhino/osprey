# F-27 implement r2

## Changed (test-coverage findings)
- `src/es/reply.rs`: `shape` test now feeds a real profile and asserts the tree set (time_ms column, 3 rows) after the hits; the no-flag search gets no extra set.
- `src/es/profile.rs`: `with_profile` is `pub(crate)` (no public item beyond the design). Tests: percent per shard over several roots/searches, zero-time shard, depth-2 indent; `asks_profile` false/string/non-search; unparsable script kept and `"profile": false` overridden.
- `src/ui/app/tests/es.rs`: toggle off sends the text unchanged; a non-Elasticsearch connection shows no Profile checkbox and its SQL is not rewritten with the toggle on.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1216 lib tests pass).

## Open
- Not done (taste-level): `push_node` per-cell String allocations; `method_name` duplicating `console::method_of`.

KANBAN-DONE F-27
