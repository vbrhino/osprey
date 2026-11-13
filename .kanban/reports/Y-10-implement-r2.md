# Y-10 implement r2

## Changed
- `src/db/worker.rs`: SQL connect timeouts (Connect command, reopen, test_connect) now say `No answer from <host>:<port> within <n> s` via `no_answer_text`; replaces bare `connect timeout`. Existing silent-server test updated to the new text.
- r1 work kept (Redis `connect_text`, ES timeout text, Redis tests).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green.

## Open (review r1 findings not done)
- TLS-on wording untested: a TLS test against a silent listener panics in rustls (no crypto provider installed in test binary); a helper-only test is barred by the standards.
- ES timeout mapping untested: `TIMEOUT` is a 30 s const; testing needs the budget threaded through `agent`/`send`.
- Redis hint says "Azure Cache for Redis needs TLS on port 6380" for every host: wording is fixed by the brief.

KANBAN-DONE Y-10
