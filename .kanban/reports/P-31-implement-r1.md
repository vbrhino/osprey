# P-31 — implement report (r1)

## Changed

All inside the `ui::app` module (the boundary `src/ui/app.rs` and the files P-35 split out of it).
Commit `c509809` on `kanban/P-31`, on top of `6481c43`. Not pushed.

| File | What |
|---|---|
| `src/ui/app.rs` | `ai: AiHandle` field and `ai::runner::spawn` in `App::new`; `with_worker` takes the handle; `AiPanel`, `ai_providers`, `ai_error`, `ai_request_id`, `Settings`, `settings_open`, `side: Side`, `editor_selection` fields; `open_ai_providers`; `drain_ai_events`; `editor_cursor` → `editor_caret` (caret **and** selection) with `byte_at`/`chars_between`; `mod ai;`; `on_exit` ends the AI thread |
| `src/ui/app/ai.rs` (new) | `show_ai_panel`, `apply_ai_action`, `ask_ai`, `send_ai`, `ai_context`, `last_error`, `show_settings`, `apply_settings_action`, `reload_ai_providers`, `allowed_providers` |
| `src/ui/app/view.rs` | right panel is the side panel with `History` / `AI` tabs (`show_side_panel`); `Settings` button in the connection bar (connected and not connected); `ai_error` in the status line; `HISTORY_WIDTH` → `SIDE_WIDTH` |
| `src/ui/app/tests/ai.rs` (new) | 12 tests |
| `src/ui/app/tests/mod.rs` | `app_on_channels` passes an `AiHandle`; `ai_without_a_thread`, `hold_ai`; shared `click_in`, `table`, `seed`; `SIDE_WIDTH` |
| `src/ui/app/tests/{catalog,panels,run}.rs` | follow the moved helpers, the renamed constant and the new `with_worker` argument |

## Acceptance criteria

- **two tabs + Settings button** — `show_side_panel` draws `History`/`AI` selectable labels over the log or the AI panel; `Settings` in the connection bar sets `settings_open`, the window is drawn each frame by `show_settings`.
- **request builds the context** — `ai_context` fills `ContextInput` from the tab on screen: its buffer, `editor_selection` (the char range egui holds for the editor, read in `show_editor`), the session's `Status::Failed` message, `tab.sets.first()`, and `objects_of(catalog, session.context)`; then `build` → `prompt` → `AiCommand::Run`.
- **`ai_local_only`** — `allowed_providers` filters the list handed to the panel, and `ask_ai` re-checks the provider id before a context is read or a command sent (`LOCAL_ONLY` in the status line).
- **`include results`** — the panel's flag travels into `ContextInput::include_rows`; without it `build` leaves the `Result` section out.
- **Insert / Replace / Run** — `insert_at_cursor` (the caret egui holds), `editor.set_text`, and `set_text` + `run`, which goes through `decide` like any other run.
- **thread shut down** — `on_exit` sends `AiCommand::Shutdown` before the worker's.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished`, no warnings; `cargo test -q` → **604 passed, 0 failed, 4 ignored**
(12 in `ui::app::tests::ai`).

Spot-check — each mutation breaks exactly the named test, then reverted:

| Mutation | Test |
|---|---|
| panel handed every provider | `a_local_only_profile_lists_only_the_providers_that_run_here` |
| `ask_ai` enforcement off | `a_local_only_profile_refuses_a_non_local_provider_before_anything_runs` |
| `include_rows: true` in the context | `without_include_results_the_prompt_holds_no_rows` |
| no `ai_panel.started(id)` | `the_panel_follows_the_answer_of_the_request_the_app_started` |
| catalog not passed | `a_request_carries_the_buffer_and_the_schema_of_its_database` |
| selection and error not passed | `the_selection_and_the_last_error_travel_with_the_request` |
| insert at the end of the buffer | `an_inserted_block_lands_where_the_cursor_stood` |
| Settings button does nothing | `the_settings_button_in_the_bar_opens_the_window_with_the_stored_providers` |
| providers not re-read after a save | `a_saved_provider_lands_in_the_store_and_the_panel` |
| side tab fixed to History | the tab test + the three panel tests |
| AI run past the gate (`send_run(sql, true)`) | `a_block_run_replaces_the_buffer_and_goes_through_the_gate` |
| `on_exit` without the AI stop | `the_ai_thread_is_shut_down_on_exit` |

## Notes / left open

- The selection is read from egui's `TextEditState` for the editor buffer in `show_editor` (the same
  state the palette's insert position comes from) and cached in `editor_selection`: `Editor::selection`
  is private and `ui/tabs.rs` and `ui/editor.rs` are outside this card's boundary. It is therefore one
  frame old when the AI panel is drawn — the panel is drawn before the editor in the frame, and the
  editor itself reads its selection at the start of the frame the same way.
- `Editor::set_text` clears the editor's selection, so `Replace`/`Run` also clear `editor_selection`
  indirectly: the next frame finds no cursor range and reports no selection.
- The AI panel is only reachable while connected, like the log; the Settings window opens while not
  connected too, so a provider can be configured before the first connection.
- `Cancel` is wired to `AiCommand::Cancel`; the panel shows the failure the thread reports back.
- Not covered by a test: `PROVIDER_GONE` and `AI_THREAD_STOPPED` are defensive branches (the panel
  re-selects a listed provider every frame, and the thread only dies if the app is already going
  away); a test for either would only restate the branch.

KANBAN-DONE P-31
