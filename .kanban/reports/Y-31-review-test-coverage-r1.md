# Y-31 review — test-coverage, round 1

`cargo test -q` passes. Every acceptance criterion has at least one test that fails if its main behaviour breaks.

Findings:

- src/ui/editor.rs:1548 (`gutter_width`) — no test checks that the gutter widens with the line count. The only gutter-width test data are 3 lines (`the_gutter_numbers_every_line...`) and 40 lines (`a_buffer_taller_than...`). The 40-line test checks neither x position nor overlap. A `gutter_width` that measures a fixed "9", or `lines.max(1)` replaced by a constant, would let 10, 100 or 1000 lines overlap the buffer or clip, and no test would fail. Fix: a buffer of 10 and one of 100+ lines. Assert that the widest number's right edge stays left of `row.min.x`, and that the buffer starts further right than in the 3-line case.
- src/ui/editor.rs:1556 (`paint_line_numbers`) — alignment is tested only with the buffer unscrolled. The "only lines shown" test starts at the top (`numbered == 1..=n`). Nothing scrolls the buffer vertically and checks that the numbers follow. A regression that drops `galley_pos` from the row (the `translate`) or ignores the clip rect would pass every test. This is the "aligned to the lines" criterion under scroll. Fix: scroll the 40-line buffer (wheel or `reveal`) and assert that the number drawn for the first visible row equals its line, and that each number's y matches its row.
- src/ui/app/tests/preferences.rs:886 — the font-size test covers only Normal→Big, and only for the editor's `SELECT 1`. Small is never checked. A `Small` that maps to 13 or 16 pt would pass. Nothing checks that the gutter numbers use the editor's font size; a gutter fixed at the default size would misalign on Big. Fix: also pick Small and assert the size is below Normal. Optionally assert that the gutter number's font size equals the editor's.
- src/ui/editor.rs `tab_inserts_the_chosen_width_and_a_snippet_still_comes_first` — Tab is tested only with the caret at the end of the buffer and no selection. The change touched Tab handling, which uses the width as a count of spaces. Tab mid-line or with a selection is untested. A bug that appends instead of inserting at the caret would pass. Fix: add a case with the caret before existing text, for width 2.
- src/store/settings.rs tests — the "unknown value" fallback test sets `editor_font_size='huge'` and `tab_width='9'`. It never writes a malformed `line_numbers` or `wrap_lines` value, so the `flag` default is untested for the editor flags. Low risk, since `flag` is shared with other switches.

VERDICT: accept

KANBAN-DONE Y-31
