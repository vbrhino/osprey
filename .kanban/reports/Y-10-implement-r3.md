# Y-10 implement r3

## Changed
- `src/es/worker.rs`: `Cluster` carries its request `timeout` (`Cluster::new(config, timeout)`, private); `agent(config, timeout)`; the No answer text uses `open.timeout`, not the const. `test_connect` delegates to private `test_connect_within(config, timeout)`. New test `a_silent_cluster_gets_the_no_answer_text` (silent local listener, 1 s budget, exact text with URL and seconds).
- `src/kv/worker.rs`: new test `a_silent_server_names_tls_on_for_a_tls_profile` (TLS profile against a silent listener; asserts "TLS on"). Installs the aws-lc-rs provider in the test, as `main` does at startup.

## Review findings
- Redis TLS "on" branch untested — fixed (test above).
- ES timeout mapping untested — fixed (test above, via a timeout seam).
- Redis connect-timeout/PING branch — left open (reviewer: low value, not blocking).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — rc=0; lib 1550 passed, 0 failed. Log: `.kanban-out/Y-10-verify.log`.

KANBAN-DONE Y-10
