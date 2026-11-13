# Y-18 review — architecture, r1

Diff `build...HEAD`: `src/ui/app.rs` (+1), `src/ui/app/tests/ctrl_a.rs` (+23). No other module, Cargo.toml or mod.rs touched. clippy clean; new test and ctrl_a tests pass.

Findings:
- src/ui/app.rs:~379 — doc comment of `start` ("Installs the theme and starts the AI thread") omits the new quit-shortcut clearing — nit, docs drift; not a defect.
- src/ui/app.rs:386 — clearing sits in `start`, reached by `new` and `with_env` only; `with_spawners` (perf suite, `#[doc(hidden)]`) skips it — correct placement, runtime path covered; no action.
- src/ui/app/tests/ctrl_a.rs:~210 — `run_without_close` assert message still says "Ctrl+A" for a Q chord — cosmetic.

No threading, abstraction or scope issues; change is minimal and sits at startup per card scope.

VERDICT: accept
KANBAN-DONE Y-18
