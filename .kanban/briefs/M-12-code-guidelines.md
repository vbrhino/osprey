# Review brief M-12 — facet: code-guidelines

You review ONE facet of card M-12. You do not fix anything; you do not commit.

## The card
## Story

As the app, I want all event handling in a pure reducer, so that the UI logic is tested without a window and stale events of an earlier query can never corrupt the current results.

## Scope

- `src/ui/session.rs`: `Status`, `Session`, tests

## Out of scope

- egui code
- column widths (the app caches those)

## Acceptance criteria

- [ ] `start_query` increments `query_id`, clears `sets`, sets `Running { rows: 0 }` and returns the new id
- [ ] events whose `query_id` is not the current one change nothing
- [ ] `ResultStarted` creates the set at `set_index`; `Rows` appends to that set and adds to `Running.rows`
- [ ] `QueryDone` → `Done { rows, elapsed }`; `QueryFailed` → `Failed(message)` and keeps the rows already received
- [ ] `Connected` sets `server` and clears `connect_error`; `ConnectFailed` sets `connect_error`; `Disconnected` clears `server` and, if a query was running, sets `Failed("disconnected")`
- [ ] an `append` `CapacityError` sets `Failed("result too large")`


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
