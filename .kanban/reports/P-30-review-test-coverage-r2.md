# P-30 review — test-coverage (r2)

Checked against commit 7e1dbcf. fmt and clippy clean; `cargo test -q` passes (409 tests).

## r1 findings

1. Ctrl+Enter bypassed `usable.ask` — fixed. The shortcut is now gated by the Ask button's usability. `ctrl_enter_starts_no_second_request` covers the running case.
2. Insert/Replace/Run untested — fixed. `each_block_button_carries_its_own_block` clicks the real buttons.
3. Streaming blocks and the red failure — fixed. `a_block_is_offered_while_the_answer_is_streaming` and `a_failure_is_shown_in_red_until_the_next_request`.
4. Provider combo — fixed. `the_combo_lists_the_allowed_providers_and_reaches_the_request` goes through the combo to `provider_id`.
5. `include results` end to end — fixed. `the_row_flag_travels_with_the_request_and_resets`.
6. Simultaneous presses — optional, left as is. OK.
7. Provider with `id: None` — minor, left as is. OK.
8. `has_error` through `show` — fixed. `frame` takes `has_error`, and `fix_error_needs_the_error_of_the_session` drives it.

## New defect check

- One non-reproducible failure: the first full `cargo test -q` after the build failed `the_combo_lists_the_allowed_providers_and_reaches_the_request` at the final `assert_eq!(asked, ...)` (ai_panel.rs:872). I then ran it 70+ times (full suite, `ai_panel` filter, and the single test under CPU load) with no failure. Likely an egui frame-timing flake: the test chains four frames, and its click positions come from the previous frame's shapes. It is not blocking. If it recurs, give the chained clicks a settling frame between them.

VERDICT: accept

KANBAN-DONE P-30
