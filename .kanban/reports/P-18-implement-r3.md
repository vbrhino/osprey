# P-18 — implement r3

Round-2 reviews: only test-coverage came back, **rework**, 3 findings. All are tests; no production
code changed.

## Findings

1. **`Confirm writes` only clicked from the unchecked state** — `a_tree_database_menu_turns_confirm_writes_of_its_database`
   now opens the menu of `reporting` a second time and clicks the entry again: the store must hold
   `Some(false)` and the app's map `Some(&false)`. A checkbox that always emits `on: true`, or one
   reading the wrong key (which defaults to off), now fails. Test comment rewritten: it no longer
   claims coverage it did not have.
2. **`UseFailed` of another database clearing the catalog marker** — `a_catalog_the_worker_cannot_read_is_asked_for_again`
   now sends `UseFailed { database: "sandbox" }` while the catalog of `reporting` is in flight and
   asserts switching back to `reporting` sends nothing; only then `UseFailed { database: "reporting" }`,
   after which the read is asked for again. Dropping the `pending.database == database` guard fails.
3. **`editor_cursor` fallback untested** — new
   `a_name_from_the_search_lands_at_the_end_of_a_replaced_buffer`: a `Definition` answer replaces the
   buffer, no click in the editor, Ctrl+P + Ctrl+Enter, and the name must land after
   `CREATE PROCEDURE dbo.total AS SELECT 1`. Replacing the fallback with index 0 fails it
   (`[dbo].[Orders]CREATE PROCEDURE …`).

Each new assertion was checked against the bug it names by mutating the source (`let mut on = false`
in `explorer.rs`, `is_some_and(|_| true)` in the `UseFailed` arm, `map_or(0, …)` in `editor_cursor`);
each mutation failed exactly the test meant for it, and was reverted.

## Files

`src/ui/app/tests/catalog.rs` only (+76 lines, 20 tests in the file).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: no clippy warnings, `547 passed; 0 failed; 4 ignored` (lib), doc and integration suites ok,
the 43 live tests stay ignored — no server contacted, nothing on port 1433.

Committed on this branch: `35c01c8 P-18: reviews r3 — confirm-writes off again, other database's
failure, cursor fallback`. Not pushed.

## Open

- `EditorAction::Explain` still not wired into the frame — P-21.
- A definition replaces the buffer; P-24 moves it to a new tab.
- `EDITOR_ID` repeats the private `TEXT_ID` of `ui/editor.rs` to read the editor's cursor without
  widening `Editor`'s fixed API; if that constant changes, the cursor falls back to the end of the
  buffer (soft failure, noted on the constant).
- Identifier matching is ASCII-case-insensitive (`eq_ignore_ascii_case`).
- The catalog cache is keyed by `DbKey` and survives a reconnect: a database already read is read
  again only after the app restarts.

KANBAN-DONE P-18
