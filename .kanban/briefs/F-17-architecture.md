# Review brief F-17 — facet: architecture

You review ONE facet of card F-17. You do not fix anything; you do not commit.

## The card
## Story

As a Java developer, I want to paste a Hibernate query with its binds and run it, so that debugging a JPA query takes seconds.

## Scope

- `?`, `:name`, undeclared `@name` prompt for values (remembered per query) and are sent as quoted literals
- `Paste with binds` turns `binding parameter [1] as [VARCHAR] - [x]` / p6spy logs into runnable SQL

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `?` inside a string is not a parameter (tested with the lexer)
- [ ] a Hibernate snippet with three binds becomes one runnable statement (tested)
- [ ] NULL and dates typed correctly; the gate checks the final text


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
