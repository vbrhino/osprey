# A-15 implement r1
- Changed `src/es/readonly.rs`: refuses query params `refresh`, `keep_on_completion`, `keep_alive`, `wait_for_completion_timeout` on any endpoint (percent-encoded names too); for `_sql`/`_query` also the same keys in the JSON body, and `cursor` in a `_sql` body; a non-object/unparseable body there is refused (fail closed). `has_scroll` generalised to `has_parameter`.
- Tests: three new (query params, body keys incl. cursor, non-JSON body); existing gate tests pass.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` all green.
- Open: none.

KANBAN-DONE A-15
