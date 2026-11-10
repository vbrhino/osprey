# Review brief N-18 — facet: architecture

You review ONE facet of card N-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a panel listing my earlier queries on this database, newest first with favorites on top, searchable, so that I can load, re-run or star a query in one click.

## Scope

- `src/ui/history.rs`: `HistoryAction`, `HistoryPanel`, `preview`, `relative_time`, tests

## Out of scope

- loading entries (the app calls the store on context or filter change)

## Acceptance criteria

- [ ] `preview` collapses whitespace runs (newlines included) to one space, trims, and cuts at `max_chars` characters (not bytes) with `…`
- [ ] `relative_time`: < 1 min `just now`, < 1 h `N min ago`, < 24 h `N h ago`, < 7 d `N d ago`, else `YYYY-MM-DD` (UTC); a future time reads `just now`
- [ ] a filter box on top; editing it returns `FilterChanged` (the app reloads with `filter()`)
- [ ] each row: `★`/`☆` toggle (→ `SetFavorite`), the preview (hover: full SQL), run count and relative time; click → `Load(sql)`, double-click → `Run(sql)`, context menu `Delete` → `Delete(id)`
- [ ] an empty list says `No queries yet on this database`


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

# N-18 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/history.rs` (`ui/mod.rs` already had `pub mod history`). Public items match `architecture.md` exactly (`HistoryAction`, `HistoryPanel::{new, filter, set_entries, show}`, `preview`, `relative_time`); extra `Default` impl is the clippy `new_without_default` companion, not new surface. No store call, no channel, no blocking work in `show`; previews are computed once in `set_entries`, not per frame. `chrono`/`egui` already in `Cargo.toml`. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (197 passed).

## Findings

- `src/ui/history.rs:14-18,128` — star glyphs inverted: a starred entry shows `☆` (hollow), an unstarred one `★` (filled). `architecture.md` "Window layout" draws the favorite history row as `★ SELECT …`, and `ui/explorer.rs:463-466` marks starred objects with `★`. The user sees favorites as the hollow ones, opposite to the explorer panel next to it. Fix: favorite → `★`, not favorite → `☆` (rename constants to what they show, e.g. `STARRED`/`UNSTARRED`).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
