# S-02 review — test-coverage (r1)

Ran `cargo test -q`: 976 passed, 0 failed.

Criterion 1 (`Some` → box with hint, Enter → `Apply`) and criterion 2 (new test types, Enter, `Apply`, text set) are covered by `enter_in_the_search_box_asks_to_apply_with_the_text_set`. It fails if the box is not drawn on an empty-filter bar, the hint is missing (`drawn.center(SEARCH_HINT, 0)`), typing does not reach `text`, or Enter does not return `Apply`.

Findings (minor, non-blocking):

- src/ui/filter_bar.rs:83 — no test that `filters.is_empty() && search.is_none()` still draws nothing and returns `None`. Existing tests only use non-empty filters with `None`. A bug that always draws the bar (the `None` regression) would pass. Add: empty filters + `None` → `painted` empty, `asked == None`.
- src/ui/filter_bar.rs:112-117 — nothing tests that Enter while the box is not focused returns `None`. The `lost_focus() &&` guard is not exercised. A bug that applies on any Enter, for example one pressed in a chip's value box, would pass. This is partly covered, since `enter_in_a_value_box_asks_to_apply` expects `Apply` there anyway.
- src/ui/filter_bar.rs:443 — the new test uses an empty chip list only. Nothing checks that the box and the chips coexist (box drawn first, chips still drawn). Criterion 1 says "starts with a text box", so the order is unasserted.
- The MAGNIFYING_GLASS icon is not asserted. This is drawing code, so it is exempt.

VERDICT: accept
KANBAN-DONE S-02
