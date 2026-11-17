# Review brief Y-56 — facet: code-guidelines

You review ONE facet of card Y-56. You do not fix anything; you do not commit.

## The card
## Story

As a user who disconnects during a slow count, I want the count's thread and connection gone too, so that nothing keeps talking to the server after I closed the link.

## Scope

- `db::count::spawn` takes a cancel flag (as the query cancel does); closing the link sets it
- the count's own connection is closed when cancelled; the thread ends within a second

## Out of scope

- the count's SQL

## Acceptance criteria

- [ ] live (14330): a count over a slow query (`WAITFOR DELAY '00:00:05'` in a test view or a CTE) cancelled by closing the link leaves no extra thread after 1 s and no session left on the server (`sys.dm_exec_sessions` for the app's program name)
- [ ] test: a count answer arriving after the link closed is dropped, not shown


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
