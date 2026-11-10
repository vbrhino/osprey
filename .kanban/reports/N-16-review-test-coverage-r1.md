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
KANBAN-DONE N-16
