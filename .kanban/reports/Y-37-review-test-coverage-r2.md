# Y-37 review — test-coverage (r2)

Ran `cargo test --lib console_strip`: 9 pass.

## r1 findings

1. Grid below strip — fixed. `a_key_tab_draws_one_strip_and_no_editor` asserts the grid top is 0..80 below the strip, and that unfolding moves it down more than 100.
2. Key-tab typing — fixed. `typing_in_an_unfolded_key_tab_leaves_its_editor_open` asserts the key is dropped, the editor is open and there is no strip. `sync_table` now frees a Key tab through `free_console`.
3. Per-tab fold — fixed. `every_generated_tab_folds_on_its_own` unfolds tab A, opens tab B (folded), reselects A (still unfolded).
4. `folds_console` guard — fixed by removal. The flag is now private and `free_console` clears it with the source; the free-tab tests cover it for Index and Key.
5. Regenerated request — fixed. `a_regenerated_request_keeps_the_index_tab_folded` calls `run_index_query` and asserts the strip, the index source and no editor. It calls the run directly, not Apply; accepted.
6. Unfolded full text — fixed. `clicking_the_strip_unfolds_the_full_request` uses an index request with a body and asserts the editor node holds `match_all`, which the strip lacks.
7. Long-command test — now read through the harness via `strip_line`. Accepted.

## New defects from the fixes

None found. `strip_line` takes the widest node value on the strip's row left of `console`. That is sound for these tests.

VERDICT: accept

KANBAN-DONE Y-37
