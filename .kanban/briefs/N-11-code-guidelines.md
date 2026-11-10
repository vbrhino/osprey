# Review brief N-11 — facet: code-guidelines

You review ONE facet of card N-11. You do not fix anything; you do not commit.

## The card
## Story

As a user with credentials for several clients and environments, I want my connection profiles saved by folder and environment, so that I pick a connection instead of typing it, and no password ever lands in the file.

## Scope

- `src/store/profiles.rs`: `Environment`, `Profile`, the three `Store` methods, tests

## Out of scope

- passwords (N-12)
- UI (N-17)

## Acceptance criteria

- [ ] `save_profile` with `id: None` inserts and returns the new id; with `Some(id)` updates that row and returns it
- [ ] the password is never written: after saving a profile whose `cfg.password` is `secret`, no column of the file contains `secret`, and `profiles()` returns it empty
- [ ] `profiles()` round-trips every other field (folder, name, environment, host, port, database `None` and `Some`, user, trust_cert, encrypt, read_only)
- [ ] `profiles()` is ordered by folder, then environment (`Local` … `Production`), then name
- [ ] `Environment::label` / `parse` round-trip the five labels `local dev tst acc prod`; an unknown label in the file loads as `Production` (the safe guess)
- [ ] `delete_profile` removes the row; deleting a missing id is Ok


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
