# Review brief Y-60 — facet: test-coverage

You review ONE facet of card Y-60. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the cursor to turn into a hand over anything I can click and never into a text cursor over a tree row, so that I can see what is clickable.

## Scope

- `visuals.interact_cursor = Some(PointingHand)` in `theme::apply_style`
- `theme::clickable(response)` applied to every click-sensing Label, `ui.interact` rect, pill and CollapsingState arrow listed in `~/Agent/ce/mssql-ui/audit-cursors.md`
- clickable tree rows (explorer, key, index, topic, connection, breadcrumb, history) are `.selectable(false)`
- `theme::icon_label` stays for toggling carets; a new `theme::glyph` (hover sense, hover text, accessibility name) replaces it where the click is ignored

## Out of scope

- grid cells and row numbers (arrow stays)
- any new hover fill

## Acceptance criteria

- [ ] kittest: hovering the SQL grid column header, an explorer table row, a key-tree key, a collapse arrow and the health pill reports `CursorIcon::PointingHand` (`ctx.output(|o| o.cursor_icon)`)
- [ ] kittest: hovering an explorer table row never reports `CursorIcon::Text`
- [ ] kittest: hovering a grid cell and a decorative glyph (lock in the connection tree) reports `Default`; the column resize edge `ResizeColumn`
- [ ] existing UAT and unit tests pass unedited


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
