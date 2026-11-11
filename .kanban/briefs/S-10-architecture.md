# Review brief S-10 — facet: architecture

You review ONE facet of card S-10. You do not fix anything; you do not commit.

## The card
## Story

As a user on Linux or WSL without a Secret Service, I want to connect anyway by typing the password, so that the app works there without storing secrets in a file.

## Scope

- `src/ui/app/connection.rs` + a small password dialog (new `src/ui/password_prompt.rs`)

## Out of scope

- any file-based secret store

## Acceptance criteria

- [ ] when reading the keychain fails, connect opens a modal `Password for <profile>` (masked, Enter = connect, Esc = cancel) with the note `Not stored: no keychain on this system`; the password is kept in memory for this run only and used for reconnects (tested with a failing fake keychain)
- [ ] saving a profile with a password while the keychain fails says `Password not stored: no keychain on this system` and saves the rest (tested)
- [ ] with a working keychain nothing changes (existing tests pass)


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

# S-10 review — architecture, round 2

Checks: fmt, clippy -D warnings, tests all pass.

Round-1 findings:
- Stale/wrong typed password: fixed (cleared in `connect_failed`, on profile save with password, on delete).
- Stale `profile_error`: fixed (cleared in `answer_password`).
- Prompt open on profile delete: fixed.
- Unused `PartialEq`: fixed.
- **NOT fixed** — src/ui/password_prompt.rs:38 — `egui::Id::unique(MODAL)` still mints a new id every frame; the const doc ("so its state survives across frames") is false, and egui memory gains an entry per frame while the prompt is open. Replace with `egui::Id::new(MODAL)`.

No new defects from the fixes.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
