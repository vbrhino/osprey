# Y-21 — implement report (r2)

Round 2 answers the round-1 reviews: test-coverage said **rework** (findings 1–7), architecture and
code-guidelines **accept** with minor findings. Commit `c017774` on `kanban/Y-21`, not pushed.

## Code changes

- `src/ui/explorer.rs` `schema_menu` — one local `entry(Cow<str>, SchemaMark)` closure replaces the
  two copy-pasted pushes (code-guidelines finding 1) and drops the `to_owned()` on the plain labels
  (finding 2). Behaviour unchanged.
- `src/ui/app/panels.rs` `set_schema_mark` — the failure now goes to `favorites_error` only when the
  connection is the one on screen, matching `reload_favorites` (architecture finding); the
  `server_name.clone()` is gone, the reload reads it off the `DbKey` (code-guidelines finding 4).

## Tests added (test-coverage findings)

- **1 — favourite menu path** `the_schema_menu_marks_a_schema_favourite_and_removes_it`: clicking
  `★ Favorite schema` sends `Some(Favorite)`; on a favourite schema the menu shows `Remove favorite`
  (not `Favorite schema`) and sends `None`.
- **2 — branch order** `hidden_schemas_sit_below_the_other_schemas`: favourite + other + hidden
  drawn together; favourite above `Other schemas (1)`, `Hidden (1)` below it.
- **3 — `!other.is_empty()` guard** `a_database_without_unmarked_schemas_gets_no_other_schemas_branch`:
  with a favourite and only hidden schemas left, no `Other schemas (0)` header is drawn and the
  `Hidden (1)` branch still is.
- **4 — half-failing reads** `a_store_that_reads_no_schema_marks_still_shows_the_starred_tables`
  (marks fail: stars still loaded, `schema marks are not shown: …` in the status line) and
  `a_store_that_reads_no_starred_tables_still_shows_the_schema_marks` (stars fail: marks still
  loaded, `favorites are not shown: …`; then both fail and the status line names the stars only).
  New helper `store_that_reads_no_marks` in `src/ui/app/tests/mod.rs`.
- **5 — unknown mark word** `a_mark_this_build_does_not_know_is_left_out` in
  `src/store/favorites.rs`: the table is rebuilt without the CHECK (the way a newer build's table
  would let a new word through), a `pinned` row is skipped and the `favorite` row still read.
- **6 — marks keyed per database** folded into the order test: `Northwind.staging = Hidden` is in
  the map while the tree shows `Sales`, and `staging` must still be visible under
  `Other schemas (1)`.
- **7 — refused unmark** — `a_schema_mark_the_store_refuses_leaves_the_tree_as_it_was` now also
  applies `mark: None` (the DELETE trigger) and asserts the error is said and the tree and store
  unchanged.

## Mutation checks (each new test made to fail, then reverted)

- drop `&& !other.is_empty()` → `a_database_without_unmarked_schemas_…` fails.
- `(mark != Some(wanted)).then_some(wanted)` → `Some(wanted)` → both menu tests fail.
- swap the `Other schemas` / `Hidden` blocks → `hidden_schemas_sit_below_…` fails.
- silence the marks read failure → `a_store_that_reads_no_schema_marks_…` fails; silence the stars
  failure → `a_store_that_reads_no_starred_tables_…` fails.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Passes: fmt clean, clippy clean (`--all-targets -D warnings`), 1613 lib tests (+6) and all
integration suites ok, 0 failed. `a_million_number_rows_sort_in_under_a_second` is `#[ignore]`d, did
not run in debug, untouched.

## Left open

- Unchanged from r1: `Other schemas (n)` / `Hidden (n)` headers are plain text (grouping headers,
  like `★ Favorites`), and `(n)` counts branch membership, not what the filter box lets through.
- `toggle_favorite` (Y-18 code) still writes `favorites_error` without the `is_active` guard; left
  alone as out of this card's scope.
- Card checkboxes in `.kanban/4-implement/Y-21-schema-marks.md` left for the overseer.

KANBAN-DONE Y-21
