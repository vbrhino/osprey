# F-16 review — test-coverage, round 2

`cargo test -q`: 1380 passed, 0 failed.

## Round 1 findings

1. Fixed. `snippets_head_the_popup_with_the_exact_abbreviation_first` checks that `sel` comes before `selt`, that snippets come before the `SELECT` keyword candidate, and that the "snippet" detail is drawn.
2. Fixed. `tab_visits_the_stops_in_number_order_with_zero_last` uses the template `$2a$1b$0 $x`. It checks the order of the stops, `$0` last, and that a `$` with no digit stays as text. `a_template_without_stops_leaves_the_cursor_behind_it` covers a template with no stops.
3. Mostly fixed. `loading_a_new_buffer_forgets_the_pending_stops` covers `set_text`. The `$0` visit is covered. Still untested: the negative (deletion) path of `follow_stops`, and Tab after the last stop. Neither is blocking.
4. Fixed. `t.sel` is a case in `tab_leaves_hidden_and_qualified_words_alone`.
5. Fixed. `snippets_belong_to_their_engine` covers both directions of the user-snippet engine filter, and the Redis and Elastic built-ins.
6. Fixed. `editing_the_snippets_emits_only_complete_rows` drives the settings window through a real Delete press. The window emits only the complete rows.
7. Fixed. `a_saved_snippet_is_written_and_loaded_at_the_next_start` covers the write through `apply_settings_action` and the load at startup into `Settings`.
8. Fixed. `unreadable_snippet_text_and_bad_entries_are_dropped_not_fatal` covers garbage text, a non-array value, a bad engine and a missing field.
9. Fixed. The string and comment cases now include the doubled-quote forms (`''`, `""`, `]]`). The assertion is the exact text, with a trailing tab also allowed. That still fails if an expansion happens.

## New defects from the fixes

None.

VERDICT: accept

KANBAN-DONE F-16
