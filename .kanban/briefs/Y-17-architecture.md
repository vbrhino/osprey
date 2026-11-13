# Review brief Y-17 — facet: architecture

You review ONE facet of card Y-17. You do not fix anything; you do not commit.

## The card
## Story

As a user adding a Redis or ES connection, I want a clearly labelled TLS option with a sensible default, so that a plain server connects.

## Scope

- labels per kind
- defaults per kind for new profiles
- trust-cert only with TLS

## Out of scope

- TLS negotiation

## Acceptance criteria

- [ ] kittest: a new Redis profile shows `TLS` unchecked and no trust-cert box
- [ ] kittest: a new ES profile with host `https://x.example.test` has TLS checked, with `http://` unchecked
- [ ] kittest: a new SQL profile shows `Encrypt connection (TLS)` checked
- [ ] kittest: editing a saved Redis profile with encrypt=true keeps it checked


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

# Y-17 review — architecture, r1

Scope ok: only `src/ui/profiles.rs` + one label in `test_connection.rs`; no public signature, module, Cargo or threading change. fmt, clippy -D warnings, tests (1590) pass.

Findings:
- src/ui/profiles.rs:127-129 — `ProfileForm::new` overwrites `cfg.encrypt` for every `id.is_none()` profile, but `TreeAction::Duplicate` (src/ui/app/connection.rs:545-547) also hands in a copy with `id = None`. Duplicating a saved Redis/ES profile with TLS on silently drops TLS; duplicating a SQL profile with encrypt off silently turns it on. The default belongs to the New path only (`new_profile` in connection.rs:683), or the form must tell New from Duplicate. Real defect: a duplicate stops matching its source. No test covers it.
- src/ui/profiles.rs:313-319 — the trust box is only hidden when TLS is off; `trust_cert` keeps its value and is saved. `new_profile` starts with `trust_cert: true`, so a new Redis/ES profile saves `trust_cert=true, encrypt=false`, and ticking TLS then shows "Trust server certificate" already ticked (insecure TLS by default). Card says "trust-cert only with TLS": clear `trust_cert` when TLS is unticked (or default it false for Redis/ES). Minor.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
