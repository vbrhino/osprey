# Review brief N-07 — facet: code-guidelines

You review ONE facet of card N-07. You do not fix anything; you do not commit.

## The card
## Story

As the UI, I want commands to explore the catalog and switch database, and events that report the current database, so that the explorer and the history can follow the server.

## Scope

- `src/db/protocol.rs`: new `Command` and `Event` variants
- `src/db/worker.rs` and `src/ui/session.rs`: only the match arms needed to compile (worker: `Explore`/`UseDatabase` answer `ExploreFailed`/`UseFailed` with message `"not implemented"`; session: new events change nothing)

## Out of scope

- worker behaviour (N-08, N-09)
- session behaviour (N-15)

## Acceptance criteria

- [ ] `Command` and `Event` match `architecture.md` exactly
- [ ] `cargo test -q` stays green with the placeholder arms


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
