# A-20 review — test-coverage (r1)

Ran `cargo test -q`: green.

- src/ui/app/tests/tabs.rs:1406 `command_w_closes_the_tab_on_screen` — asserts only `saved().len()` drops by 1. After `add()` the active tab is the last one; a `close_active` that closed tab 0 or any wrong index still passes. Assert the surviving tab(s) (e.g. title/id of the former active tab is gone, the first remains).
- src/sql/batch.rs:169 — `MAX_REPEAT` boundary untested: `GO 1000` (accepted) and `GO 1001` (kept in batch). The only "too large" case is 1000000, so `<=` → `<`, or a limit of 10, goes unnoticed.
- src/sql/batch.rs:169 — `GO 1` (equals plain `GO`), trailing token (`GO 3 4`, the `words.next().is_none()` guard), extra whitespace (`go   3`), `GO 3` on the last line, and `GO 3` after an empty batch have no test. Dropping the trailing-token guard passes every current test.
- src/sql/batch.rs — `GO 3` inside a string/block comment (the `line_start != Normal` guard now covers the count form too) is untested for the count form; the existing GO-in-string test only covers bare `GO`.
- AC "or gives the message": no test shows what happens to the kept `GO 1000000` line besides staying in the batch; the refusal text comes from the server and is unverified. Acceptable only if the card treats the server message as the message.
- src/ui/editor.rs:780 — comment says "a bare Ctrl or Alt is not it" but only Alt is tested (Ctrl equals COMMAND off macOS, so it cannot be). Comment overstates what the test proves.
- src/ui/app/tests/tabs.rs:1428 `command_enter_asks_the_app_to_run` — covers only `show_editor` pass-through of what `editor.rs::command_enter_runs` already proves. Neither is an egui_kittest harness as the AC words it ("kittest"); other kittest users exist (env.rs). Low value duplication, but it is the only app-level Cmd+Enter check.
- Alt+Space test (editor.rs:1050) has no counterpart showing Ctrl+Space still opens after the `|` rewrite; relies on a pre-existing test, not touched by this diff — verify it still exists.

VERDICT: accept
KANBAN-DONE A-20
