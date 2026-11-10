# P-16 review — test-coverage, round 2

Scope: `git diff build...HEAD` (ae45b6d + 94fe01f). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (465 passed).
Probes and the mutant below were run in a scratch copy, not in the worktree.

All seven round-1 findings are addressed:
- The fix for the popup staying open is guarded by `typing_a_space_closes_the_popup` and `a_character_that_ends_the_word_closes_the_popup`.
- `apply_candidate` has direct unit tests.
- `probe_range` is gone.
- The Up key, the stronger position test, Shift+Enter, and Explain with a selection or on blank text are now tested.

## Findings

1. `src/ui/editor.rs:169` (`held = … && !typed_something`) — no test kills the mutant that drops `&& !typed_something`. With that mutant all 35 editor tests pass, and the round-1 bug comes back through Ctrl+Space:
   - Ctrl+Space on `SELECT * FROM `, then type a space, then Enter → `"SELECT * FROM  [orders]"`.
   - The real code gives `"SELECT * FROM  \n"`, which is correct.

   Why it matters: the new `held` state is exactly what keeps an empty-word popup up. The tests only cover "Ctrl+Space keeps it up" (`ctrl_space_opens_the_popup_on_an_empty_word`) and never "typing ends the hold". The two existing close-on-typing tests open the popup by typing, so `held` is false there.

   Add a test: Ctrl+Space on an empty word, type a space, assert the popup is gone and that Enter writes `\n`.

VERDICT: rework

KANBAN-DONE P-16
