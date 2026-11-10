# N-16 — implement report (round 2)

## Changed files

- `src/ui/explorer.rs` (only file touched; +261 / -69 on top of round 1)

## Round 1 findings, and what landed

### architecture (rework)

- **A failed node was asked again every frame its header stayed open.** `show_children` now asks
  only for a node that has **no entry at all** (`if !self.loaded.contains_key(&node)`); a `Failed`
  entry is never re-asked from the body. The retry moved to the header: `retry_toggled` fires on
  `response.header_response.changed()` — the frame the user collapsed or expanded it — and
  `retry(&node)` only accepts a `Failed` entry, which `request` immediately turns back into
  `Loading`. One failure therefore costs one query, however often it is toggled.
- New test `one_failure_costs_one_retry`: failure → retry under a new id → `retry` returns `None`
  while that retry is pending → a second failure costs one more.
- Head-less check (throwaway driver, removed before committing): a failed `Tables` branch stays open
  for four frames drawing `permission denied` in red with **zero** actions out; the toggle sends
  exactly one new `Explore`; the branch then loads and its children open normally.

### code-guidelines (rework)

- **No `Node` is built per visible row per frame any more.** `id_salt` takes borrowed tuples —
  `("schemas", name)`, `("schema", database, schema)`, `("objects", database, schema, kind)`,
  `("columns", database, schema, name)`, `("favorites", database)`, and `Node::Databases` for the
  root (no allocation). The owned `Node` is built inside the `.show` body closure, which only runs
  when the header is open, and inside the `retry_toggled` closure, which only runs on a toggle.
  An open `Tables` branch with 2 000 collapsed tables now builds nothing per frame.
- **`request` is no longer called with a clone every frame**: `show_children` checks
  `contains_key` (borrowed) first, so the clone happens on the request path only.
- **`apply` no longer deep-copies a stale answer**: it delegates to
  `store(request_id, node, || Loaded::…)` (private), which matches the pending id against the
  borrowed event fields and only builds the `Loaded` (and clones the node) when the answer is awaited.
- `show_starred` takes `&self` (it only reads the filter).

### test-coverage (rework)

- `the_filter_matches_a_part_of_the_name_ignoring_case` — table over `Explorer::matches`: empty
  filter matches all, match at start/middle/end, both case directions (`ORDERS`/`orders` against
  `Orders`), needle longer than the haystack, partial prefix followed by a real match (`ab` in
  `aab`), case-folded non-ASCII (`ä` in `Ärger`), letter without case (`日`).
- `a_favorite_is_a_schema_and_a_name_in_one_database` — same name in another schema → false, other
  database → false, other name → false, exact → true.
- `apply` now asserts the **stored items** (`stored()` helper reads `explorer.loaded`): the answer's
  own `Vec<Item>` is in the cache, and a rejected answer leaves `Some(Loaded::Loading(id))` untouched.
- `reset_forgets_loaded_nodes_and_pending_requests` now also covers a **pending** node: after
  `reset` both the loaded and the loading entry are gone, both are asked again under new ids, and
  the pre-reset `Explored`/`ExploreFailed` for the old ids are refused.
- `Copy name` text extracted to `qualified_name(schema, name)`, reused by `select_top_sql`, and
  tested with `a]b` / `c]d` (`qualified_name_brackets_both_parts`).

Explorer tests: 10 (was 6).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy clean under `-D warnings`, no `#[allow(..)]`, no `unwrap`/`expect` outside tests.
`cargo test -q` → 193 passed, 0 failed, 3 ignored (the live tests).

The head-less `egui::Context::run_ui` driver was run again after the changes (and removed before
committing): every node requested exactly once (ids 0–8 across the walk), the failure/retry
behaviour above, context menu `Select top 1000` / `Copy name` / `Remove favorite`, double-click
insert of `SELECT TOP (1000) * FROM [Sales].[dbo].[vwOrders];`, `Use database` →
`Send(Command::UseDatabase("Sales"))`, and filter `ORD` keeping `Orders`/`vwOrders` while dropping
`pThing`/`fThing` with no actions out.

## Left open

- The retry fires on **any** toggle of a failed header, so collapsing a failed branch also sends one
  query. Telling collapse from expand on that frame would mean depending on egui's open-animation
  internals (`openness`/`body_returned`); the AC ("retried by collapsing and expanding again") holds
  and one failure can never cost more than one query per toggle.
- The `changed()` gate itself is drawing code and is only covered by the head-less run; its pure
  half (`retry`) is unit-tested.
- Unchanged from round 1, still deliberate: a root `Databases` header (so the top level can collapse
  and retry), the filter applies to object and starred rows only, favorite rows are rows rather than
  branches, and procedures/functions get no context menu (`Select top 1000` and starring do not
  apply to them).

KANBAN-DONE N-16
