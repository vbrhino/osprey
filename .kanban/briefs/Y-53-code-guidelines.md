# Review brief Y-53 — facet: code-guidelines

You review ONE facet of card Y-53. You do not fix anything; you do not commit.

## The card
## Story

As a user with many connections open, I want the frame cost not to grow with string copies per link, so that twenty links feel like one.

## Scope

- `show_panels` hands the trees borrowed `&str` database names instead of a per-frame `HashMap<i64, String>`
- the connection bar borrows server and database names instead of cloning them per frame

## Out of scope

- worker threads

## Acceptance criteria

- [ ] perf: 50 links open, idle frame p95 ≤ 1 ms
- [ ] test: drawing 10 frames with 20 links allocates no `String` for link state (a counting allocator in the test, or a debug counter on the clone sites)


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
