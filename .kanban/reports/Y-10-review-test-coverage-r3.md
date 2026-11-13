# Y-10 review — test-coverage (r3)

New since r2: commit 9ea693e. Ran `cargo test -q -- a_silent`: 4 passed.

## r2 findings
- Redis TLS "on" untested — FIXED: `a_silent_server_names_tls_on_for_a_tls_profile` (`src/kv/worker.rs`) asserts "TLS on" for `tls: true`; fails if the flag is hardcoded or inverted.
- ES timeout mapping untested — FIXED: `a_silent_cluster_gets_the_no_answer_text` (`src/es/worker.rs`) uses a silent listener and asserts the exact text with URL and seconds. The `Cluster.timeout` plumbing is what makes it testable and `send` now reports the real budget.
- Redis connect-timeout / PING branch — was non-blocking, unchanged.

## New defects from the fix
None. The `Cluster::new`/`timeout` refactor is behaviour-neutral for production (`TIMEOUT` still passed).

VERDICT: accept
KANBAN-DONE Y-10
