# Review brief A-02 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
