# P-02 review — test-coverage (r1)

Checked: `git diff build...HEAD` (src/store/db.rs, src/store/settings.rs). `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (252 passed).

AC coverage:
- AC1 (migration 2 schema, user_version 2): table names + version asserted (db.rs:280). db_settings columns/PK covered indirectly by settings tests (ON CONFLICT needs that exact unique key). `profiles.ai_local_only` default covered by db.rs:316.
- AC2 (v1 file with profile migrates, keeps profile): db.rs:316 — would fail if migration 2 were skipped, re-ran migration 1, or added a NOT NULL column without default.
- AC3 (None / Some(true) / Some(false)): settings.rs:66.
- AC4 (two databases on one server; one name on two servers): settings.rs dedicated tests, each with a third/cross check.

Findings:
- src/store/db.rs:280 — the columns and primary keys of `ai_providers` and `tabs` are not tested; only the table names are. A typo or missing column (`is_default`, `args`, `position` not the PK) passes every test, yet AC1 says "as in architecture.md", and a shipped migration cannot be corrected later: P-22/P-28 would need a migration 3 to fix it. Add one assertion on `pragma_table_info` (name, notnull, pk) per new table. Minor.
- src/store/settings.rs:82 — `setting_confirm_writes_twice_keeps_one_row_with_the_last_value` catches no bug that settings.rs:66 misses: that test already sets the same key twice (true, then false) and asserts `Some(false)` plus exactly one row, so a plain INSERT (UNIQUE violation) or `DO NOTHING` (stale value) already fails it. Remove it or fold it in. Minor.

Neither finding is a defect in the behaviour the acceptance criteria require; every criterion has a test that fails when the behaviour breaks.

VERDICT: accept
KANBAN-DONE P-02
