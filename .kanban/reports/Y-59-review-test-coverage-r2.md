# Y-59 review: test-coverage, r2 (re-review of da0b8e8)

`cargo test -q`: 2040 passed, 0 failed.

r1 findings:
- key_tree folders not in id test: fixed. `scrolling_a_long_folder_list_asks_egui_for_no_new_focus_ids` draws 10 000 `folderNNNN:1` folders; shared `focus_over_a_scroll`.
- grid single column / union only: fixed. Two columns; per-frame id count must stay within 4 over 200 frames, plus the union bound.
- no click-after-scroll test: fixed. `a_click_after_a_scroll_selects_the_row_drawn_there` clicks a row the first screen never drew and asserts its `Selection`.
- perf thresholds unasserted: accepted as measurement-only (perf_load reports, never gates; out of unit-test scope).

New code from the fix (slot-state sync via `animate_bool_with_time`, `is_open()` instead of body):
- covered by `a_scroll_into_an_open_folders_slot_shows_no_stray_children` (key_tree) and `a_table_closed_while_its_tween_runs_stays_closed` (explorer); per the implement report both fail on r1 code.
- `asked_focus` dedup into `ui::asked_focus` keeps the index/topic/key tests intact.

No new defects in this facet.

VERDICT: accept

KANBAN-DONE Y-59
