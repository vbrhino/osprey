# A-02 implement r2

Rework of the test-coverage findings (r1); code-guidelines comment finding fixed too.

## Changed
- `src/db/worker.rs` (tests only): `only_a_broken_socket_or_answer_loses_the_connection` — `Io`, `Protocol`, `Tls` lose; `Conversion`, `Encoding`, `Utf16` keep. `Error::Server` cannot be built outside tiberius (`TokenError` fields are `pub(crate)`); the existing live tests that run on after a failed batch pin that side. Note: the brief says "no tests of private helpers"; added because the reviewer asked for it explicitly.
- `tests/live.rs`:
  - `corrupting_proxy` → `breaking_proxy(Break::{Header, Close}, trigger)`; helpers `behind_proxy` and `break_and_expect_lost` (lost message → exactly one `Disconnected` → `SILENCE` → next run `not connected`).
  - `a_protocol_error_drops_the_connection_and_reports_disconnected`: now via the helper (adds the silence check); comment rewritten as current truth.
  - New `a_closed_socket_drops_the_connection_and_reports_disconnected`: `Io` branch (proxy closes both sockets mid-WAITFOR).
  - New `a_lost_read_only_plan_query_sends_no_plan_off_and_no_rollback`: read-only profile, actual plan of a silent slow `COUNT_BIG` cross join (WAITFOR is refused by the gate), broken header → message names neither plan request nor rollback.
- Mutation checks run: removing the `!lost` guards fails the read-only plan test; dropping `Io` from `loses_connection` fails the closed-socket test.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1044 lib tests, 0 failed).
- `cargo test --test live -- --ignored --test-threads=1` (127.0.0.1:14330) → 51 passed, 0 failed.

## Open
- `lost` set after BEGIN TRANSACTION / plan-on failures: not pinned live (the break cannot be timed into those sub-ms round trips reliably).
- Explore / Definition / LoadCatalog / Health / UseDatabase / `report_context` still keep the client after an Io/Protocol error (helpers return `String`; architecture review: follow-up card). With no command timeout the driver no longer poisons by itself; the next Execute drops a broken client.
- `.kanban/architecture.md:61` "timeouts are deferred": overseer's to update.
- Code-guidelines minor: four `lost = …; failed = …` sites in `execute` left as is (taste).

KANBAN-DONE A-02
