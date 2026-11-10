# Review brief P-12 — facet: architecture

You review ONE facet of card P-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to select a cell in the grid and copy it or its row, so that I can take a value out without exporting the whole set.

## Scope

- `src/ui/grid.rs`: `Selection`, new `show_grid` signature, `row_tsv`, tests
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- multi-cell ranges
- the cell viewer (P-13)

## Acceptance criteria

- [ ] clicking a cell selects it (highlighted); `show_grid` returns the selection
- [ ] with a selection and the grid hovered: Ctrl+C (Cmd+C on macOS) copies the cell text (`NULL` → empty), Ctrl+Shift+C the row as TSV
- [ ] arrow keys move the selection within bounds, scrolling it into view
- [ ] `row_tsv` uses the TSV rules of `export`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-12 review — architecture (r1)

Scope check: diff `build...HEAD` touches only `src/ui/grid.rs` and the forced compile fix in `src/ui/app.rs` (two `None` args). `Selection`, `show_grid`, `row_tsv` match `architecture.md` exactly. No new module, no `Cargo.toml`/`mod.rs` change, no threading impact (pure UI, no blocking, no channels). `row_tsv` reuses `export(…, Format::Tsv, …)`, so the TSV rules have one source. `cargo fmt --check`, `clippy -D warnings`, `cargo test` all pass.

## Findings

- `src/ui/grid.rs:203-212` — plain Ctrl+C / Cmd+C never fires. egui-winit 0.37 has `clipboard_shortcuts` on by default (the app does not turn it off; `grep clipboard_shortcuts src` finds nothing). It turns `command_only()+C` into `egui::Event::Copy` and returns early, so no `Event::Key { C }` is pushed (`egui-winit-0.37.0/src/lib.rs:1130-1135`, `is_copy_command` at :1544). `consume_shortcut(COMMAND, C)` therefore never matches in the real app. Ctrl+Shift+C does work, because it is not `command_only`. This fails the acceptance criterion "Ctrl+C copies the cell text", and the tests cannot catch it because they never go through the input pipeline. Fix: in `copy_shortcut`, detect and remove `egui::Event::Copy` from `input.events` while the grid is hovered with a selection (keep the Key check for Ctrl+Shift+C). Don't disable `clipboard_shortcuts` app-wide: the editor's TextEdit needs it.
- `src/ui/grid.rs:78-85` — the fallback selection lives in egui temp memory under one id derived from the parent `Ui`. Every result set drawn in `show_results` shares that id, and so do the next query's results. A selection made in "Result 1" therefore carries over as the same (row, col) to "Result 2" or to a new query, whenever it still fits within bounds. Also, when a caller passes `Some`, that value is stored too and comes back on a later `None`, so ownership is split between caller and egui memory. Not blocking, because `app.rs` passes only `None` within this card's scope. Still, salt the id with something per result set (the caller's `ui.push_id(index)`, or key on the `rs` pointer/row count), or document that the caller owns the selection once it passes `Some`. P-13 (cell viewer) will lean on this.
- `src/ui/grid.rs:99-105` — "scrolling it into view" covers rows only (`scroll_to_row`). Left/Right onto a column outside the `ScrollArea::horizontal` viewport does not scroll it into view. This is a minor gap against the arrow-key criterion on wide result sets.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
