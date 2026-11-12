# Review brief A-04 — facet: architecture

You review ONE facet of card A-04. You do not fix anything; you do not commit.

## The card
## Story

As a user of a protected profile, I want its rows never sent to a cloud AI provider, also after the connection closed, so that the local-only promise holds.

## Scope

- `ai_local_only` read from the stored profile of `tab.profile_id`; unknown profile → local-only (fail closed)

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] test: local-only profile, run, disconnect → non-local providers are not listed and a request through one is refused
- [ ] test: a tab whose profile was deleted counts as local-only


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

# A-04 review — architecture (r1)

Checked: `git diff build...HEAD` (src/ui/app/ai.rs, src/ui/app/tests/ai.rs); fmt, clippy -D warnings, tests all pass.

- Scope: only the two files of the card change; no Cargo.toml / mod.rs / lib.rs touched. No new traits, generics or abstractions.
- Rule moved from `active_link().profile` to the stored profile of `tab.profile_id` (`self.profiles`); unknown or absent profile → local-only (`is_none_or`). One source of truth for both listing (`ai_panel`) and refusal (`ask_ai`).
- Threading: no change; refusal still happens before context read / command send, on the UI thread.
- `ai_local_only` now takes `&mut self` only because `Tabs::active()` is `&mut`; callers hoist it to a local to satisfy the borrow. Acceptable, not a defect.
- Both acceptance tests present and exercise the real `ai_frame` / `apply_ai_action` path.

No actionable findings.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
