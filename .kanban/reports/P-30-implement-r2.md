# P-30 — implement report (r2, rework of round 1)

## Changed

| File | What |
|---|---|
| `src/ui/ai_panel.rs` | the two defects below, `Usable`+`Presses` merged into one `Buttons`, `click_button` helper, tests 15 → 21 |

Only that file (`git show --stat HEAD` → `src/ui/ai_panel.rs | 479 +++---`). Commit `7e1dbcf` on
`kanban/P-30`, on top of `e2f367e`. Not pushed.

## Defects fixed

1. **Ctrl+Enter bypassed the Ask button** (architecture + code-guidelines + test-coverage 1).
   `show_controls` now reads
   `pressed.ask = usable.ask && (asked || asked_by_key)`, so the key gets no further than the Ask
   button is usable — no second request while one runs, none from an empty box. The shortcut is
   still consumed while the question box has focus, so it neither types a newline into the box nor
   leaks to the editor's Ctrl+Enter Run.
2. **One pressed block stopped the others being drawn** (found by the new block test, not reported):
   `action = action.or_else(|| show_block(ui, &block))` short-circuited the loop, so in the frame a
   block's button was clicked every later block vanished from the panel. Now
   `asked = asked.or(show_block(ui, &block))` — every block is drawn, the first action wins.

## Review findings → what happened

| Finding | Response |
|---|---|
| architecture: Ctrl+Enter bypasses `usable.ask` | fixed, test `ctrl_enter_starts_no_second_request` |
| architecture: `Usable`/`Presses` are two identical 6-bool structs | one `Buttons` struct, used for "usable this frame" and "pressed this frame" |
| code-guidelines: same Ctrl+Enter defect | fixed as above |
| code-guidelines: `show_answer` returns a known `None` through `action` | early `return None`; `asked` initialised inside the scroll closure |
| code-guidelines: `sql_blocks` re-parsed per frame | unchanged, as the finding says: answer-sized, and re-parsing is what makes the blocks follow the stream (test `a_block_is_offered_while_the_answer_is_streaming`) |
| code-guidelines: garbled test name | `a_blank_question_or_a_missing_provider_allows_no_task` |
| code-guidelines: six parallel bools, `add_enabled` six times | `Buttons` merged; a `click_button(ui, label, enabled)` helper now carries the `add_enabled(...).clicked()` boilerplate. The row still names each button: a `(label, flag)` array would trade those names for `pressed[3]` indices |
| test-coverage 1: Ctrl+Enter with a running request | `ctrl_enter_starts_no_second_request` — running panel and empty box, both expect `None`, and assert the box got no newline (the key is consumed) |
| test-coverage 2: block buttons untested | `each_block_button_carries_its_own_block` — two blocks, two `Run` buttons drawn, `Insert`/`Replace` of the first carry `SELECT 1`, `Run` of the second carries `SELECT 2`. This test found defect 2 above |
| test-coverage 3: streamed text, half-open fence, failure in red | `a_block_is_offered_while_the_answer_is_streaming` (answer text drawn; the open block already offers `Insert` with its SQL so far) and `a_failure_is_shown_in_red_until_the_next_request` (galley colour equals `error_fg_color`, gone after `started`) |
| test-coverage 4: combo untested | `the_combo_lists_the_allowed_providers_and_reaches_the_request` — default preselected, closed combo shows only that, open combo lists every allowed provider, picking one and pressing Ask yields `provider_id` of the picked one |
| test-coverage 5: checkbox not end to end | `the_row_flag_travels_with_the_request_and_resets` — off by default, tick → request carries `true`, after `started`+`Done` the next request carries `false` again |
| test-coverage 6: priority among simultaneous presses | one assertion in `each_button_asks_for_its_own_task`: Explain+Format → Explain |
| test-coverage 7: provider with `id: None` | assertion in `the_default_provider_is_preselected_and_a_gone_one_is_replaced`: no id → nothing selected |
| test-coverage 8: `has_error` never reaches `show` | `frame` takes `has_error`; `fix_error_needs_the_error_of_the_session` clicks `Fix error` with the flag off (`None`) and on (`Request { FixError }`) |

Frame tests drive real egui frames (`ctx.run_ui` with a fixed `screen_rect`), find a widget by the
galley it drew and click its centre — no shape assertions beyond "is this text drawn". The pure
`a_request_carries_the_row_flag_and_the_selected_provider` of round 1 was dropped: the combo and
checkbox frame tests now cover the same mapping end to end.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished`, no warnings; `cargo test -q` → **409 passed, 0 failed, 3
ignored** (21 in `ui::ai_panel`). Also green from a fresh target dir
(`CARGO_TARGET_DIR=/tmp/p30-fresh2 cargo test -q` → 409 passed).

Spot-check — each mutation breaks the named test(s), then reverted:

| Mutation | Failing test |
|---|---|
| `pressed.ask = asked \|\| asked_by_key` (ungated key) | `ctrl_enter_starts_no_second_request` |
| shortcut not consumed | `ctrl_enter_asks_only_while_the_question_box_has_focus`, `ctrl_enter_starts_no_second_request` |
| `or_else` back in the block loop | `each_block_button_carries_its_own_block` |
| `has_error` never passed to `usable` | `fix_error_needs_the_error_of_the_session` |
| combo selection dropped in `select_provider` | `the_combo_lists_the_allowed_providers_and_reaches_the_request` |
| `Insert` emits `Replace` | `each_block_button_carries_its_own_block` |
| failure drawn as a plain label | `a_failure_is_shown_in_red_until_the_next_request` |
| blocks not read from the answer | `each_block_button_carries_its_own_block`, `a_block_is_offered_while_the_answer_is_streaming` |
| `fix: sendable` (ignores the error) | `fix_error_is_usable_only_with_an_error`, `fix_error_needs_the_error_of_the_session` |
| `started` keeps the row flag | `started_clears_the_previous_answer_and_the_row_flag`, `the_row_flag_travels_with_the_request_and_resets` |
| `Chunk` guard on the request id dropped | `apply_appends_only_chunks_of_the_current_request`, `done_ends_the_request_and_a_late_chunk_is_dropped` |
| first-pressed-button order changed | `each_button_asks_for_its_own_task` |

## Left open

- Wiring is P-31: the panel sends `Task` + row flag + provider id and turns block buttons into
  `Insert`/`Replace`/`Run`; `Run` of a block has to go through the normal run gate there.
- Deliberately not changed: the answer is shown as text *and* as code boxes (the AC asks for both),
  and `sql_blocks` runs per frame on the text so far.
- Nothing else on the board was touched.

KANBAN-DONE P-30
