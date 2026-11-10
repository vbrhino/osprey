# Review brief N-08 — facet: architecture

You review ONE facet of card N-08. You do not fix anything; you do not commit.

## The card
## Story

As a user on a read-only connection, I want the DB thread to refuse writing scripts and undo anything that slipped through, and I want the app to always know which database my queries run in, so that read-only is guaranteed and history lands on the right database.

## Scope

- `src/db/worker.rs`: read-only gate + rollback backstop in `Execute`, context query, `UseDatabase`, tests
- `tests/live.rs`: live tests for the criteria marked (live)

## Out of scope

- `Explore` (N-09)
- UI

## Acceptance criteria

- [ ] the worker keeps `cfg.read_only` of the open connection; it is cleared on `Disconnect` and on a failed connect
- [ ] read-only + refused script: `QueryFailed` with the `Refused` text, and nothing is sent to the server (no batch runs)
- [ ] read-only + allowed script: `BEGIN TRANSACTION` before the batches and `IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION` after them, also after a failed batch; a failing rollback is reported as `QueryFailed` (live: a read-only `SELECT` returns its rows)
- [ ] not read-only: no gate, no transaction (existing behaviour)
- [ ] after a successful connect: `ContextChanged(DbKey)` from `SELECT CAST(SERVERPROPERTY('ServerName') AS nvarchar(128)), DB_NAME()`, sent after `Connected` (live: database is `master` without a database in the config)
- [ ] after every `Execute` and `UseDatabase`: the context query again, `ContextChanged` only when the key changed (live: `USE tempdb` in a script yields `ContextChanged` with `tempdb`)
- [ ] `UseDatabase(db)`: runs `USE <quote_ident(db)>`; failure → `UseFailed { database, message }`; not connected → `UseFailed` with `not connected` (live)
- [ ] read-only blocks a write (live: `SELECT 1 AS x INTO #t` on a read-only connection fails with the gate's message)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
