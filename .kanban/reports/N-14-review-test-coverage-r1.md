# N-14 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/store/favorites.rs`); `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` all green (5 new tests pass).

## Findings

- `src/store/favorites.rs:137` (`unstarring_removes_only_the_one_table`) — every star in the fixture is on `example.test`, so a DELETE that drops `server_name = ?` from its WHERE still passes; the test comment claims it catches "a DELETE keyed on less than all four columns", but it only catches three of the four. — Unstarring `master.dbo.Orders` on one server would silently unstar the same table on every other server, and no test fails. Fix: add a star `("other.example.test", "master", dbo.Orders)` to the fixture and expect it to survive.

AC coverage otherwise:
- star twice keeps one row: `starring_a_table_twice_keeps_one_star` fails on a plain `INSERT`.
- unstar of a missing star is Ok: `unstarring_a_table_that_is_not_starred_is_ok`.
- grouping by database, sorted by schema then name: `favorite_tables_groups_by_database_and_sorts_each_list_by_schema_then_name` fails on a wrong map key, swapped schema/name columns or `ORDER BY name`.
- server isolation on read: `favorite_tables_never_returns_another_servers_stars` fails without the `server_name` filter, and an unknown server returns an empty map.

VERDICT: rework
KANBAN-DONE N-14
