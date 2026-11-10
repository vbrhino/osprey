# P-23 — implement r2

Branch `kanban/P-23`, commit `4d3e871` ("P-23: rename the tab in place and cover the close and pin
edges"). Only `src/ui/tabs.rs` touched (+220/−37).

## Findings fixed

**architecture — rename never commits (real defect, not just untested).**
`request_focus()` ran every frame, so `lost_focus()` was never true and the box kept stealing the
keyboard. Now the box appears in the frame *after* the double click and asks for the keyboard once
(new private `draft_focused`); Enter or clicking away surrenders focus and the next frame commits
the trimmed title. Extracted the box into `rename(ui, draft, focus) -> bool`.

**test-coverage — missing close/pin cases.** Added:

- `closing_the_only_tab_while_it_runs_leaves_no_query_running` (start on the only tab, `close(0)`).
- `closing_the_shown_tab_shows_the_one_beside_it` — right-most (`select(2)`, `close(2)` → `Query 2`)
  and middle (`select(1)`, `close(1)` → `Query 3`).
- `closing_a_tab_on_the_right_keeps_the_running_tab_running` — start in tab 0, `close(1)`,
  `running(id)` still tab 0.
- `pin_copies_the_numbered_set_titled_by_number_and_minute` — two sets, `pin(1)`, label `Result 1`,
  the second set's cell, and the clock compared against the local clock read before and after the
  pin (so `%M:%S` fails), copy surviving `start`.
- `double_clicking_a_tab_title_renames_it_in_place` and
  `renaming_a_tab_to_spaces_keeps_the_title_it_had` — the strip is driven for real (double click at
  the drawn title's centre, Ctrl+A, typed text, Enter), so the rename path and its empty/trim guard
  are now covered; the rename logic stayed in `show_bar`, no private helper is tested.
- Dropped the `set_text` half of `new_starts_with_one_empty_query_tab`.

**code-guidelines — minors.** `default_title` builds the candidate title once per number instead of
per tab per number; the commit takes the draft with `std::mem::take` instead of cloning it.

## Mutation check (each mutation now fails a test)

`running = None` gone from the only-tab close · `.min(len-1)` dropped · running index decremented
for any closed index · `sets.first()` for any `set_index` · hard-coded `Result 0` · clock as
`%M:%S` · title separator not `—` · focus asked every frame (the r1 defect) · focus never asked ·
no commit on lost focus · empty title accepted · no trim. All CAUGHT.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: `cargo fmt --check` no diff, clippy `Finished` with no warnings, `cargo test -q` → 499
passed, 0 failed, 4 ignored (lib; 18 of them `ui::tabs`), 43 ignored (live), 2 passed (example).

## Open points

- `Tabs` now carries three private strip fields (`renaming`, `draft`, `draft_focused`) beyond the
  `tabs, active, running` in `architecture.md`. P-24 must not assume the struct is pure data; the
  overseer may want them noted there — this card may not edit `architecture.md`.
- `pin` still titles the copy `Result {set_index} — HH:MM` (literal AC), while `app.rs` labels
  result tabs 1-based (`Result 1 (n rows)`); one line (`set_index + 1`) if the overseer wants them
  to match.
- Unchanged from r1 for P-24: `Editor::show` keys its `TextEdit` on one persistent id, so only the
  active tab's editor may be drawn per frame; `Tab` has no constructor, so a definition tab is
  opened with `add()` plus setting `active().title` / `set_text`.
- The rename test needs five frames (double click → box takes the keyboard → typing → Enter →
  commit); that is egui's timing, not a slowness in the strip.

KANBAN-DONE P-23
