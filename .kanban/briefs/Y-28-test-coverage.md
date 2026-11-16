# Review brief Y-28 — facet: test-coverage

You review ONE facet of card Y-28. You do not fix anything; you do not commit.

## The card
## Story

As a user who finds a table with Ctrl+P, I want Alt+Enter to show it in the tree, so that I see where it lives and what sits next to it.

## Scope

- Alt+Enter in the palette opens database → schema in the tree (and lights the kind chip it needs), scrolls the row into view and highlights it for 2 s
- the palette draws kind glyphs and tones from the explorer's map (Y-20), not its own

## Out of scope

- arrow-key navigation inside the tree

## Acceptance criteria

- [ ] kittest: palette on `pay.PayRun`, Alt+Enter → the palette closes, database and `pay` are open, the `PayRun` row is on screen and highlighted; in filtered view the `Tables` chip of `pay` is lit
- [ ] test: palette rows for a table, view, procedure and function draw the same glyph and colour as the tree
- [ ] the palette's hint line names Alt+Enter


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Y-28 review — test-coverage (r1)

`cargo test -q` passes (checked; fmt/clippy not run).

Findings:

- src/ui/app/tests/tree.rs:744 — AC1 asks for a kittest that presses Alt+Enter on the palette. The app test calls `apply_palette_action(PaletteAction::Reveal{..})` directly. No test goes from the Alt+Enter key to the palette closing to `Reveal` reaching the explorer. A broken Alt+Enter wiring in `Palette::show`/`draw_*` would pass every test, and so would the `request_repaint` in `show_palette` being removed. Fix: drive the open palette with Alt+Enter on `pay.PayRun` and assert the palette closed and the row is on screen.
- src/ui/palette.rs:421 — Nothing asserts that the palette closes after Alt+Enter. `alt_enter_asks_to_show_the_object_in_the_tree` only checks the returned action. Adding `Reveal` to `keeps_palette` would leave the palette open, and no test would fail. AC1 names "the palette closes" explicitly.
- src/ui/app/tests/tree.rs:744 — The app-level test never asserts the highlight (the lit band), only that `t059` is on screen. Lit is covered only in explorer.rs, so the app→explorer path for highlight is unchecked. The AC says "on screen and highlighted". The test also uses `Sales`/`t059`, not `pay.PayRun`, and does not assert that the database and `pay` are open beyond the row appearing. This is acceptable as an indirect check, but weak.
- src/ui/explorer.rs:4838 — The chip test covers the filtered view with `View` only. It does not cover the AC's `Tables` chip of `pay`. The grouped branch of `light_revealed_kind` (`frame.kinds[at] = true`) has no test: revealing a view in the grouped view with the Views chip off is untested.
- src/ui/explorer.rs:1037 — The `Hidden (n)` group's forced open (`reveals_group` on the hidden group) is untested. Only the `Other schemas` group has a test. The two branches are separate code, so a regression in one passes.
- src/ui/explorer.rs:748 — The "scroll once, then the user owns the branch" rule (`scrolled`) is untested. A regression that re-forces the branch open or re-scrolls every frame is not caught. The same goes for "a row the list does not hold spends the wish" (`reveal = None`, and `Explorer::reset` clearing it).
- src/ui/app.rs:710 — The early-return paths of `Reveal` (no active tab, no current database, no explorer) are untested. Low risk.

The glyph/colour test (`a_row_draws_the_glyph_and_the_colour_the_tree_gives_its_kind`) and the hint-line test do catch real regressions. The fade test checks only the end state. That is fine.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
