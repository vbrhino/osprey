# Review brief P-04 — facet: code-guidelines

You review ONE facet of card P-04. You do not fix anything; you do not commit.

## The card
## Story

As the UI, I want the commands and events for the override, plans, definitions, completion and cancel, so that the worker and the app cards can be built against them.

## Scope

- `src/db/protocol.rs`: the variants of `architecture.md`
- `src/db/worker.rs`: `WorkerHandle.cancel` (created in `spawn`), placeholder arms: `Explain` → `QueryFailed("not implemented")`, `Definition` → `DefinitionFailed("not implemented")`, `LoadCatalog` → nothing; `Execute` ignores `allow_write` for now
- `src/ui/session.rs`: the new events change nothing
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- behaviour (P-05, P-06, P-08)

## Acceptance criteria

- [ ] `Command`, `Event`, `WorkerHandle` match `architecture.md`
- [ ] `cargo test -q` and the live suite compile and stay green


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
