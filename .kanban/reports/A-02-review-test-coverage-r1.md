# A-02 review — test-coverage (round 1)

Ran `cargo test -q`: pass (live tests ignored, not run here).

Findings:

- src/db/worker.rs `loses_connection` (new) — no test at all, not even a pure one. The Io/Protocol/Tls vs Server split is the core of the fix; a bug that adds `Error::Server` (drops the connection on every failed statement) or removes `Io` passes everything that runs without a server. The only coverage is one live test that hits `Protocol`. Add a unit test over constructed `Error::Io`, `Error::Protocol`, `Error::Server`/other (negative case) — cheap, no server needed.
- tests/live.rs `a_protocol_error_drops_the_connection_and_reports_disconnected` — only the `Protocol` branch and only the main-batch stream error (`QueryError::Driver` arm) are exercised. Untested: the `Io` branch (e.g. proxy closes the socket mid-query), and the `lost = loses_connection(..)` assignments after BEGIN TRANSACTION, plan-request on, plan-request off, and ROLLBACK. The `!lost` guards on the plan-off and rollback drains are unpinned: removing them would send more commands on a dead client and still pass. Needs at least a read-only (guarded) profile variant of the proxy test, and an Io variant.
- tests/live.rs same test — does not assert `QueryFailed` precedes exactly one `Disconnected` with nothing between (second `recv_timeout` takes the next event, but a duplicate `Disconnected` or a later stray event is never checked). Minor; add a silence check (`SILENCE`) after.
- tests/live.rs same test — corruption is timed by `sleep(STARTED)` against a 5 s `WAITFOR`; if the query had not started on the server by then the corrupt header lands elsewhere (still a protocol error, so it still passes). Acceptable, but the test cannot tell which phase failed.
- src/conn/config.rs `to_tiberius_sets_no_command_timeout` — fine for the config; but nothing proves the worker's connect path (worker.rs:516) uses it other than the live 40 s test. Adequate given the live test; no action.
- Criterion 2 "next run reconnects or says lost": covered by the "not connected" assertion. No finding.

VERDICT: rework
KANBAN-DONE A-02
