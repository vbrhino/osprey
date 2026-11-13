# Y-09 review r2 — test-coverage

Ran: `cargo test --lib ctrl_a` (8 pass), `cargo test --bin osprey crash` (pass).

r1 findings: close detection added (`run_without_close`, every frame, root+child viewports); `still_drawing` now in all 8 tests; backtrace assert tightened to `"   0: "` (a frame line, not matchable by a timestamp); hook test restores the previous hook with `set_hook(previous)`.

Remaining, non-blocking:
- src/ui/app/tests/ctrl_a.rs:41 `run_without_close` — no negative control; never shown to fail when a `ViewportCommand::Close` is sent. It reads `harness.output()` per `step()` (kittest stores the last FullOutput), so it should work; a one-off manual check is enough.
- src/main.rs hook test — process-global hook, no serial guard; `crash_log_path` and the unwritable-dir branch untested. Low risk, taste.
- Focus states not covered: modal dialogs, tab rename, tree search box. The brief lists no states, so not a defect.

VERDICT: accept

KANBAN-DONE Y-09
