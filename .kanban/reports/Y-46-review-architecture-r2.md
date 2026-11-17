# Y-46 review — architecture, round 2

fmt, clippy `-D warnings` and `cargo test` all green.

## Round-1 findings
1. Debounce — fixed. `changed` is stamped on every `mark_index_view`; the write runs only once `SAVED_AFTER` has passed since the last change; the window is woken for that moment; a refusing store keeps `pending` and is retried after another second.
2. Flush on exit — fixed. `on_exit` calls `write_index_views()`.
3. Duplicate type lookup — fixed. One `App::field_types` serves `active_types` and `view_of_active_tab`; precedence is the same in both.
4. Per-tab state outliving its tab — fixed. `forget_closed_index_views` drops `layout`/`types` of closed tabs each frame.
5. Layout/IndexView field overlap — was a no-action note; unchanged, acceptable.

## New defects from the fixes
None. `.keyword` type kept for sorted full-text fields, `server_name_of` helper and `checked_add_signed` are small and correct.

VERDICT: accept

KANBAN-DONE Y-46
