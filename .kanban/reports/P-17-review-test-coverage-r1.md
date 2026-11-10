# P-17 review r1 — test-coverage

`cargo test -q`: 322 passed. Findings are gaps, none a failing test.

1. src/ui/palette.rs:366-377 — `ties_go_to_the_shorter_name_then_the_schema` asserts `names()` only, so the schema tie-break is never seen: both `orders` rows print the same. Only `up_and_down_move_the_selection` (:409) covers it, indirectly. Assert schema too (compare `(schema, name)`). Matters: dropping `.then(schema)` is caught by an unrelated test.
2. src/ui/palette.rs:305-316 — "exact name (case-insensitive)" is never tested with differing case (`ORDERS` vs `orders`), nor case-insensitive prefix/substring. A `==` instead of `same` passes every test. Add one mixed-case rank test.
3. src/ui/palette.rs:145,143 — Up/Down clamping untested. `up_and_down_move_the_selection` never goes past an end: Up at row 0 and Down at the last row (`.min(last)`, `saturating_sub`) are unexercised; an underflow or overrun would pass. Also the `self.selected.min(results.len()-1)` clamp when the filter shrinks the list after moving down (:93) is untested.
4. src/ui/palette.rs:381-386 — `rank_stops_at_the_limit` uses one tier and one length class, so truncating before sorting still passes. Make the best matches sit late in the catalog and assert they are in the 20. The UI's use of `LIMIT` (20 rows drawn) is not asserted either (`a_row_shows...` has 6 objects).
5. src/ui/palette.rs:280-299 — `action` branches untested: Shift+Enter on a view, Ctrl+Enter on a procedure/function, Enter on a Function (`ObjectKind::Function` is never used in any test; its icon `ƒ` neither). Ctrl+Shift+Enter priority is unpinned too. A `readable` bug for Function would pass.
6. src/ui/palette.rs:56-60 — `open()` reset untested: reopening after a query/selection should start fresh (card: "fresh search"). Nothing drives open → type → close → open.
7. No-result paths untested: Enter with no match (empty vec; `results.get` → `None`) and Enter on an empty catalog must return `None` and not panic; whitespace-only / padded query (`"  orders "` trim) too.
8. src/ui/palette.rs:390-404 — `typing_after_opening_filters_the_list` comment claims focus "from the first frame", but `choose` runs an empty frame before the `Text` event, so first-frame focus is not tested; it would pass if focus were requested only from the second frame. Send the text in the first frame (or rename the claim). Also, nothing asserts the box holds focus after `open()` when another widget had it.
9. src/ui/palette.rs:213-240 — `parts` camel-case rules (acronym run `HTMLParser` → `HTML`,`Parser`; digits; leading/consecutive `_`; non-ASCII) are only hit via `OrderLines`. The acronym branch (`chars.peek()` lowercase) is untested; a regression there is silent.
10. src/ui/palette.rs:254-262 — multi-char lowercase (the stated reason for `lower`, e.g. `İ`) has no test; fine to drop the claim or add one.

Verified OK: tier order, word order, `ord li` for both naming styles, ties by length, quote escaping on Ctrl+Enter, Esc closes, choose closes, click, centering.

VERDICT: accept

KANBAN-DONE P-17
