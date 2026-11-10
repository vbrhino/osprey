# P-31 review — test-coverage (r2)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean. `cargo test -q`: 611 passed, 0 failed. Drag-selection test rerun 3×: stable.

## r1 findings

- Local-only enforcement, both directions — fixed: `the_local_only_rule_refuses_nothing_else` (tests/ai.rs) sends `Run` for a local provider on a local-only profile and for a cloud provider on a normal profile. Catches both `if !provider.local` and `if local_only`.
- `allowed_providers` ignores profile — fixed: `a_profile_without_the_rule_lists_the_provider_that_leaves_the_machine`.
- `Replace` untested — fixed: `a_replaced_block_takes_the_buffer` (a buffer of `SELECT 1` is replaced by `SELECT 2`). This catches an insert in place of a replace, which would leave text such as `SELECT 1SELECT 2`.
- Selection never derived — fixed: `the_selection_of_the_buffer_travels_with_the_request` drags backwards over `SELECT 'éé' FROM dbo.Orders`. Slicing by byte offsets (bytes 12..27 are not chars 12..27) changes the cut text. An unordered range panics in the slice. Either bug fails the test.
- First result set — fixed: `the_prompt_holds_the_first_result_set_of_the_tab` (first set present, second absent).
- `PROVIDER_GONE` / `AI_THREAD_STOPPED` — fixed: `a_request_for_a_provider_that_is_gone_is_refused`, `a_request_the_ai_thread_cannot_take_is_said`. The second test also catches a regression where `started` runs before the send: request 1's chunk would then show.

## New code from the fix
- The last error now comes from `tab.status` instead of `session.status`. `the_error_of_the_prompt_is_the_error_of_the_tab_on_screen` covers it in both directions (the clean tab gets no error, the failed tab gets its own).
- `send_ai` now returns `bool`. Its new early return is covered by the dead-thread test.

No findings.

VERDICT: accept
KANBAN-DONE P-31
