# P-14 — App: export menu, cell viewer, copy

You implement card P-14 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-14-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire export, copy and the cell viewer into `src/ui/app.rs`.

## Constraints
- The export thread reports back through a `std::sync::mpsc` channel drained each frame.
- Selection state per result set index; cleared when a new query starts.

## Boundaries
Only `src/ui/app.rs`.

## Acceptance criteria
- [ ] the results toolbar has `Export ▾` (one entry per `Format`) and `Copy ▾` (one per format, whole set)
- [ ] export: `rfd::FileDialog` save dialog with the format's extension and a name `result-<n>.<ext>`; the write runs on a thread with a clone of the set; the status shows `exporting…` then `exported N rows to <file>` or the error
- [ ] copy: writes the whole set in the chosen format to the clipboard; above 100 000 rows it asks to export instead
- [ ] a selected cell shows in a bottom panel via `show_cell` (resizable, closable)
- [ ] INSERT exports name the table `[dbo].[export]` unless the SQL is a single `SELECT … FROM x`, then `x` (best effort, tested)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.

## Restart (overseer, 2026-11-10)

Start fresh on the split app: `src/ui/app.rs` now holds only the struct and the event loop; the methods live in
`src/ui/app/{connection,panels,run,view}.rs` and the tests in `src/ui/app/tests/`. Put the export menu and the
cell viewer in a new `src/ui/app/export.rs` (its own `impl App` block) and their tests in
`src/ui/app/tests/export.rs`. Read only the files you edit.

An earlier attempt on the unsplit file is at `/Users/rhino/Agent/ce/mssql-ui/p14-attempt1.patch`: reuse its
ideas (the `Dialog` seam for the save dialog, `export_name`), not its line positions.

Cover these with tests (a reviewer found them missing in the earlier attempt):
1. `export_name(index, format)` → `result-<index+1>.<ext>`; set 2 and every `Format::ALL`.
2. the Export menu lists one entry per `Format`, and Export wins over Copy; a click reaches `start_export`
   through the `Dialog` seam, never the native dialog.
3. `Format::Insert` through export and copy with `query_sql = "SELECT * FROM orders"` → `INSERT INTO orders`;
   with no query → `[dbo].[export]`.
4. the copy guard at exactly `COPY_MAX_ROWS` copies; a successful copy clears `copy_error`.
5. a click on a grid cell reaches `app.cell[index]` (two sets prove the index).
6. exporting set index 1 of two distinct sets writes set 1's rows.

Small targeted edits; commit after each step so a timeout keeps the progress.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-14 review r2 — test-coverage

fmt, clippy, tests: green.

## r1 status
1. fixed — `export_name` extracted (src/ui/app/export.rs:216), tested for set 2 × `Format::ALL`.
2. fixed — export menu test lists every format, clicks through the seam, checks the written file; `apply_asks` test pins Export over Copy.
3. NOT fixed — INSERT is tested through `copy_of` only (tests/export.rs `an_insert_names_the_table_the_query_reads`, `an_insert_names_the_fallback…`). `write_export` (export.rs:~113) is only run with CSV; passing `EXPORT_TABLE` or `""` instead of `insert_table(query_sql)` there passes every test. AC 5 "tested" for the export path is open.
4. fixed — boundary `COPY_MAX_ROWS` test; `copy_error` cleared after a good copy.
5. mostly NOT fixed — only subquery / second-FROM / INSERT-first / GO / no-SQL are covered. Still unpinned and each a real bug class in `insert_table`/`table_name` (export.rs:264-330): dangling dot `SELECT * FROM [s].` (must fall back, not name `[s].`), trailing `SELECT * FROM`, alias `FROM x a` / `FROM x AS a`, `FROM #tmp`, `FROM 'from y'` string/comment, `WITH … SELECT`. Add at least dangling dot, trailing FROM, alias and string/comment to the fallback/name tables.
6. fixed (click test `a_click_selects_the_cell_of_the_set_on_screen`, uses set index 1). The viewer test still bundles show/close/out-of-range; taste, accept.
7. fixed — `exporting_the_second_of_two_sets_writes_the_second_set`.
8. not fixed — last answer wins in `drain_exports`; low priority, accept.
9. not fixed — red colour of Failed/`copy_error`; accept.

## Findings
- tests/export.rs — INSERT never goes through `write_export` — a wrong table on the file path ships unnoticed. Add `write_export(…, Format::Insert, …)` with `query_sql = "SELECT * FROM orders"` asserting `INSERT INTO orders (` in the file, and with no query asserting `[dbo].[export]`.
- tests/export.rs `an_insert_names_the_fallback_for_any_other_query` / `…table_the_query_reads` — `table_name` edge cases (dangling dot, trailing FROM, alias, string/comment) unpinned — the name/fallback rule can regress without a failure.




