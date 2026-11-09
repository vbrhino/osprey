# M-09 — Virtualized result grid

You implement card M-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `column_widths` and `show_grid` in `src/ui/grid.rs` exactly as in `.kanban/architecture.md`.
Acceptance criteria in the card; `column_widths` needs tests, `show_grid` is exempt.

## Constraints
- `show_grid`: `egui::ScrollArea::horizontal()` around `egui_extras::TableBuilder::new(ui)`
  `.striped(true).resizable(true)`, a row-number column, then `Column::initial(w).at_least(32.0).clip(true)` per width.
  Header: column names, strong. Body: `body.rows(row_height, rs.row_count(), |mut row| ...)` with
  `row_height = ui.text_style_height(&egui::TextStyle::Body)`; `row.index()` gives the row.
  Cell: `Some(t)` → `ui.add(egui::Label::new(t).truncate())`; `None` → `ui.weak("NULL")`.
- No allocation per cell in `show_grid` (no `format!` of cell text; the row number may use `format!`).

## Pointers
- `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui_extras-0.37.0/src/table.rs` — `TableBuilder`, `Column`, `TableBody::rows`.
- `src/model/result.rs` (done).

## Boundaries
Only `src/ui/grid.rs`.

## Acceptance criteria
- [ ] `column_widths` uses the larger of header and cell length in chars (not bytes: `é` counts 1)
- [ ] a NULL cell counts as 4 chars (`NULL`)
- [ ] only the first `sample_rows` rows are measured
- [ ] each width is `chars * char_width` clamped to `[min, max]`
- [ ] `show_grid` renders a row-number column plus one column per result column with `TableBuilder ... body(|b| b.rows(..))`, so only visible rows are laid out (checked by the overseer at 1 M rows)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# M-09 review — test-coverage, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (5 grid tests).

Per criterion:
- header vs cell, chars not bytes: covered (`width_follows_the_longer_of_header_and_cell`, `width_counts_characters_not_bytes`: byte count gives 10, not 7).
- NULL = 4 chars: covered (`null_counts_as_four_characters`: 0-length NULL gives 4, not 8).
- first `sample_rows` only: covered, including off-by-one (sample 1 → 1, sample 2 → 20).
- `chars * char_width` clamped: covered (char_width 2.0 / 8.0, both clamp ends).

## Findings

- src/ui/grid.rs:119 (`width_follows_the_longer_of_header_and_cell`) — no test catches a wrong column index in the cell lookup. Mutating `rs.cell(row, col)` to `rs.cell(row, 0)` passes all 5 tests: in this test col 1's header (18) already beats col 0's cell (15), and every other test has one column. Same for a row/column stride bug, since no test has more than one row *and* more than one column. — Each column measures its own cells, and this is the one per-column behaviour of `column_widths`. Fix: a 2×2 case where each column's width comes from its own cell, wider than its header and different from the other column's cell, e.g. `["a","b"]`, `[Some("xx"), Some("y"), Some("z"), Some("wwwwww")]` → `[2.0, 6.0]`.



