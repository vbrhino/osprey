# Review brief M-07 — facet: architecture

You review ONE facet of card M-07. You do not fix anything; you do not commit.

## The card
## Story

As the UI, I want a background thread that owns the SQL Server connection and talks to me only via channels, so that connecting never freezes the window.

## Scope

- `src/db/worker.rs`: `WorkerHandle`, `spawn`, the command loop, connect/disconnect/shutdown, a stub `execute`

## Out of scope

- running queries (M-08: leave `execute` as a stub that sends `QueryFailed { message: "execute: not implemented" }`)
- cancel, reconnect, pooling

## Acceptance criteria

- [ ] `Connect` to a closed port (127.0.0.1:1) yields `ConnectFailed` within 5 s
- [ ] `Execute` while not connected yields `QueryFailed` with the same `query_id` and message `not connected`
- [ ] `notify` is called once after every event sent
- [ ] `Shutdown`, or dropping the `commands` sender, ends the thread: `events.recv()` then returns `Err`
- [ ] on connect success the thread sends `Connected { server }` with the first line of `SELECT @@VERSION` (checked live by the overseer)
- [ ] connect has a 10 s timeout → `ConnectFailed { message: "connect timeout" }`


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
