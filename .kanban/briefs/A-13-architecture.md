# Review brief A-13 — facet: architecture

You review ONE facet of card A-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output and row counts, so that I see what a script did.

## Scope

- worker collects info messages and per-statement row counts per query; a Messages tab next to the results
- all errors of a batch, not only the first

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `PRINT 'hello'; SELECT 1` shows `hello` in Messages
- [ ] live: an UPDATE under the override shows `n rows affected`
- [ ] two errors in one batch both show


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# A-13 review — architecture (r1)

Gate: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green. Diff touches only worker, event, ui (app/events/view/session/tabs), tests; no Cargo.toml / lib.rs / mod.rs change.

Findings:
- src/engine/event.rs:70 — `Event::BatchError` is a public variant not listed in architecture.md "Messages" (only `Info`, `StatementDone`, `TabMessage::Error` are). Needed in practice (errors must arrive before the stream's `Err`), but the contract is silent — overseer should add it to architecture.md; not a code defect.
- src/ui/app/events.rs:288 — dedup of the failing query's message against `TabMessage::Error` is by text equality. When the worker appends "; the rollback failed too: …" / "; <LOST>" to `failed`, the first error shows twice (once raw, once suffixed). Low impact (extra info, not lost info); acceptable.
- src/ui/app/view.rs:768 — missing blank line between the `}` of the previous match fn and the `/// The messages…` doc comment (next fn is glued). Style only.

Threading: worker emits via `emit` (std mpsc) on the DB thread; UI only consumes in `drain_events`; no blocking added. No extra traits/generics/abstractions; `note` helper and `TabMessage` are minimal.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
