# U-04 implement r1

## Changed
- `src/ui/app/view.rs`: `show_strip` now draws a 28 px strip filled lighter than the panel, with the panel icon (PLUGS / CLOCK_COUNTER_CLOCKWISE) over the caret. The whole strip is one click target with hover highlight and tooltip. Accessible names are unchanged (`Show connections` / `Show history and AI`).
- `src/ui/app/tests/layout.rs`: new test `a_click_in_the_middle_of_a_strip_unfolds_its_panel` (both strips).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → all green.

## Open
- The UAT scenario is `#[ignore]` and was not run, so the `02-both-folded.png` screenshot is not regenerated or checked.
- Not checked: the Phosphor glyphs actually render at 18 px.

KANBAN-DONE U-04
