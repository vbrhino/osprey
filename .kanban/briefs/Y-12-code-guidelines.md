# Review brief Y-12 — facet: code-guidelines

You review ONE facet of card Y-12. You do not fix anything; you do not commit.

## The card
## Story

As a user with several PCs, I want to export my connection profiles and import them elsewhere, so that I set them up once.

## Scope

- export selected profiles to a file
- optional passwords sealed with an export password
- import with preview and per-profile skip/replace/keep both
- passwords into this PC's chosen store

## Out of scope

- sync or cloud
- settings, history, favorites, AI keys

## Acceptance criteria

- [ ] test: export then import into an empty store yields equal profiles (all fields but id)
- [ ] test: the file without passwords contains no password; with passwords no password appears in plain text and a wrong export password opens nothing
- [ ] test: a tampered sealed block is rejected and changes nothing
- [ ] test: import with 'skip' leaves an existing profile untouched, 'replace' overwrites it, 'keep both' adds '<name> (2)'
- [ ] test: a read-only profile imports read-only
- [ ] kittest: export dialog with Include passwords asks the export password twice and refuses a mismatch
- [ ] kittest: importing a file with passwords into a vault store writes them to the vault; connecting needs no prompt (live SQL)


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
