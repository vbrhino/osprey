# N-14 review — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/store/favorites.rs` (+251), the file `architecture.md` assigns to N-14. No change to `Cargo.toml`, `lib.rs`, `store/mod.rs` or any other module.

- Public surface matches `architecture.md` exactly: `TableRef { schema, name }` with the listed derives; `Store::favorite_tables(&self, &str) -> Result<BTreeMap<String, Vec<TableRef>>, StoreError>`; `Store::set_favorite_table(&self, &DbKey, &TableRef, bool) -> Result<(), StoreError>`.
- Uses the N-10 schema as is (`favorite_tables`, PK on all four columns); no migration added.
- Follows sibling idiom (`impl Store` in the feature file, `pub(crate) conn()`, `row_to_*` mapper as in `profiles.rs`).
- No new traits, generics or abstractions; one private row mapper only.
- Threading untouched: synchronous store calls, no thread, channel or UI code.
- SQLite `ORDER BY` uses BINARY collation, consistent with `TableRef`'s derived `Ord`, so the per-database lists are in the order a caller would get from sorting.
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: clean (172 passed, ignored = live tests).

No actionable findings.

VERDICT: accept
KANBAN-DONE N-14
