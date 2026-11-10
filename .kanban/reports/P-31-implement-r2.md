# P-31 — implement report (r2, rework of round 1)

## Changed

| File | What |
|---|---|
| `src/ui/app/ai.rs` | last error and `has_error` now come from the **tab on screen**; `fn ai_local_only(&self)` and free fn `failure(&Status)` replace the two duplicated expressions and the inline `Status::Failed` match; `send_ai` returns whether the thread took the command and `ask_ai` starts the panel following a request only after it was accepted |
| `src/ui/app.rs` | `editor_selection` holds the character **range** instead of an allocated `String`; `chars_between` returns `&str` and is called in `ai_context`; `editor_caret` doc says the range is low end first |
| `src/ui/app/tests/ai.rs` | 12 → 19 tests; selection derived by a real drag in the editor |
| `src/ui/app/tests/mod.rs` | imports `PROVIDER_GONE`, `AI_THREAD_STOPPED` |

Commit `118d950` on `kanban/P-31`, on top of `c509809`. Not pushed.

## Review findings → what happened

**architecture (rework)**

| Finding | Response |
|---|---|
| last error from `session.status`, not the active tab's `Tab::status` | `ai_context` uses `failure(&tab.status)`, `show_ai_panel` takes `has_error` from the same tab. Test `the_error_of_the_prompt_is_the_error_of_the_tab_on_screen`: tab 1 fails, tab 2 on screen → no `Last error` section; select tab 1 → its message is there. Mutation `failure(&self.session.status)` → that test fails |
| `last_error()` re-implemented inline; `local_only` computed twice | `fn ai_local_only(&self)` used by `show_ai_panel` and `ask_ai`; one free `failure(&Status)` used by `ai_context` and `show_ai_panel`; the private `last_error` method is gone |

**code-guidelines (accept)**

| Finding | Response |
|---|---|
| `chars_between` allocates every frame while text is selected | `editor_selection: Option<(usize, usize)>` — the range is stored, the buffer is sliced only when a request is built (`chars_between → &str`) |
| `ai_local_only` expression written twice | one helper |
| `Status::Failed` match duplicated | one free `failure(&Status)` |
| `ai_providers.clone()` into `Settings::new` | kept: `Settings::new(Vec<AiProvider>)` is the signature fixed in architecture.md, so the window owns its list and `reload_ai_providers` hands it a copy. Borrowing would mean changing that signature, which this card may not |

**test-coverage (rework)**

| Finding | Response |
|---|---|
| enforcement tested in one direction only | `the_local_only_rule_refuses_nothing_else`: local-only profile + local provider sends `AiCommand::Run`; profile without the rule + cloud provider sends `AiCommand::Run`. Mutations `if !provider.local` and `if local_only` each fail it |
| `allowed_providers` only tested with `local_only = true` | `a_profile_without_the_rule_lists_the_provider_that_leaves_the_machine`: the combo holds `cloud`. Mutation `.filter(\|p\| p.local)` fails it |
| `Replace` untested | `a_replaced_block_takes_the_buffer`. Mutation `Replace → insert_at_cursor` fails it |
| the selection is never derived in a test | `the_selection_of_the_buffer_travels_with_the_request`: a real drag in the editor — press past the last character, move back to character 12 with the button held — over `SELECT 'éé' FROM dbo.Orders`; the prompt holds the fenced `FROM dbo.Orders`. Mutation `&buffer[from..to]` (byte offsets) fails it |
| first vs last result set | `the_prompt_holds_the_first_result_set_of_the_tab`: two sets with distinct values, the prompt holds the first and not the second. Mutation `tab.sets.last()` fails it |
| `PROVIDER_GONE` and `AI_THREAD_STOPPED` untested | `a_request_for_a_provider_that_is_gone_is_refused` (nothing on the AI channel, refusal in the status line) and `a_request_the_ai_thread_cannot_take_is_said` (receiver dropped; status line says it **and** a chunk of that request id is not shown — the panel does not follow a request the thread never took). That second assertion found a real defect: `started` was called before the send, so a dead thread left the panel waiting for `Cancel` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished`, no warnings; `cargo test -q` → **611 passed, 0 failed, 4 ignored**
(19 in `ui::app::tests::ai`, was 12).

Spot-check — each mutation breaks exactly the named test, then reverted:

| Mutation | Test |
|---|---|
| `failure(&self.session.status)` | `the_error_of_the_prompt_is_the_error_of_the_tab_on_screen` |
| panel filter `local_only = false` | `a_local_only_profile_lists_only_the_providers_that_run_here` |
| filter `.filter(\|p\| p.local)` (ignores the profile) | `a_profile_without_the_rule_lists_the_provider_that_leaves_the_machine` |
| enforcement `if !provider.local` | `the_local_only_rule_refuses_nothing_else` |
| enforcement `if local_only` | `the_local_only_rule_refuses_nothing_else` |
| enforcement off | `a_local_only_profile_refuses_a_non_local_provider_before_anything_runs` |
| gone provider falls through | `a_request_for_a_provider_that_is_gone_is_refused` |
| `started` before the send | `a_request_the_ai_thread_cannot_take_is_said` |
| `include_rows: true` | `without_include_results_the_prompt_holds_no_rows` |
| `tab.sets.last()` | `the_prompt_holds_the_first_result_set_of_the_tab` |
| `chars_between` at byte offsets | `the_selection_of_the_buffer_travels_with_the_request` |
| Replace as Insert | `a_replaced_block_takes_the_buffer` |
| insert at the end of the buffer | `an_inserted_block_lands_where_the_cursor_stood` |
| Settings button does nothing | `the_settings_button_in_the_bar_opens_the_window_with_the_stored_providers` |
| providers not re-read after a save | `a_saved_provider_lands_in_the_store_and_the_panel` |
| side tab fixed to History | the tab test + the three panel tests |
| AI run past the gate (`send_run(sql, true)`) | `a_block_run_replaces_the_buffer_and_goes_through_the_gate` |
| `on_exit` without the AI stop | `the_ai_thread_is_shut_down_on_exit` |

## Left open

- `editor_caret` puts the two cursor ends in order. egui hands them back sorted already
  (`CCursorRange::two(17, 8)` reads back as 8..17), so the unordered case cannot be produced through
  the editor and no test reaches that `min`/`max`; it is kept as the guard `ui::editor::sql_to_run`
  also carries.
- The selection is read before the editor is drawn in the frame, so a request carries the selection
  of the previous frame — the editor itself reads its selection the same way.
- `Settings` keeps its own copy of the provider list (fixed signature); `reload_ai_providers` is the
  one place that hands it over.

KANBAN-DONE P-31
