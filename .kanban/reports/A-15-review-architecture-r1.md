# A-15 review — architecture, r1

Scope: `git diff build...HEAD` = `src/es/readonly.rs` only. Matches the card; no other module, `Cargo.toml` or `mod.rs` touched. `serde_json` is already a dependency. fmt, clippy `-D warnings` and `cargo test` all pass (1057 passed).

Findings:
- src/es/readonly.rs:~187 (`check_body`) — a `_sql`/`_query` body that is not a JSON object is refused. Fails closed and matches the file's intent, but goes beyond the card text. Acceptable; not a defect.
- src/es/readonly.rs:125 — body check runs only for the exact endpoints `_sql` and `_query`. `_sql/translate` is not covered, but it stores nothing. Not a defect.
- No over-engineering: one const slice, `has_scroll` generalised to `has_parameter`, one private `check_body`. No new trait, generic or public signature.
- Gaps against the criteria: none. Each flag has a query and a body test, and the cursor request of `_sql` is covered. Existing gate tests pass.

No actionable findings.

VERDICT: accept

KANBAN-DONE A-15
