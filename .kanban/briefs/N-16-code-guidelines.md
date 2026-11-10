# Review brief N-16 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-16 review — code-guidelines (r1)

Scope: `git diff build...HEAD` → `src/ui/explorer.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: all green. No `#[allow(..)]`, no dead code.

## Findings

- `src/ui/explorer.rs:310-317` — `show_object` builds `Node::Columns` (3 `String`s) and clones it for `id_salt` (3 more) for **every visible table/view row, every frame**, open or collapsed. An open `Tables` branch with 2 000 tables costs ~12 000 `String` allocations per frame — the hot path the facet names. Fix: `id_salt(("columns", database, schema, name))` (borrowed tuple, as `show_schema` already does at :278) and build the `Node` inside the `.show` closure, which only runs when the header is open.
- `src/ui/explorer.rs:281-288` — same pattern per open schema: 4 × `Node::Objects` (2 `String`s each) plus a clone each, every frame. Same fix.
- `src/ui/explorer.rs:225-230` — same per database row: `Node::Schemas` built and cloned every frame, open or not. Same fix.
- `src/ui/explorer.rs:80-87, 163` — `request(node: Node)` takes ownership, so `show_children` clones the node every frame for every open node only to have `request` return `None` almost always. Take `&Node` and clone only on the insert path (the `Command::Explore` needs one owned copy, the map key another).
- `src/ui/explorer.rs:99-111` — `apply` clones `node` and the whole `items` vec before checking whether the answer is awaited; a stale answer is deep-copied and dropped. Check `matches!(self.loaded.get(node), Some(Loaded::Loading(p)) if *p == request_id)` on the borrowed fields first, then clone.
- `src/ui/explorer.rs:251` — `show_starred` takes `&mut self` but only calls `self.matches`; `&self` says what it does. (nit)

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
