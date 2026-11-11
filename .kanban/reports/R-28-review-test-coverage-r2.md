# R-28 review — test-coverage, round 2

Full suite in a scratch copy at HEAD: 971 passed, 0 failed. Mutations (scratch copy only):

| r1 finding | fix | mutation → result |
|---|---|---|
| 1 caret names | `index_tree::the_caret_is_named_by_what_a_click_does` | open-caret renamed "Expand" → FAILS |
| 2 "Not connected" | closed profile in fixture; name asserted | "Not connected"→"Connected" → FAILS |
| 3 "Filter" | added to asserted names | covered by same loop |
| 4 hover text | `theme::icon_label_is_named_and_says_its_name_on_hover` | `.on_hover_text` removed → FAILS |
| 5 key_tree/explorer | no change needed | n/a |

No new defect: the added fixture profile only adds a node; the `conn_tree` refactor to a tuple is behaviour-neutral and covered.

All fixed.

VERDICT: accept

KANBAN-DONE R-28
