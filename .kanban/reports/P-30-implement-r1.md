# P-30 — implement report (r1)

## Changed

| File | What |
|---|---|
| `src/ui/ai_panel.rs` | the whole card: `AiAction`, `AiPanel` (`new`, `apply`, `started`, `show`), private `select_provider`, `show_controls`, `show_provider`, `show_answer`, `Presses`, `Usable`, `usable`, `action`, `pressed_task`, `show_block`, `mod tests` (15 tests) |

Only that file: `git show --stat HEAD` → `src/ui/ai_panel.rs | 736 +++++++-`. `Cargo.toml`
untouched, no new dependency, no `#[allow(..)]`, no `unwrap()`/`expect()` anywhere.

Commit `e2f367e` on `kanban/P-30` (not pushed).

## Design as built

- Exact architecture signatures: `AiAction::{Request{task,include_rows,provider_id}, Cancel, Insert,
  Replace, Run}`, `apply(&AiEvent)`, `started(u64)`,
  `show(&mut Ui, &[&AiProvider], bool) -> Option<AiAction>`. `AiAction` derives `Clone, Debug,
  PartialEq` so the mapping can be asserted.
- State: `input, answer, request_id: Option<u64>, include_rows, provider: Option<i64>, failure`.
  `request_id: Option<u64>` replaces the hint's `request_id` + `running` pair — one source of truth
  for "running" (`is_some()`), so the two can never disagree. `failure` is the extra field the AC
  "failure shown in red" needs: the runner's message is kept and drawn with
  `ui.visuals().error_fg_color` until the next `started`.
- `apply`: chunk/Done/Failed only when `Some(request_id)` is the followed one; anything else is
  ignored, which is what keeps the runner's `Failed("cancelled")` for a replaced request from
  killing the live answer.
- `started`: answer cleared, failure cleared, `include results` back to off (single-use per AC).
- `show`: no providers → `Configure an AI command in Settings`, no action. Else combo + checkbox,
  question box, `Ask` `Explain` `Optimize` `Format` `Fix error` and (right-aligned) `Cancel`, then
  the failure, the answer text and one read-only code box per `sql_blocks(&answer)` with
  `Insert` `Replace` `Run`. Blocks are re-read from the text every frame, so a block that is still
  streaming already has its buttons.
- Button gating is one pure `usable(input, provider, has_error, running)` used for the
  `add_enabled` state; the presses are mapped by a second pure `action(presses, input, provider,
  include_rows)`. `Fix error` is only usable with `has_error`, no task is usable while running or
  without a provider, `Ask` only with a non-blank question, `Cancel` only while running.
- Provider combo: `select_provider` keeps the selection while it is on the list the app passed,
  else preselects `is_default`, else the first entry — a provider the profile may not use is never
  left selected. A provider without a stored id cannot be asked (`Request` carries `i64`).
- Ctrl+Enter is consumed only while the question box has focus (`ui.make_persistent_id(QUESTION_ID)`
  + `Memory::has_focus`), so the editor's Ctrl+Enter Run (N-02) is not stolen when the AI box is not
  the focused widget; the shortcut is consumed before the `TextEdit` is added, so the box does not
  eat the Enter as a newline.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished` with no warnings; `cargo test -q` → **403 passed, 0 failed, 3
ignored** (15 of them `ui::ai_panel`, also green from a fresh target dir
`CARGO_TARGET_DIR=/tmp/p30-fresh-target`: 403 passed, 15 ai_panel tests discovered).

Spot-check — each mutation breaks exactly one test, then reverted:

| Mutation | Failing test |
|---|---|
| Ctrl+Enter consumed without the focus gate | `ctrl_enter_asks_only_while_the_question_box_has_focus` |
| Explain→Optimize / Format→Optimize mapping | `each_button_asks_for_its_own_task` |
| `include_rows: false` hardcoded | `a_request_carries_the_row_flag_and_the_selected_provider` |
| `Failed`/`Chunk` guard on the request id dropped | `an_end_of_another_request_does_not_end_the_current_one`, `done_ends_the_request_and_a_late_chunk_is_dropped`, `apply_appends_only_chunks_of_the_current_request` |
| `started` keeps the row flag / the old answer | `started_clears_the_previous_answer_and_the_row_flag` |
| `fix: sendable` (ignores `has_error`) | `fix_error_is_usable_only_with_an_error` |
| stale provider kept / default not preselected | `the_default_provider_is_preselected_and_a_gone_one_is_replaced` |
| `Ask` question not trimmed | `ask_carries_the_trimmed_question` |
| `Cancel` no longer first in `action` | `cancel_presses_cancel` |

## Left open

- Wiring is P-31: the panel never reads the editor or the result set — it sends the `Task`, the row
  flag and the provider id, and turns block buttons into `Insert`/`Replace`/`Run`. `Run` of a block
  has to go through the normal run gate there.
- Block buttons (`Insert`/`Replace`/`Run` per code box) and the red failure label are drawing paths;
  per the brief drawing is exempt, so they are not click-tested. The one frame-driven test is the
  Ctrl+Enter mapping (`ctx.run_ui` + `Memory::request_focus`, no shape assertions) plus one
  assertion that the empty-provider panel says `Configure an AI command in Settings` and asks for
  nothing.
- Nothing else on the board was touched.

KANBAN-DONE P-30
