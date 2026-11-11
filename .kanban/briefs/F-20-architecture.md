# Review brief F-20 — facet: architecture

You review ONE facet of card F-20. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to find every proc, view or column that mentions a word, so that impact analysis is one search.

## Scope

- palette mode `Search everywhere`: names, column names and `sys.sql_modules.definition LIKE` across chosen databases; Enter opens the definition at the match

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind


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

# F-20 review — architecture (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green. No Cargo.toml / lib.rs / mod.rs change. Threading rules hold (DB thread owns the client, `std::sync::mpsc`, UI sends one `Search` per database and never blocks).

Note: `architecture.md` lists no F-20 signatures, so there is nothing to diff against. The new public items (`MatchIn`, `SearchHit`, `search_query`, `search`, `Command::Search`, `Event::Search*`, `Editor::reveal`, `Explorer::databases`, palette methods) are all needed. Edits outside the brief's boundaries (`protocol.rs`, `worker.rs`, `editor.rs`, `explorer.rs`, `session.rs`) are unavoidable for a new command and for "open at the match".

## Findings

1. src/ui/app.rs:972-988, src/ui/palette.rs:126-131 — a search keeps running when the palette closes without Esc (Enter/click `OpenHit`) or is reopened (Ctrl+P / Ctrl+Shift+F: `Palette::open()` sets `everywhere = None`, no `CancelSearch`). `App::everywhere` stays `Some`, so the remaining databases are still scanned (LIKE over every `sql_modules.definition`) on a shared server, with the results thrown away. Violates "cancel stops the rest". Fix: `OpenHit` calls `cancel_everywhere()`; `Search` start cancels/replaces cleanly; emit `CancelSearch` whenever the palette leaves everywhere mode while `searching`.
2. src/ui/app.rs:980-987 — `OpenHit` uses `sync_active_tab()` for the profile, but the hit came from `Run.profile_id`. After switching connection tab mid-search the definition is requested on the wrong connection (wrong server, or "not found"). Fix: carry/keep the run's profile id with the hits (or cancel the search on tab switch).
3. src/ui/app/everywhere.rs:21-27 — `all_databases` silently falls back to the current database when the explorer has not listed databases yet; the user sees a single-database search under an ticked "All databases". Minor: show it or load the list first.
4. src/ui/palette.rs:262 / `Everywhere.hits` — `hits` grows unbounded; only the display is capped at `HIT_LIMIT`. A broad term across all databases holds every hit in memory and silently hides everything past 200 with no "more" indicator. Cap the stored vec or show the count.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
