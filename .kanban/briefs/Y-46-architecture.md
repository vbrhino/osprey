# Review brief Y-46 — facet: architecture

You review ONE facet of card Y-46. You do not fix anything; you do not commit.

## The card
## Story

As a user who returns to the same index, I want the columns, filters and sort I chose kept, so that the index opens the way I left it.

## Scope

- a store migration (next number): `index_views (server_name, index_name, view_json, updated_at)`, PK (server, index)
- the index tab saves hidden/ordered columns, filters and sort on change (debounced 1 s); opening the index restores them
- `Reset view` in the tab's menu deletes the row and opens the default

## Out of scope

- sharing views
- views for SQL tables

## Acceptance criteria

- [ ] store test: a view round-trips; the migration on a file of the previous version keeps its rows
- [ ] kittest: hide `customer_id`, filter `status = paid`, close and reopen the index: both are back
- [ ] kittest: `Reset view` shows every column and no filter
- [ ] a store write that fails does not stop the tab (said where favourites say theirs)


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

# Y-46 review — architecture, round 1

Clippy `-D warnings` clean. Store/migration/signature shape matches the card; no Cargo.toml/lib.rs change.

## Findings

1. src/ui/app/views.rs:~190 (`save_index_views_when_due`) — not a debounce, a periodic flush. `written` is reset every second regardless of pending; a change after >1 s idle is written on the next frame, and the doc ("hiding three fields in a row gets one write") is wrong: the first hide writes at once, later ones follow. Card says "debounced 1 s". Fix: stamp the time of the last change in `mark_index_view`, write when `now - last_change >= SAVED_AFTER`.
2. src/ui/app.rs:989 (`on_exit`) — pending index views are not flushed (`save_tabs` is). A change made <1 s before closing the window is lost; same for closing the tab (pending is keyed per index so it survives, but the window close drops it). Flush `pending` in `on_exit`.
3. src/ui/app/search.rs:111 `active_types` vs src/ui/app/views.rs:424 `index_types` — the same "view types + tree listing + own listing" merge written twice, with different precedence (search.rs: own listing only when tree has none; views.rs: own overrides tree). Over-duplication and a latent inconsistency; one helper should serve both.
4. src/ui/app/views.rs `IndexViews.layout/types` — entries by tab id are never removed when a tab closes (only on Reset). Small leak; also stale if a tab id is reused after restore. Drop them where tabs close.
5. src/ui/app/views.rs `load_index_view` — `saved`/`types` for the view are set only when a view exists, but `Layout` is cloned from the view twice (view kept in `saved` plus layout/types copies): three copies of the same state (`layout`, `types`, `saved`, `pending`). Acceptable, but `Layout` + `IndexView.columns/hidden` duplicate the same two fields; consider IndexView holding `Layout`-like data once.

## Notes (no action)
- Store → `es::index_query::IndexView` dependency is the only store→es edge (other store modules use conn/engine/model); acceptable but keeps `IndexView` JSON hand-rolled with `Value`; fine without serde derive.
- Store write runs on the UI thread, like `save_tabs`; small single-row upsert, consistent with existing practice.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
