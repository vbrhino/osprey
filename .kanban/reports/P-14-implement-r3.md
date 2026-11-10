# P-14 implement r3 — App: export menu, cell viewer, copy

Branch `kanban/P-14`. Rework round 2 addressed the test-coverage findings; no production code changed.

## Commit

- `25eaf73` P-14: INSERT through the export thread, table_name edge cases — `src/ui/app/tests/export.rs` only (+35 lines)

## Finding 1 — INSERT never went through `write_export`

New test `an_insert_export_names_the_table_in_the_file_it_writes`: `write_export(…, Format::Insert, …)`
with `query_sql = "SELECT * FROM orders"` asserts `INSERT INTO orders (` in the written file, and with
no query asserts `INSERT INTO [dbo].[export] (`.

Mutation check: replacing `insert_table(self.query_sql…)` with `EXPORT_TABLE` in `write_export`
(export.rs) fails this test (`INSERT INTO [dbo].[export]` in the file) and nothing else.

## Finding 2 — `table_name` edge cases unpinned

Added to the existing INSERT tests (still driven through the copy path, so no private helper is
tested directly):

| case | expected |
| --- | --- |
| `SELECT * FROM #tmp` | `#tmp` |
| `SELECT * FROM orders AS a` | `orders` (alias ignored) |
| `SELECT * FROM orders -- from lines` | `orders` (comment is no FROM) |
| `SELECT * FROM orders WHERE c = 'from y'` | `orders` (string is no FROM) |
| `SELECT * FROM [s].` | fallback `[dbo].[export]` (dangling dot) |
| `SELECT * FROM` | fallback (trailing FROM) |
| `WITH x AS (SELECT 1) SELECT * FROM orders` | fallback |

Mutation check: dropping the "ends on a dot" guard in `table_name` makes
`an_insert_names_the_fallback_for_any_other_query` fail with `INSERT INTO [s]. (…)`; the other eight
INSERT tests still pass, so the guard is pinned by exactly that case.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished dev profile`, no warnings; lib `527 passed; 0 failed; 4 ignored` (was 526);
integration `43 ignored`; example `2 passed`. No connection to any server.

## Files (whole card, r1–r3)

`src/ui/app/export.rs` (new) · `src/ui/app/tests/export.rs` (new) · `src/ui/app.rs` ·
`src/ui/app/view.rs` · `src/ui/app/run.rs` · `src/ui/app/tests/mod.rs`. No `Cargo.toml`, no `grid.rs`.

## Left open

- Reviewer items marked "accept" were not touched: last answer wins in `drain_exports`; the red
  colour of `Export::Failed` / `copy_error` is asserted by text, not by colour.
- Grid cell clicks reach `show_grid` only because the app sets `selectable_labels = false` on the
  results panel; `grid.rs` (P-12's file) still draws selectable labels that would swallow the click.
  A reviewer may want that moved into `grid.rs`.
- The `rfd::FileDialog` path itself is untested by construction — every test goes through the
  `Dialog` seam.
- One export at a time: a second request while a thread runs is ignored, status stays `exporting…`.

KANBAN-DONE P-14
