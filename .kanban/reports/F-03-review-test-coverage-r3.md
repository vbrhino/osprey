# F-03 review — test-coverage (r3)

Re-review of r2 findings against 190623e. No live run (no MSSQL_TEST_* env).

- Statement text untested — fixed: `top_queries_show_the_statement_of_their_query_hash` runs one marked statement alone / behind a lead-in / before a trailer (same query_hash, different batches and offsets), frees earlier plans, then asserts both scripts return exactly the statement text for that hash. Would fail on the old MAX(sql_handle)+offsets pairing.
- NULL query_hash spurious failure — fixed: hashes kept as `Option<&str>`, NULL group counted as one entry.
- Query Store test retry (new change) — sound: reruns and flushes up to DIAGNOSTIC_TRIES with pause until the marker is listed; final assert still fails if it never appears. No new defect.

Carried, non-blocking (unchanged from r2): 24 h deadlock window unasserted; regression threshold / 1h-vs-7d split unasserted; unreadable-msdb `n/a` is a script decision.

VERDICT: accept
KANBAN-DONE F-03
