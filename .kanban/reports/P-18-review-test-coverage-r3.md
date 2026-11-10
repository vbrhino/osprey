# P-18 review — test-coverage, round 3

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test -q`: 547 passed, 0 failed.

The round-2 findings are resolved in `35c01c8`:
1. `a_tree_database_menu_turns_confirm_writes_of_its_database` clicks the entry again once it is checked and asserts `Some(false)` in the store and in the map. A checkbox that always sends `on: true`, or reads the wrong key, now fails.
2. `a_catalog_the_worker_cannot_read_is_asked_for_again` sends a `UseFailed` for `sandbox` while `reporting` is in flight and asserts that no second `LoadCatalog` goes out. Removing the database guard fails it.
3. `a_name_from_the_search_lands_at_the_end_of_a_replaced_buffer` asserts that the name goes at the end after a `Definition` replaced the buffer. Falling back to index 0 fails it.

No new findings.

VERDICT: accept
KANBAN-DONE P-18
