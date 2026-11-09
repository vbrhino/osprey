# M-15 review — test-coverage (r1)

Scope: `git diff build...HEAD` (93b6aa9), `tests/live.rs` only. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (88 unit + 2 integration pass; 6 live ignored).

## Acceptance criteria vs. tests

- AC1 "no literal port or host" — a static property of the file; `grep -n '1433\|14330\|127.0.0.1\|localhost' tests/live.rs` → no hits. No runtime test can carry it; none needed.
- AC2 live suite green — overseer-checked; the six live tests are unchanged apart from their `#[ignore]` reason.
- `live_server()` guard (all three vars required, message names them) is test scaffolding. A non-ignored test for it would have to unset process env (`remove_var` is `unsafe` in edition 2024 and races the parallel test harness) to test test code. Not a finding.
- `connected_worker()` now reports `{target}` via `ConnConfig::display_name()`, which is covered by `src/conn/config.rs` unit tests; host/port reaching tiberius is covered by `to_tiberius_addresses_the_configured_host_and_port`.

## Findings

- tests/live.rs:23 — non-blocking: `MSSQL_TEST_HOST=` (set but empty) passes the guard as `Some("")` and is handed to tiberius; the story's intent is "only the server I name". Filtering empty (`.filter(|h| !h.is_empty())`) would close it. Edge case of the guard, not of tested behaviour; no rework.

VERDICT: accept

KANBAN-DONE M-15
