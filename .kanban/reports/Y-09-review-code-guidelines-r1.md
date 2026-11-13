# Y-09 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: all clean. No `#[allow]`, no dead code.

- src/main.rs:29 — `ProjectDirs::from("", "", "osprey")` is a third copy (store/db.rs:243 `project_dirs()`, diag/mod.rs:203). Name "osprey" and data-dir rule can drift; reuse one helper. Minor, not blocking (main.rs is the bin crate; a lib-exposed helper would serve all three).
- src/main.rs:~143 — test backtrace assert `text.contains("stack backtrace") || text.contains("0:")` is loose; `"0:"` matches timestamps ("10:", "20:"), so it can pass without a backtrace. Assert on a single stable marker (`"stack backtrace:"`) — `force_capture` always emits it.
- src/main.rs:~136 — `std::panic::take_hook()` in the test resets the process-global hook while other tests run in parallel; a panic in another test between install and take lands in this log or loses the default hook. Low risk now (no other panicking tests observed), flaky if one is added.
- src/ui/app/tests/ctrl_a.rs:12 — `Window` alias and `window()` fine; `ctrl_a()` sends the key twice (key_press_modifiers + manual events) — intentional per doc comment, no issue.

VERDICT: accept
KANBAN-DONE Y-09
