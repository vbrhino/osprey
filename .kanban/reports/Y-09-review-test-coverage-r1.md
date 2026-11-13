# Y-09 review r1 — test-coverage

- src/ui/app/tests/ctrl_a.rs:47 `still_drawing` — asserts only that the "File" label exists. A Ctrl+A that sends `ViewportCommand::Close` (the reported symptom: "app closes") or sets a quit flag leaves the menu drawn in kittest, so 6 of 8 tests would still pass. Only a panic is caught, and none reproduced. Also assert the sent viewport commands/close request after the keys (e.g. `harness.ctx.input(|i| i.viewport().close_requested())` / no `ViewportCommand::Close` in the output), or the app's own quit state.
- src/ui/app/tests/ctrl_a.rs:171,180 profile form / password prompt — assert `is_some()` (form still open) but not `still_drawing`; asymmetric. Ctrl+A in a field of the form that closes only the window would pass. Same fix as above.
- src/main.rs:~150 backtrace assertion `text.contains("stack backtrace") || text.contains("0:")` — "stack backtrace" is never in `Backtrace` Display; `"0:"` matches any timestamp with a 0 before a colon (e.g. `10:05`) or a frame `0:`. Does not prove a backtrace is written (AC: "message, location and backtrace"). Assert on a frame of the test itself, e.g. `a_panic_on_a_thread_is_appended_to_the_crash_log` or `std::thread`, or a `   0:` line start.
- src/main.rs hook test — installs a process-global hook in a test binary that runs tests in parallel; a concurrent panicking test would append to this log or the `take_hook()` reset swallows another hook. Low risk now, but no isolation (no serial guard). Also the "default hook still runs" and "unwritable log dir → no double panic, stderr only" branches are untested (hook panicking inside a panic aborts the process).
- src/main.rs `crash_log_path` — untested: AC says "in the data dir"; nothing checks that the path is the store's data dir (`ProjectDirs("", "", "osprey")` duplicated from the store). Divergence from the store's dir would go unnoticed. Test it against the store's dir function, or reuse that function.
- Ctrl+A focus states: AC says "each focus state listed in the brief"; the brief lists none, so coverage can't be checked against it. Untested plausible states: Ctrl+A with a modal/dialog open (confirm, settings, AI panel), with the results grid header focused, in the tab rename box, and in the connection tree search box.
- Report AC met (names none reproduced) — fine.

VERDICT: rework

KANBAN-DONE Y-09
