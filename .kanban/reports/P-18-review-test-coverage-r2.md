# P-18 review — test-coverage, round 2

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test -q`: 546 passed, 0 failed.
Round-1 findings 1–7 and 9 are resolved by the tests in `ab11ee1`; finding 8 is resolved for `Script definition` (leaf and table row) and only half resolved for `Confirm writes` (see 1).

## Findings

1. `src/ui/app/tests/catalog.rs:735-768` (`a_tree_database_menu_turns_confirm_writes_of_its_database`) — the click only goes from unchecked to checked. The AC part "checked when on" (`explorer.rs:290`, `on` read from `frame.confirm_writes.get(name)`) is never exercised from the checked state. A checkbox that always emits `on: true`, or one reading the wrong map key (which defaults to false), passes. The test comment claims "reading the check wrong" is covered; it is not. Fix: after the first click, right-click `reporting` again, click `Confirm writes`, assert the store holds `Some(false)`. Or seed `reporting = true` in the store first and assert the click turns it off.
2. `src/ui/app.rs` `Event::UseFailed` arm, `pending.database == *database` — only the matching database is tested (`a_catalog_the_worker_cannot_read_is_asked_for_again`). A `UseFailed` for another database (a failed `Use database` click while a catalog is in flight) must not clear the marker. Dropping the guard sends a duplicate `LoadCatalog` and no test fails. Low.
3. `src/ui/app.rs` `editor_cursor` — the fallback "end of buffer when egui holds no cursor" is untested: no test inserts a name from the search after the buffer was replaced (definition / select-top) without a click in the editor. Low. One case: answer a `Definition`, Ctrl+P, Ctrl+Enter, then assert the name is at the end.

VERDICT: rework
KANBAN-DONE P-18
