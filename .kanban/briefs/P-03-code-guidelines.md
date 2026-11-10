# Review brief P-03 — facet: code-guidelines

You review ONE facet of card P-03. You do not fix anything; you do not commit.

## The card
## Story

As a user with sensitive client connections, I want a per-profile switch that only allows local AI providers, so that their schema and data never reach a cloud model.

## Scope

- `src/store/profiles.rs`: `Profile.ai_local_only`, stored and loaded, test
- `src/ui/profiles.rs`: checkbox `AI: local providers only` in the form
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- enforcing it (P-31)

## Acceptance criteria

- [ ] `ai_local_only` round-trips through `save_profile` / `profiles()`
- [ ] the form shows and edits it; a new profile starts with it off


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
