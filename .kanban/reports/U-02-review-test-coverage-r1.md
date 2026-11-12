# U-02 review — test-coverage, round 1

Ran `cargo test -q layout`: 4 pass. All three acceptance criteria have a test that fails if the behaviour breaks.

Findings:

- src/ui/grid.rs:146 — `stretched` is a pure helper with no unit test — its edge cases (sum 0 → unchanged, room < sum → never narrower, empty slice, proportional scale) are only reached indirectly through the grow case. A change to `.max(1.0)` (columns shrinking below sampled) or to the zero-sum guard would pass all four kittests. Add a unit test next to it.
- src/ui/app/tests/layout.rs:90 — only the left panel is dragged; the right panel's fraction path (`"side"` salt, `SIDE_WIDTH`) has no hand-drag test — a wrong salt or a shared key in the right panel would drop the user's drag undetected. AC2 says "a panel". Parametrise the drag test over both panels.
- src/ui/grid.rs:224 — `fit.base != widths` reset (new result set → `dragged` cleared) is untested — if it breaks, a column drag in one result freezes every later result at its first width. Add: drag a column, replace the result set with different sampled widths, assert the grid fills the window again.
- src/ui/app/tests/layout.rs:124 — the column-drag test never asserts that the drag changed the width (`dragged` vs the width before the drag) — if the drag silently stops working (hit-test offset after a layout change) the test still passes whenever the grid did not stretch, and it no longer checks the "dragged" branch. Assert `dragged < before - 10`.
- src/ui/app/tests/layout.rs:63 — AC1 states 900×600 → 1800×1000; test grows to 1800×600 only. Height is irrelevant to the code, so low risk, but the editor/grid "area" is measured as the central panel width, not the editor area. Minor; use the AC sizes.
- No test for shrinking the window after growth (panels re-fit smaller, grid back to sampled minimum without a horizontal gap or overflow). Not in an AC; optional.

VERDICT: rework

KANBAN-DONE U-02
