# P-12 — Grid: cell selection and copy

You implement card P-12 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-12-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Add selection and copy to `src/ui/grid.rs` as in `.kanban/architecture.md`.

## Constraints
- Copy with `ui.ctx().copy_text(..)`; shortcuts with `Modifiers::COMMAND` (Cmd on macOS, Ctrl elsewhere).
- Only `row_tsv` is tested; drawing is exempt.

## Boundaries
`src/ui/grid.rs`; elsewhere only the compile fix (`show_grid(.., None)` callers).

## Acceptance criteria
- [ ] clicking a cell selects it (highlighted); `show_grid` returns the selection
- [ ] with a selection and the grid hovered: Ctrl+C (Cmd+C on macOS) copies the cell text (`NULL` → empty), Ctrl+Shift+C the row as TSV
- [ ] arrow keys move the selection within bounds, scrolling it into view
- [ ] `row_tsv` uses the TSV rules of `export`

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

### architecture
# P-12 review — architecture (r1)

Scope check: diff `build...HEAD` touches only `src/ui/grid.rs` and the forced compile fix in `src/ui/app.rs` (two `None` args). `Selection`, `show_grid`, `row_tsv` match `architecture.md` exactly. No new module, no `Cargo.toml`/`mod.rs` change, no threading impact (pure UI, no blocking, no channels). `row_tsv` reuses `export(…, Format::Tsv, …)`, so the TSV rules have one source. `cargo fmt --check`, `clippy -D warnings`, `cargo test` all pass.

## Findings

- `src/ui/grid.rs:203-212` — plain Ctrl+C / Cmd+C never fires. egui-winit 0.37 has `clipboard_shortcuts` on by default (the app does not turn it off; `grep clipboard_shortcuts src` finds nothing). It turns `command_only()+C` into `egui::Event::Copy` and returns early, so no `Event::Key { C }` is pushed (`egui-winit-0.37.0/src/lib.rs:1130-1135`, `is_copy_command` at :1544). `consume_shortcut(COMMAND, C)` therefore never matches in the real app. Ctrl+Shift+C does work, because it is not `command_only`. This fails the acceptance criterion "Ctrl+C copies the cell text", and the tests cannot catch it because they never go through the input pipeline. Fix: in `copy_shortcut`, detect and remove `egui::Event::Copy` from `input.events` while the grid is hovered with a selection (keep the Key check for Ctrl+Shift+C). Don't disable `clipboard_shortcuts` app-wide: the editor's TextEdit needs it.
- `src/ui/grid.rs:78-85` — the fallback selection lives in egui temp memory under one id derived from the parent `Ui`. Every result set drawn in `show_results` shares that id, and so do the next query's results. A selection made in "Result 1" therefore carries over as the same (row, col) to "Result 2" or to a new query, whenever it still fits within bounds. Also, when a caller passes `Some`, that value is stored too and comes back on a later `None`, so ownership is split between caller and egui memory. Not blocking, because `app.rs` passes only `None` within this card's scope. Still, salt the id with something per result set (the caller's `ui.push_id(index)`, or key on the `rs` pointer/row count), or document that the caller owns the selection once it passes `Some`. P-13 (cell viewer) will lean on this.
- `src/ui/grid.rs:99-105` — "scrolling it into view" covers rows only (`scroll_to_row`). Left/Right onto a column outside the `ScrollArea::horizontal` viewport does not scroll it into view. This is a minor gap against the arrow-key criterion on wide result sets.




### test-coverage
# P-12 review — test-coverage, round 1

Checked: `git diff build...HEAD` (b31617e). `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass (288 passed).

## Findings

- `src/ui/grid.rs:179` `arrow_move` — no test. **AC3 has no test that would fail if it broke.** Bugs nothing would catch: the up and down steps swapped, missing `.min(rows - 1)`/`.min(cols - 1)` clamps (Down on the last row or Right on the last column moves out of bounds), a key that moves both axes, or modifiers not checked (Shift+Arrow also moving). The repo already tests egui input headlessly (`src/ui/run_gate.rs:431` `raw_input` + `Context::run`). You could also pull the step out into a pure `fn step(current, dr, dc, rows, cols) -> Selection` and test edges and corners there.
- `src/ui/grid.rs:197` `copy_shortcut` — no test. **AC2 has no test that would fail if it broke.** egui's `consume_shortcut` ignores an extra Shift, so a plain Ctrl+C shortcut also matches Ctrl+Shift+C. The code only works because the row shortcut is checked first. Reordering the checks, or dropping the `!row &&` guard, would make Ctrl+Shift+C copy the cell, and no test would notice. The "NULL → empty" rule for a single cell (`unwrap_or_default()`) is untested too: a change to `NULL_TEXT` or `rs.cell(..)` would paste `NULL`. To test it: run a `Context` frame with a `Key::C` event and the Ctrl or Ctrl+Shift modifiers, then assert the `OutputCommand::CopyText` in `platform_output`. Cover the cell, the row and a NULL cell.
- `src/ui/grid.rs:296` `row_tsv_escapes_what_would_move_or_split_a_field` — the escaping half repeats the input (`"x\ty"`, `"p\r\nq\rr\ns"`) and the expectation of `src/model/export.rs:367`. It catches no bug in `row_tsv` that `row_tsv_leaves_null_empty_and_a_missing_row_blank` doesn't already catch: header kept, trailing newline kept, wrong row. Minor: keep one value with a tab to prove that `row_tsv` goes through `export`'s rules (AC4) and drop the rest, or leave it as is.

## Covered

- AC4 `row_tsv`: both tests fail on a kept header, a kept trailing newline, an off-by-one row, NULL written as text, or a panic on a missing row.
- AC1 click and highlight live in `show_grid`, which the brief exempts.



