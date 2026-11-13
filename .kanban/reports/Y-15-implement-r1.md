# Y-15 implement r1
- `src/es/index_query.rs`: `console` replaces raw MATCH_START/MATCH_END with ``/`` escapes after serialising; new test `console_escapes_the_highlight_tags`.
- `src/es/reply.rs`: unchanged; `asks_marks` already matches the escape, case-insensitive.
- Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1584 passed). Live: uat `finding_paid_orders` ok, `live_es` 19 passed.
- Open: nothing.

KANBAN-DONE Y-15
