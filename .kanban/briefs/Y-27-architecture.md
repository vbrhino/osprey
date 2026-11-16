# Review brief Y-27 — facet: architecture

You review ONE facet of card Y-27. You do not fix anything; you do not commit.

## The card
## Story

As a user who works in the same handful of tables every day, I want a `Recent` branch per database with the tables I opened last, so that I reach them in one click.

## Scope

- store migration 9 `recent_objects`; `Store::recent_objects` / `Store::touch_object`
- a table or view opened (rows, New query, Script as, palette Enter) is touched
- branch `Recent` above `★ Favorites` in each database: the 10 most recent, with their age (`today`, `yesterday`, `3 d`)

## Out of scope

- recents for procedures/functions
- syncing across machines
- clearing recents (a later card if asked)

## Acceptance criteria

- [ ] store test: touching `dbo.Contract` twice keeps one row with count 2 and the later time; the list is newest first, capped at the limit asked; another server sees none
- [ ] store test: migration 9 on a v8 file keeps its rows; `user_version` 9
- [ ] app test: opening a table tab, a New query on a table and a palette Enter on a table each touch it once
- [ ] kittest: `Recent` shows above `★ Favorites` with the newest first and its age; clicking one opens its rows like a tree click; no `Recent` row when the list is empty
- [ ] a store write that fails does not stop the table from opening (said where favourites say theirs)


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

# Y-27 review — architecture (r2, re-review)

fmt, clippy -D warnings, tests (1669) green.

## r1 findings
1. "Script as" not touching — FIXED. `show_script` touches on `ScriptSubject::Table` only, routines skipped, touch after the script succeeded. Tests added in tests/recents.rs.
2. `sync_active_tab()` side effect on palette path — left as is (flagged as taste in r1, consistent with the `Definition` arm); not a defect.

## New defect from the fix
- src/ui/explorer.rs:~1366 `age_text` — the commit removed `.max(0)`, but the doc says "a store clock ahead of this one reads as `today`". `saturating_sub` does not clamp negatives: if `then_ms` is ≥ 2 days ahead of `now_ms`, `days` is negative and the arm `days => format!("{days} d")` prints e.g. `-2 d`. (Under one day ahead, integer division truncates to 0 → `today`, so only the multi-day skew breaks.) Doc and behaviour disagree. Fix: restore `.max(0)` (or `days if days <= 0`), and add a test for a then-moment 3 days ahead.

Other r2 changes (shared `DAY_MS` via `pub(crate)` in ui/history.rs, `Cow` return, `clone` removal in `touch_recent`, tie-break test) are fine; the one-line visibility change in history.rs is a reuse, not scope creep.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
