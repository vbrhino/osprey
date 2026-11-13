# Y-06 — Select whole rows in the grid and copy them

You implement card Y-06 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-06-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner requirement: select one or more whole rows in the result grid and copy them.

## What exists (read it first)
`src/ui/grid.rs`: a selected cell, a block from it (`extent`, Shift-click, Shift+arrow), Ctrl+C copies
the selected cell only, Ctrl+Shift+C the row of the selected cell (`row_tsv`). A sorted grid shows
display rows that map to set rows through `source_row(order, ..)`.

## Constraints
- Clicking the `#` cell of a row selects that whole row; Shift-click on another `#` cell extends to the
  range; Ctrl/Cmd-click on a `#` cell adds or removes that row. Selected rows are drawn selected.
- Ctrl/Cmd+C: with rows selected copies those rows as TSV in display order with the header line first;
  with a block of cells copies that block as TSV (no header); with one cell copies that cell (unchanged).
  Ctrl+Shift+C keeps copying the current row.
- Right-click on a selected row or block: `Copy`, `Copy with header`.
- Every copy maps display rows through `source_row`: on a sorted grid it copies what is on screen.
- Reuse the existing TSV escaping (`row_tsv` / the export code); one place builds TSV.
- A focused text edit keeps owning Ctrl+C (existing rule in `copy_shortcut`).

## Boundaries
`src/ui/grid.rs`, the callers' selection state if its type changes, tests. No change to export.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] kittest: click # of row 2, Shift-click # of row 4, Ctrl+C: clipboard holds header + rows 2-4 as TSV
- [ ] kittest: Ctrl-click # toggles a row in and out of the selection
- [ ] kittest: on a grid sorted descending, copying selected rows yields the rows as shown, not as stored
- [ ] kittest: a selected block of cells copies as TSV without header; one cell copies only its text
- [ ] kittest: with a text edit focused, Ctrl+C does not overwrite the clipboard with grid content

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


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-06 review — test-coverage, round 1

Ran `cargo test -q`: green (1530 lib tests). Mutation-checked each behaviour in a scratch copy (project untouched).

All 5 acceptance tests exist and each kills its mutants: dropping the `text_edit_focused` guard, ignoring `order`, merging non-contiguous runs, and the Ctrl+Shift+C order mapping all fail a test.

## Findings

- src/ui/grid.rs:159 — Shift-click does not clear the pick when Ctrl is not held. Mutant `if false` survived: no test does click 2, Shift-click 4, click 5 or Shift-click 1 and then checks that the old range is gone. A Shift range that always accumulates passes. Add a test: pick 2..4, then a plain Shift-click from a new anchor, and assert only the new range copies. Also cover Ctrl+Shift-click, which must add to the pick.
- src/ui/grid.rs:429 — a cell click must drop the row pick. Mutant that removes `pick.rows.clear()` survived. Ctrl+C then copies stale rows instead of the clicked cell. Add a test: pick rows, click a cell, Ctrl+C, assert the cell text.
- src/ui/grid.rs:261 — an arrow key must drop the row pick. Mutant survived. Same stale-copy risk. Add a test for it.
- src/ui/grid.rs:246 — the pick must be dropped when the shape or sort changes. Mutant `filter(|_| true)` survived. Without the filter, a pick made under sort A copies different rows after a re-sort or a new result set. Add a test: pick rows, change `order`/`sorted` (or the row count), Ctrl+C, assert the pick is gone.
- src/ui/grid.rs:682 — context-menu Copy / Copy with header (card scope) has no test. Mutant that swaps the two header flags survived. `copy_menu` is not a `show*` function; the logic `picked_text(.., Some(header))` is reachable through a pure helper. Add a test of `picked_text` for both header values on picked rows and on a block. It would also cover `Some(false)` on picked rows, which no test reaches. A kittest that opens the menu is better but optional.
- src/ui/grid.rs:167 — the anchor after Ctrl-click is not tested. Mutant that skips `self.anchor = row` in the toggle arm survived. Add a test: Ctrl-click 4, Shift-click 6, assert 4..6 is copied.
- src/ui/grid.rs:1843 — `command_click_toggles_a_row_in_and_out` asserts through Ctrl+C text only, so it mixes toggle and copy. This is acceptable; no change needed.

Not a defect: the block test (`a_block_copies_its_cells…`) covers a block and a single cell, but not a block under a sort order. The mapping is shared with the picked-rows path, so low risk.




