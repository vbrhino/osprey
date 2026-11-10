# N-16 — implement report (round 1)

## Changed files

- `src/ui/explorer.rs` (only file touched, +651 lines)

## What is in it

- `ExplorerAction { Send(Command), InsertSql(String), ToggleFavorite { database, table } }`,
  `Explorer`, `select_top_sql` — exactly the public signatures of `.kanban/architecture.md`, nothing public added.
- State: `loaded: HashMap<Node, Loaded>` with private `enum Loaded { Loading(u64), Ready(Vec<Item>), Failed(String) }`,
  `next_id: u64`, `filter: String`. Nothing else.
- `request` hands out a fresh id per node and marks it `Loading`; `None` while loading or ready; a `Failed`
  node is asked again (collapse + expand retries).
- `apply` stores `Explored`/`ExploreFailed` only when the event's `request_id` is the one pending for that
  node; a stale id, an id of another node, or a non-answer returns false and changes nothing.
- `reset` clears the cache; ids are never reused, so a late answer of the old connection is dropped.
- `show`: filter box above a scroll area, then the tree — `Databases` (root header, open from the first
  frame) → database (bold when current, state shown when not `ONLINE`, context menu `Use database`) →
  `★ Favorites` (only when that database has any) + schemas → `Tables`/`Views`/`Procedures`/`Functions` →
  objects (tables/views are headers opening their columns, procedures/functions are leaves) → columns with
  their type detail. Every level is requested from inside the open `CollapsingHeader` body and its
  `Command::Explore` is returned as `ExplorerAction::Send`.
- Every header is salted with its node (`.id_salt(node)`); the two grouping headers that are not nodes of
  their own are salted with `("favorites", database)` and `("schema", database, schema)`, so equal names in
  different databases do not collide.
- Table/view row: double-click and `Select top 1000` → `InsertSql(select_top_sql(..))`; `Copy name` puts
  `[schema].[name]` on the clipboard; `★ Favorite` / `Remove favorite` → `ToggleFavorite`. Starred rows carry
  a `★` in front of the name.
- Filter hides loaded object rows whose name misses it (case-insensitive, no per-frame lowercasing into a
  `String`); the path to them stays.
- Per frame: no item list is rebuilt; the only allocations are the actions, the labels egui needs, and one
  `Node` key per visible header (the cache is keyed by owned `Node`). While a node's rows are drawn its
  entry is taken out of the map and put back afterwards, so a row can request a node of its own without
  borrowing the map twice.

## Tests (`#[cfg(test)] mod tests`, 6)

`a_node_is_asked_for_once_until_it_is_loaded`, `every_request_carries_its_own_id`,
`an_answer_counts_only_for_the_request_pending_for_that_node`, `a_failed_node_is_asked_for_again`,
`reset_forgets_loaded_nodes_and_pending_requests`, `select_top_sql_quotes_every_part_of_the_name`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy clean with `-D warnings`, no `#[allow(..)]`; `cargo test -q` = 189 passed, 0 failed,
3 ignored (the live tests), of which the 6 new explorer tests pass.

Additionally, `show` was driven head-less in a throwaway test (removed before committing) with
`egui::Context::run_ui` and synthetic clicks: it walked Databases → Sales → ★ Favorites → dbo →
Tables → Orders → columns, opened Views/Procedures/Functions and `master`, opened the context menu
(`Select top 1000` → `InsertSql SELECT TOP (1000) * FROM [Sales].[dbo].[Orders];`, `Copy name`,
`Remove favorite`/`★ Favorite` → `ToggleFavorite`), double-clicked a view, and used the database
context menu (`Use database` → `Send(Command::UseDatabase("Sales"))`); the filter `ORD` kept
`Orders`/`vwOrders` and dropped `pThing`/`fThing`. No panics, no per-frame re-request.

## Left open

- The tree has a root `Databases` header (open by default). Without it the top level could not collapse,
  and a failed `Node::Databases` would be re-requested every frame.
- The filter applies to object rows (and starred rows); databases, schemas, the four kind branches and
  columns stay. Filtering the branches would need the whole catalog loaded.
- Favorite rows under `★ Favorites` are rows, not branches: their columns come from the tree under their
  schema.
- Procedures and functions deliberately get no context menu: `Select top 1000` and starring do not apply
  to them.
- Nothing sends commands and nothing reads the store: the app (N-20) routes the actions and passes
  `favorites`.

KANBAN-DONE N-16
