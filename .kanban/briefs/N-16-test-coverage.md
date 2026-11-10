# Review brief N-16 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# N-16 review — test-coverage (r1)

Checked: `git diff build...HEAD` (only `src/ui/explorer.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` green; 6 explorer tests pass.

## Findings

- `src/ui/explorer.rs:433` — `contains_ignore_case` (filter AC) has no test. It is a hand-rolled char-by-char matcher, not a `to_lowercase().contains()`, so it is the code most likely to be wrong: match not at index 0 (`"Orders"` / `"der"`), case mix (`"ORDERS"` / `"orders"`), needle longer than haystack, partial prefix match followed by a later full match (`"aab"` / `"ab"`), non-ASCII (`"Ärger"` / `"ä"`). Swapping the `(Some(_), None) | (None, None)` arm for `(Some(_), None)` alone, or returning on the first mismatching start, passes every current test. Add a table test on `contains_ignore_case` (or on `Explorer::matches` with `filter` set, which also pins "empty filter matches all").
- `src/ui/explorer.rs:419` — `is_favorite` has no test. It decides `★` label and `★ Favorite` vs `Remove favorite` (→ which `ToggleFavorite` the user means). A bug comparing name only (ignoring schema) or ignoring database stars `sales.Orders` when only `dbo.Orders` is starred; nothing catches it. One test: same name, other schema → false; other database → false; exact → true.
- `src/ui/explorer.rs:505,571,600` — "`apply` stores the items" is never asserted: tests only check the `bool` and that `request` returns `None` afterwards. An `apply` that stores `Loaded::Ready(Vec::new())` or the items of the wrong event passes. Assert the stored items (the test module can read `explorer.loaded.get(&node)`), e.g. `Ready(items)` with `items == [Orders]`.
- `src/ui/explorer.rs:607` — reset test covers a *loaded* node only. "forgets every … pending request" is untested: a `reset` that drops `Ready` entries but keeps `Loading` passes. Add: request node → reset → `request(node)` is `Some` with a new id, and the pre-reset answer to that id returns false.
- `src/ui/explorer.rs:387` — the `Copy name` text (`[schema].[name]`, AC) is built inline inside the context-menu closure, so it cannot be tested; a `]` in schema/name is the same injection risk `select_top_sql` guards against. Extract a pure `qualified_name(schema, name)` (or reuse with `select_top_sql`) and test it with `a]b`.

## Not findings

- `request`/`apply` id and staleness edge cases (loading, loaded, failed retry with new id, unknown id, other node, non-explore event, stale failure leaving the node loading) are each pinned by a test that fails on the obvious bug.
- `select_top_sql` test covers bracketing and `]` doubling in all three parts.
- Tree shape, bold current DB, menus, double-click: drawing code, exempt.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
