# Y-18 review — code-guidelines (r1)

fmt, clippy -D warnings, full test suite: clean. No allow attrs, no dead code, no clones.

Findings (minor, taste):
- src/ui/app/tests/ctrl_a.rs:~54 — `run_without_close` asserts "Ctrl+A asked the window to close"; the new Q test reuses it, so a failure names the wrong chord. Generalise message ("a key chord asked the window to close").
- src/ui/app/tests/ctrl_a.rs:189 — Q test lives in the ctrl_a module and rebuilds the harness inline (needs `cc.egui_ctx`, so `window(app)` does not fit). Acceptable; no action required.

VERDICT: accept

KANBAN-DONE Y-18
