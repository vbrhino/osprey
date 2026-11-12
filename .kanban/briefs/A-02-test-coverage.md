# Review brief A-02 — facet: test-coverage

You review ONE facet of card A-02. You do not fix anything; you do not commit.

## The card
## Story

As a developer running a long report query, I want it to run until it ends or I cancel, so that a 40-second query does not break my connection.

## Scope

- `Config::command_timeout` owned by the app (none by default; cancel is the way out)
- after a driver error that poisons the client, the worker drops the socket and reports `Disconnected`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `SELECT 1 WAITFOR DELAY '00:00:40' SELECT 2` (writable profile) returns both rows
- [ ] live: after a forced protocol error the next run reconnects or says the connection was lost; never `left out of sync` forever


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
