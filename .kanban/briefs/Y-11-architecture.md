# Review brief Y-11 — facet: architecture

You review ONE facet of card Y-11. You do not fix anything; you do not commit.

## The card
## Story

As a user whose profiles have no stored password, I want to save a typed password from the prompt, so that each connection asks only once.

## Scope

- Save in <store> checkbox in the prompt
- write after a successful connect only
- locked vault unlocked once per session

## Out of scope

- store choice dialog
- vault format

## Acceptance criteria

- [ ] kittest: vault store, profile without stored password: type password with Save checked, connect succeeds (live SQL), close and reopen the connection: no prompt; the vault holds the password
- [ ] kittest: a failed connect with Save checked writes nothing to the store
- [ ] kittest: with Save unchecked the password is kept for the session only (reopen: no prompt; new App with the same vault: prompt)
- [ ] kittest: store 'This session only' shows no checkbox
- [ ] kittest: opening three profiles in a row after one vault unlock never shows the unlock modal again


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

# Y-11 review — architecture

Scope: 7 files, all in src/ui (app.rs, app/connection.rs, app/events.rs, app/passwords.rs, password_prompt.rs, tests). No Cargo.toml/lib.rs/mod.rs change. fmt, clippy -D warnings, tests: pass.
Threading: no new thread, channel or blocking call; the write happens on the UI thread at Event::Connected (keychain/vault write, same as the existing edit-profile path).

Findings:
- src/ui/app/connection.rs:239 `save_typed_password` — `save_when_open` is only cleared on connect failure or Connected. If the connect never reaches Connected (user closes the link or the tab before open, or `open_connection` returns early on an already-open link), the flag stays; a later Connected with a stale session password would write it unasked. Low risk (flag is set only with a typed password, same profile), not blocking.
- src/ui/password_prompt.rs:73 — checkbox is also shown when the note is NO_KEYCHAIN (chosen store Os but keychain unusable); the save then fails with PASSWORD_NOT_STORED after connect. Cosmetic, error is surfaced.
- src/ui/app/passwords.rs:186 `save_offer` — store names are string literals here; check they match any existing store-name labels (welcome dialog) to avoid two sources of truth. Taste only.

No over-engineering: one HashSet, one bool in PromptAction, one Option<&str> in the prompt. Vault-locked path reuses AfterUnlock::Save, so unlock stays once per session.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
