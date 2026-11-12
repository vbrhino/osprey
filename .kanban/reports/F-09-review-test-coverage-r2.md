# F-09 review — test-coverage (r2)

Tests: 1129 pass (was 1122).

## r1 findings

1. decode branches — fixed: utf8-bom, utf16-be, utf8 open test; odd-length UTF-16 and invalid bytes in the malformed test.
2. no-plan / non-XML — fixed: `<root/>`, binary, odd-length UTF-16 each give a message and no tab.
3. numbered / multi-document — fixed: `several_documents_save_beside_each_other_as_received` checks `batch`, `batch-2`, `batch-3` byte for byte.
4. drop — fixed: upper-case ext, lower-case ext and a `.txt` through `open_dropped_plans`; tab count asserted.
5. failed write / error clearing — fixed.
6. dialogs — fixed: cancel opens/writes nothing; chosen paths are read/written; suggested name asserted.
7. `plan_is_savable` false cases — fixed (new tab, cleared plans).
8. tab added not replaced, `plan_error` cleared — fixed.
9. malformed test `app.tab` unchanged, OS reason in message — fixed.

## New code
- `forget_closed_plans` + `Tabs::ids`: covered by `closing_a_tab_drops_the_plan_documents_it_held`.
- `show_plans` change (owned xml, bytes kept): covered by the verbatim-save tests.
- No new defect found in the added tests.

VERDICT: accept

KANBAN-DONE F-09
