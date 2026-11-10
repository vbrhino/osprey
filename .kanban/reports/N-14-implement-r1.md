# N-14 — implement report (round 1)

Branch `kanban/N-14`, commit `591d384 N-14: Store: favorite tables per database`.

## Changed files

- `src/store/favorites.rs` (only file touched) — `TableRef { schema, name }` with the derives from
  `.kanban/architecture.md`; `Store::favorite_tables(&self, server_name) -> Result<BTreeMap<String, Vec<TableRef>>, StoreError>`
  and `Store::set_favorite_table(&self, key: &DbKey, table: &TableRef, favorite: bool) -> Result<(), StoreError>`;
  private `row_to_starred`; `#[cfg(test)] mod tests` with 5 tests.
  - Star: `INSERT OR IGNORE` on all four columns; unstar: `DELETE` keyed on all four. One statement, both
    branches share the same four parameters.
  - `favorite_tables` is one query `WHERE server_name = ? ORDER BY "database", "schema", name`, folded
    straight into the `BTreeMap` (no re-sort in Rust).
  - No new public items, no `Cargo.toml` change, no `unwrap()`/`expect()` outside tests, no `#[allow(..)]`.

## Tests (each names the bug it catches)

| test | bug |
|---|---|
| `starring_a_table_twice_keeps_one_star` | plain `INSERT` → UNIQUE violation on the second star |
| `unstarring_removes_only_the_one_table` | `DELETE` keyed on fewer than four columns unstars the same name in another schema/database |
| `unstarring_a_table_that_is_not_starred_is_ok` | treating "0 rows deleted" as an error |
| `favorite_tables_groups_by_database_and_sorts_each_list_by_schema_then_name` | wrong grouping key, or ordering by name alone |
| `favorite_tables_never_returns_another_servers_stars` | missing `server_name` filter (plus: unknown server → empty map) |

Mutation-checked: dropping `OR IGNORE`, dropping `"schema"` from the DELETE key, ordering by `name` only,
and dropping the `server_name` filter each turn the matching test red; all reverted before commit.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile` with no warnings; `cargo test -q` → 172 passed, 0 failed, 3 ignored
(unit/integration), 22 ignored live tests (`tests/live.rs`, needs `MSSQL_TEST_HOST`), 2 passed in examples.
The 5 favorites tests pass. No connection to port 1433 was made.

## Open

- Nothing outside the boundary was touched; `src/store/history.rs` (N-13) is still an empty stub in this
  worktree — not my card.
- UI wiring of the star (explorer) is N-16.

KANBAN-DONE N-14
