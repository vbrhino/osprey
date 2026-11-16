# Y-29 review — test-coverage (r2)

`cargo test -q` passes (1692 + the rest, 0 failed). r1 findings, against 0202c6b:

1. Sticky path via menu: fixed. `switching_off_sticky_path_in_the_menu_takes_the_pinned_path_off_the_tree` asserts the pinned path is present first, then gone, and saved.
2. Restart: fixed. Row counts is switched off before the restart; the test asserts the `Preferences` value and the tree without counts.
3. Menu's own marks: fixed. The Tree submenu is checked after the choice and after the restart.
4. Text size: fixed. Compared relatively against an untouched app (Compact < Normal < Big, spacing, indent), plus a return to Normal.
5. Long list: fixed. Asserts the last row ends within one row pitch of the list's end (scroll-bar bottom).
6. All settings vs gear: fixed. The gear is clicked and the two drawn windows are compared.
7. Pixel-pitch `under()`: fixed. `entry_center` finds the glyph-free menu entry by exact text; `under()` is removed.

No new defects in the changed tests: the one-transaction save is covered by the existing round-trip test.

VERDICT: accept
KANBAN-DONE Y-29
