# Y-10 review — test-coverage (r2)

New since r1: commit b1f2ba2 (SQL). `src/kv/worker.rs` and `src/es/worker.rs` are unchanged vs r1.

## r1 findings
- SQL mapping missing — FIXED in code (`no_answer_text`, `src/db/worker.rs`); existing `a_silent_server_times_out_the_connect` now asserts the exact text with host, port and seconds. Passes. Fine. (Minor: "within 0 s" pins sub-second truncation; harmless.)
- Redis TLS "on" branch untested — NOT fixed (`src/kv/worker.rs`, only `tls: false` asserted). A bug hardcoding "off" stays green.
- ES timeout mapping untested — NOT fixed (`src/es/worker.rs:537`, no test touches it). Scope names ES; a regression to raw ureq text goes unnoticed.
- Redis connect-timeout path / PING branch untested — not fixed; low value, not blocking.

## New defects from the fix
None.

VERDICT: rework
KANBAN-DONE Y-10
