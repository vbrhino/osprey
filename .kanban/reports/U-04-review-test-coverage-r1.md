# U-04 review — test-coverage r1

Checked: `git diff build...HEAD` (view.rs, tests/layout.rs); `cargo test -q` green (1435 passed).

## AC coverage
- AC2 (click mid-strip unfolds): `layout.rs:337` `a_click_in_the_middle_of_a_strip_unfolds_its_panel`. Clicks at y=400 (window 600 high), far from the caret/icon at the top, for both strips, and asserts the show name is gone and the hide name is back. The old icon-button-only strip would fail it. Covered.
- AC3 (accessible names): the same test finds both strips via `query_by_label(SHOW_CONNECTIONS / SHOW_SIDE)`, so a lost or changed `widget_info` label fails it. Covered.
- AC1 (screenshot with icons): `tests/uat/panels.rs` `folded_panels_leave_a_strip_that_brings_them_back` is `#[ignore]`d and its `02-both-folded.png` is judged by eye. It needs no change. The icon glyphs and the 28 px width live only in `show*` drawing code, which is exempt.

## Findings
- `layout.rs:337` — minor, no action required: the test does not assert hover highlight or strip width. Both are drawing details in `show_strip`, which is exempt, so this is not a defect.

No actionable findings.

VERDICT: accept

KANBAN-DONE U-04
