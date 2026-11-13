# Y-18 review — test-coverage r1

Diff: `src/ui/app.rs` (+1 `quit_shortcuts.clear()`), `src/ui/app/tests/ctrl_a.rs` (+1 test `command_q_does_not_quit_the_app`).

Mutation check (scratch copy of HEAD, fix line removed):
- full test: FAILS, only at the options assert (`the app leaves a quit shortcut on`).
- same test with the options assert removed: PASSES.

## Findings

1. src/ui/app/tests/ctrl_a.rs:~203-208 — the COMMAND+Q key press, `run_without_close` and `still_drawing` do not guard the fix. With `quit_shortcuts.clear()` removed they still pass; the kittest harness does not run egui's native quit-shortcut handling, so no Close command is ever emitted. The test is useful only through the options assert. AC1 ("kittest: COMMAND+Q sends no ViewportCommand::Close") is met in form only. The key-press half catches no plausible bug. It would catch a Close from an app-level handler for Q, but none exists. Fix: either say in the test comment that the behavioural half only guards app-level handlers, or drop it and keep a dedicated options test.
2. src/ui/app/tests/ctrl_a.rs:~190-210 — AC2 ("the App's egui options have no quit shortcut") has no separate test. It is an inline assert inside the AC1 test, so a failure reads as "quit" when the real cause is the options. Fix: split into `app_has_no_quit_shortcut` (options assert only) and the keypress test. This is minor.
3. src/ui/app/tests/ctrl_a.rs:~211 — the failure message inside the shared helper `run_without_close` says "Ctrl+A asked the window to close", which is misleading when raised from the COMMAND+Q test. Minor.

## Edge cases

- Ctrl+Q vs Cmd+Q: `Modifiers::COMMAND` maps to Ctrl on non-mac and Cmd on mac, so the test covers both. Fine.
- The empty-options assert covers every chord, not just Q (e.g. a re-added `Ctrl+W`), so it is the right guard.

## Verdict

AC2 is effectively covered (the assert fails on regression). AC1's behavioural part is vacuous but the card's intent is protected by the options assert. This is a weakness, not a defect.

VERDICT: accept

KANBAN-DONE Y-18
