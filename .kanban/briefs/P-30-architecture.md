# Review brief P-30 — facet: architecture

You review ONE facet of card P-30. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want an AI panel where I ask in plain words or press Explain/Optimize/Format/Fix, see the answer stream in, and put its SQL into my editor with one click.

## Scope

- `src/ui/ai_panel.rs`: `AiPanel`, `AiAction`, tests

## Out of scope

- context building and enforcement (P-31)

## Acceptance criteria

- [ ] a provider combo (default preselected; providers the profile may not use are not listed — the app passes the allowed ones), a multi-line input, buttons `Ask` (Ctrl+Enter in the input), `Explain`, `Optimize`, `Format`, `Fix error` (enabled only with an error), `include results` checkbox (off by default, reset after each request), `Cancel` while running
- [ ] the answer streams in as text; each SQL block (from `sql_blocks` on the text so far) renders as a code box with `Insert`, `Replace`, `Run` buttons
- [ ] `apply` appends only chunks of the current request; `Done`/`Failed` end it (failure shown in red)
- [ ] no providers: the panel says `Configure an AI command in Settings`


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

# P-30 review — architecture, round 1

Scope: `git diff build...HEAD` touches only `src/ui/ai_panel.rs`. Signatures match architecture.md (`running` field replaced by `request_id.is_some()`, fine). No threading, channel or other-module impact. fmt/clippy/tests green.

## Findings

- src/ui/ai_panel.rs:~157 (`presses.ask = ….clicked() || asked_by_key`) — Ctrl+Enter bypasses `usable.ask`: while a request runs (or with blank question), the key still yields `presses.ask`, and `action()` returns `Request` for a non-blank question. Panel then emits a second Request while one runs — the exact case `running_leaves_only_cancel_usable` says must be impossible; `started()` of the second silently replaces the followed id. Fix: `asked_by_key && usable.ask` (still consume the shortcut). Add a test: Ctrl+Enter in focused box with `request_id` set returns None.
- src/ui/ai_panel.rs `Usable`/`Presses` — two identical 6-bool structs; one `[bool; N]` or reuse of `Presses` for both would do. Taste only, not a defect.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
