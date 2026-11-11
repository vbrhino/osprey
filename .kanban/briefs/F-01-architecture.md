# Review brief F-01 — facet: architecture

You review ONE facet of card F-01. You do not fix anything; you do not commit.

## The card
## Story

As a developer or DBA, I want named diagnostic queries one keystroke away, so that I see activity and blocking without writing DMV queries.

## Scope

- `src/diag/` (header parser, bundled list via `include_str!`, user dir loader)
- `diagnostics/mssql/activity.sql`, `diagnostics/mssql/blocking.sql`
- palette entries `Diagnostics: <title>` for the active engine

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] header parsed (title, engine, needs, delta-key); a test runs `Kind::check_read_only` on every bundled script and fails on any that is refused
- [ ] choosing `Diagnostics: Activity` opens a tab bound to the active profile titled `Activity` and runs it; on a read-only profile it runs without override
- [ ] activity: session, login, host, program, database, status, command, wait type, wait ms, blocked by, CPU, reads, open tx, statement text, `is_me` (from `sys.dm_exec_sessions`, `sys.dm_exec_requests`, `sys.dm_exec_sql_text`); a `WAITFOR DELAY` in a second session appears (live test on 14330)
- [ ] blocking: head blockers first, waiters indented in a `chain` column (recursive CTE over `blocking_session_id`, sleeping head blockers via `sys.dm_exec_input_buffer`); live test with a held `UPDATE` in a second session
- [ ] a permission error shows `needs <needs>` from the header; a user `.sql` in `<data dir>/diagnostics/mssql/` appears without restart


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
