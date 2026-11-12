# Review brief F-24 — facet: architecture

You review ONE facet of card F-24. You do not fix anything; you do not commit.

## The card
## Story

As a DBA, I want to end a runaway session from the activity view after a clear confirmation, so that I can unblock others.

## Scope

- Activity row → Kill: dialog with session, login, host, open transactions, statement; Confirm sends `KILL <id>` through the gate

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] refused on a read-only profile without the single-use override (tested)
- [ ] never offered for the app's own session
- [ ] a permission error is shown verbatim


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

# F-24 review — architecture, round 2

fmt, clippy `-D warnings` clean; kill tests pass.

1. Unreachable entry — fixed. `view.rs` dispatches `GridAction::Follow` to `kill_session` via `is_kill_entry` before `follow_link`; no table-tab dependency. New test `clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab` covers a query tab.
2. Positional coupling — fixed. `follow.rs` back to unchanged; `grid_links` builds the list in one place and `is_kill_entry` resolves the same list by label, so dispatch and drawing cannot drift. No new defect.
3. Entry on own-session row — unchanged, still refused after click (grid cannot hide per row inside the card boundary). Not re-raised: previously flagged as an overseer-level AC note, no code change expected here.
4/5. Low items unchanged; not blocking.

No new defect from the fix (`is_kill_entry` takes `&mut self` only for `tabs.active()`; harmless).

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
