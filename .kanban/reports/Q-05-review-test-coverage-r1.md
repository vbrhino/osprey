# Q-05 review — test-coverage (r1)

`cargo test -q`: 644 passed. All acceptance criteria have a test; gaps below.

## Findings

1. src/ui/profiles.rs:269 / :111 — `FormAction::Cancel` (Cancel button, and modal close via Esc/click-outside) has no test — a Cancel that keeps `manager.form` open, or one that returns a Save, goes unnoticed; Cancel is half of the new `FormAction` contract.
2. src/ui/connect.rs (`validate_index`) + src/ui/profiles.rs:~240 — `" 7 "` passes validation (trimmed) but the form only drops blank databases, never trims; the saved database stays `" 7 "`. No test covers a padded index through Save. Either trim on save or refuse; add the test that pins the choice.
3. src/ui/app/tests/connection.rs:354 — `the_bar_text_stays_readable_on_every_environment_colour` now only asserts BLACK; the WHITE branch of `bar_text` has no test left, so `bar_text` returning BLACK always passes. Add one direct case with a dark colour.
4. src/ui/profiles.rs (`the_kind_selector_carries_the_form_to_the_other_default_port`) — only the Mssql→Redis click is driven through the UI; the typed-port-survives path is tested on the helper only (as the card allows), but the form switches the port also on an existing profile (`id: Some`), while the card says "on a new profile". No test pins either reading (edit of a saved Redis profile on 6379 → Mssql).
5. src/ui/profiles.rs (colour picker) — nothing drives the picker itself: that a change sets `profile.color = Some(..)` and that an untouched swatch leaves `None` (the `.changed()` guard). `a_picked_colour_is_saved_with_the_profile` sets the field directly, so it does not cover the picker wiring. Low risk: the untouched case is partly covered by `an_edit_keeps_the_stored_password…` (colour stays `None`).

## Test value

- `a_debug_of_a_save_never_prints_the_password`, `the_form_covers_the_list_it_came_from`, `switching_kind_moves_a_default_port…`, Redis validation tests: each catches a concrete bug. No redundant tests found.

VERDICT: rework

KANBAN-DONE Q-05
