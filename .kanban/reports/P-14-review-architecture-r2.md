# P-14 review — architecture (round 2)

Re-review of round-1 findings. fmt, clippy `-D warnings` (passed on rerun after one transient build failure) and tests (526 passed) are green.

- `copy_error` never cleared on a new query — fixed: `src/ui/app/run.rs:125` clears it next to the other per-query state.
- Second export overwrote `Export::Running` — fixed: `src/ui/app/export.rs:123` returns early while an export runs. A test covers it (`tests/export.rs:165`).
- Roundabout `send` early return — fixed: `let _ = sender.send(..); ctx.request_repaint();` at `export.rs:~135`.
- Blocking `save_file()` and comma-join `insert_table` were noted as no-change in round 1. They are unchanged and not raised again.

The fixes introduced no new defect. The code moved into `src/ui/app/export.rs` after the P-35 split of `app.rs`. It is wired in through `mod export;` in `src/ui/app.rs` and in `tests/mod.rs`. The other touched files are `run.rs` and `view.rs` (the toolbar and bottom panel). No `Cargo.toml`, `lib.rs` or other module changed.

VERDICT: accept

KANBAN-DONE P-14
