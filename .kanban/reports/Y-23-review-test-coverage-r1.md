# Y-23 review — test-coverage r1

Ran `cargo test -q new_query`: 9 passed (the 4 new app/explorer tests included).

All four acceptance criteria have a test that fails if the core behaviour breaks. Findings are gaps around the edges.

## Findings

1. src/ui/explorer.rs:2780 (`new_query_asks_for_the_database_schema_or_table_of_its_row`) — only the table row inside a schema's `Tables` branch is exercised. Two other entry points are not:
   - ★ Favorites: `show_starred` → `show_row` → `object_menu` (explorer.rs:443/751) is its own wiring. The scope names it. Dropping the entry there, or calling a different menu fn, goes unnoticed.
   - Views: the card says view rows. They share the `ObjectKind::Table | View` branch (explorer.rs:552), so a view-only regression is unlikely. No test drives a `Views` row, though `tree_at(.., "Views")` exists (explorer.rs:2077).
   - Why it matters: scope lists "also under ★ Favorites, Other schemas, Hidden". Favorites is a distinct code path with no coverage. Other schemas and Hidden reuse `show_schema` and are low risk.
   - Suggested fix: add one case with a starred table in the Favorites branch that checks the `NewQuery` payload. Optionally add a view row.

2. src/ui/app/tests/panels.rs:1243 (`new_query_from_a_schema_or_a_database_…`) — covers title and empty text only. It does not assert that:
   - a new tab was added (count 2) and the previous tab's text is kept;
   - `profile_id` is `APP_PROFILE`.
   Only the table test checks these. The schema and database arms run through the same `add_for`, so the risk is low. A refactor that splits the arms could replace or misbind the tab and still pass.

3. src/ui/app/tests/panels.rs:1295 (`new_query_moves_the_connection_only_when_…`) — the "no link or no context" branch is untested. It makes `running_in` `None`, so `UseDatabase` is sent. If a connection has no database context yet, the code moves it. A bug there would not be caught. Edge case; optional.

4. src/ui/app/tests/panels.rs:1317 (`new_query_on_a_read_only_connection_…`) — the code under test has no read-only branch, so the test passes whatever `read_only` is. It does guard a future gate on open and checks that nothing runs. It asserts neither the tab count nor the profile binding, so it adds little beyond test 1. Low value, but it matches the criterion; keep or fold the extra asserts in.

5. src/ui/app/tests/panels.rs:1252 — the cursor/`reveal` position is asserted only for ASCII. `chars().count()` is right if `reveal` takes a char index. A non-ASCII table name (`café`) is not covered; plain ASCII `orders` can't catch a bytes-vs-chars bug. Optional.

None of these is a defect in the facet: every criterion is covered and the tests would catch a break of the main behaviour. Findings 1–2 are the actionable ones.

VERDICT: accept

KANBAN-DONE Y-23
