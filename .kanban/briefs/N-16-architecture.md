# Review brief N-16 — facet: architecture

You review ONE facet of card N-16. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a tree of databases, schemas, tables, views, procedures, functions and columns that loads as I expand it, with my starred tables on top of each database, so that I discover a schema like in any DB manager.

## Scope

- `src/ui/explorer.rs`: `ExplorerAction`, `Explorer`, `select_top_sql`, tests

## Out of scope

- sending commands (the app does)
- search across the whole catalog (deferred)
- DDL scripting (deferred)

## Acceptance criteria

- [ ] `request(node)` returns `Some(Command::Explore { request_id, node })` with a new id for a node neither loaded nor loading, `None` otherwise
- [ ] `apply` stores the items of an `Explored` whose `request_id` is the one pending for that node and returns true; a stale or unknown id returns false and changes nothing
- [ ] `ExploreFailed` marks the node failed (shown in red, retried by collapsing and expanding again: `request` allows a failed node)
- [ ] `reset` forgets every node and pending request
- [ ] tree: databases → `★ Favorites` (when the database has any) + schemas → `Tables`/`Views`/`Procedures`/`Functions` → objects → columns (tables and views only), each level requested on first expand
- [ ] the current database is drawn bold; a database's context menu has `Use database` (→ `Send(Command::UseDatabase)`)
- [ ] a table or view row: double-click → `InsertSql(select_top_sql(..))`; context menu `Select top 1000`, `Copy name` (`[schema].[name]` to the clipboard), `★ Favorite`/`Remove favorite` (→ `ToggleFavorite`)
- [ ] a filter box above the tree hides loaded objects whose name does not contain the filter (case-insensitive)
- [ ] `select_top_sql` quotes every part with `quote_ident`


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

# N-16 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/explorer.rs` (`pub mod explorer;` already in `ui/mod.rs`). Public surface matches `architecture.md` exactly (`ExplorerAction`, `Explorer::{new,reset,request,apply,show}`, `select_top_sql`). No new deps, traits or generics; no threading or channel code. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass.

## Findings

- `src/ui/explorer.rs:162-165` with `:80-89` — a failed node is asked for again **every frame while its header stays open**, not on collapse + expand. `show_children` runs every frame for an open node and calls `request`, which accepts `Failed`. So `Failed` turns back into `Loading`, another `Explore` goes out, the answer fails again, and the loop repeats at DB round-trip speed. Each event repaints the UI (`notify`), so the loop never stops. Why it matters:
  - It breaks the AC ("retried by collapsing and expanding again").
  - It breaks the performance rule "Explorer nodes load once on first expand".
  - The DB thread has one client and runs one command at a time (architecture §Threads), so the stream of `Explore`s queues in front of the user's `Execute`s.
  - The red error barely shows before it flips back to "loading…".
  - Fix: only re-request a failed node on a real expand transition. Either track open/closed (e.g. `CollapsingHeader::show(..).openness` / `body_returned`) and request only when a node becomes open, or clear `Failed` entries on collapse so the next expand requests again. Add a test that a `Failed` node does not re-request without a collapse.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
