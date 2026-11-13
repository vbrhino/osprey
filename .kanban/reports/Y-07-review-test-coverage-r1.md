# Y-07 review — test-coverage, round 1

`cargo test -q` passes.

Findings:

- src/ui/index_tree.rs:~520 — the kittest builds both items with detail `""`, so only the `detail.is_empty()` branch of `name_and_detail` runs. The new branch (name width = measured width + `NAME_SLACK`, detail cut first, detail skipped when no room) has no test. Real ES rows carry details like `index · 12 docs · green`. If the name were cut too early or the detail pushed it aside, nothing would fail. Fix: add a case with a non-empty detail and assert the name keeps its `-link` tail.
- src/ui/index_tree.rs:~540 — the names are only checked via `ends_with`, so the test never confirms that a name which fits is left whole. A bug that elides every name would pass. Fix: add a short name in a wide tree and assert it is not elided.
- src/ui/grid.rs:~1129 — the existing DISPLAY_CHARS test was loosened to `starts_with('é') && contains('…') && count < 257`. Elision now masks the 256-char cut, so the test no longer pins `display_text` truncation at 256, and any elision shape passes. Fix: assert the display cut at a width wide enough that elision does not apply, or test `display_text` directly.
- src/ui/grid.rs:~506 (cell `on_hover_text(shown)`) — no test checks that a grid cell's hover shows the full text. The index tree has this test (`hovering_a_row_shows_the_full_name`); the grid cell does not. This is scope ("hover shows the full text") rather than an AC, but cell elision without a hover test means a lost hover goes unnoticed. Fix: add a hover kittest for an elided cell.
- src/ui/grid.rs:~1752 — the double-click test covers a single column with a long value. It does not cover:
  - the fit cap at the window width (`room`);
  - `FIT_SAMPLE_ROWS` limiting the sample;
  - that a double click does not also trigger a sort (the test's own comment names this).

  The AC ("fits its longest sampled value") is met for the basic case. Optional hardening: add a second row longer than the first and a cap case.
- src/ui/text_fit.rs:~55 — the unit tests do not cover the empty string, a one-char string that does not fit, or a width exactly between two kept counts. Bisect edge cases (`chars.len() == 1`) are untested. The AC's cases are covered. Low risk, optional.

AC mapping:

- elide_middle fits / head…tail, tail >= head, multibyte: covered.
- elide_middle width below ellipsis: covered.
- kittest shared-prefix names differ at 200 px: covered (it fails if the elision were end-truncation, since the `-link` / `-schedules` suffix checks need the tail).
- kittest double-click header edge fits column: covered for the basic path.

VERDICT: accept

KANBAN-DONE Y-07
