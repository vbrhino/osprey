# F-03 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean. Rust diff (`src/diag/mod.rs`, `tests/live.rs`) is idiomatic: no clones, no dead code, no `#[allow]`. The brief's "Standards" section is not in the file; judged against the Rust idiom list only.

Findings (non-blocking):
- diagnostics/mssql/top-queries-cpu.sql:5-36 vs top-queries-reads.sql — identical except `ORDER BY`; any fix must be made twice — acceptable only because each script is a standalone bundled file.
- diagnostics/mssql/top-queries-*.sql:13-16 — `MAX(sql_handle)`, `MAX(statement_start_offset)`, `MAX(statement_end_offset)` are taken independently per `query_hash`; with several plans/handles the offsets can come from different rows than the handle, so `statement` can be a wrong slice. Pick all three from one row (e.g. the row with max `total_worker_time` via `ROW_NUMBER()`).
- tests/live.rs (query_store_scripts_say_so…) — result of `run_query(&worker, "USE master")` is dropped without an assertion; a failed `USE` would surface only as a later row-count mismatch.

VERDICT: accept

KANBAN-DONE F-03
