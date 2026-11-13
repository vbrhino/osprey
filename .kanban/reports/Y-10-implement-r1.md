# Y-10 implement r1

## Changed
- `src/kv/worker.rs`: `connect_text` maps a Redis timeout to `No answer from <host>:<port> within <n> s. Check TLS: ...` (real budget, profile TLS flag); other errors keep `error_text`. Used by connect, INFO, PING; `test_connect` and `connect` share it via `*_within` fns.
- `src/kv/worker.rs` tests: silent listener gives same text from Test and open; refused login keeps `NOAUTH ...` (fixed the fake server to refuse every pipelined command).
- `src/es/worker.rs`: `ureq::Error::Timeout` -> `No answer from <url> within <n> s`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1548 passed).

## Open
- SQL path: already maps timeouts to `connect timeout` (tokio timeout), no raw os error; left unchanged.

KANBAN-DONE Y-10
