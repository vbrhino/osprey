# Review brief P-31 — facet: architecture

You review ONE facet of card P-31. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the AI panel next to my editor, fed with the current tab's context, respecting each profile's local-only rule, so that AI help is one click away and never crosses the line I set.

## Scope

- `src/ui/app.rs`: AI thread, panel, settings window, enforcement, tests

## Out of scope

- HTTP providers, tool loop (later)

## Acceptance criteria

- [ ] the right side panel has two tabs: `History`, `AI`; a `Settings` button in the connection bar opens the settings window
- [ ] a request builds `ContextInput` from the active tab (SQL, selection, last error, its first result set, the catalog of the current database), `build`s, `prompt`s and sends `AiCommand::Run`
- [ ] a profile with `ai_local_only` lists only `local` providers; a request with a non-local provider on such a profile is refused before anything runs (tested)
- [ ] `include results` is passed through; without it the context holds no rows (tested by inspecting the prompt sent on the test channel)
- [ ] `Insert` inserts at the cursor, `Replace` replaces the editor text, `Run` replaces and runs through the normal gate
- [ ] the AI thread is shut down on exit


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

# P-31 review — architecture (r1)

Scope checked: `git diff build...HEAD` (src/ui/app.rs, new private submodule src/ui/app/ai.rs, app/view.rs, app tests).
No `Cargo.toml`, `lib.rs`, `mod.rs` or other-module changes. Public signatures of `ui/app.rs` unchanged; AI thread via
`ai::runner::spawn`, `std::sync::mpsc` only, UI drains `try_recv()` per frame, `Shutdown` sent in `on_exit`.
The `app/ai.rs` submodule follows the existing `app/{connection,run,view,…}.rs` split; not a finding.
`cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (604 passed).

## Findings

- `src/ui/app/ai.rs:112` and `src/ui/app/ai.rs:132` — the last error comes from `self.session.status`, not from the
  active tab's `Tab::status` (`src/ui/tabs.rs:35`, which `app.rs:465` sets per tab). — The tab owns its query outcome;
  the session status is the last query of *any* tab. Fail on tab A, switch to tab B, ask AI: the prompt pairs B's SQL
  with A's error and `Fix error` is enabled on B. Breaks AC "builds `ContextInput` from the active tab (… last error …)".
  The test `tests/ai.rs:213` seeds `session.status` directly, so it cannot catch this; it should set the tab's status
  and assert another tab's failure does not leak.
- `src/ui/app/ai.rs:112-115` re-implements `last_error()` (same file, :131) inline; `src/ui/app/ai.rs:28-31` and
  `:60-63` compute `local_only` twice. — Two copies of the rule that gates what reaches a provider can drift; one
  helper each (`fn ai_local_only(&self) -> bool`, call `last_error()`) keeps the enforcement and the listing on one source.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
