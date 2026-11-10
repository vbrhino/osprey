# P-09 review — test-coverage, round 1

Scope: `git diff build...HEAD` (e506c1a, `src/ui/run_gate.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` (11 run_gate tests) green.

`decide` (AC 1–4): every branch has a test that fails on a plausible break: wrong branch order, `allow_write: true`, override reason, `no write detected`, Write kind on refusal, run on pass, setting off. No findings.

## Findings

- `src/ui/run_gate.rs:159` — Cancel button → `Some(false)` is untested. AC 5 names it explicitly. A bug that wires Cancel to `Some(true)`, or drops it, passes every test (`confirm_button_answers_yes` clicks only Confirm; Esc goes through `should_close`, not the button). This is the dialog's "no", the only thing that stops a write. Add a click-Cancel test that mirrors `confirm_button_answers_yes`.
- `src/ui/run_gate.rs:84-88` / `:314` — the Override title `Run with writes allowed?` is never asserted. The only title test uses `ConfirmKind::Write`. If `title` returned `WRITE_TITLE` for both kinds, or swapped them, half of that would pass. AC 5 requires both titles. Add an assertion for the Override dialog's heading. A direct `title(ConfirmKind::Override)` check is enough, since `draw` is exempt.
- `src/ui/run_gate.rs:95-98` / `:314` — the `…` is tested only on a script longer than 10 lines. An unconditional `push('…')`, or an off-by-one that cuts a script of exactly 10 lines, passes. Add a `shown_lines` case with exactly `SHOWN_LINES` lines: all lines are kept and there is no `…`. This is a pure helper, so it is not exempt.

VERDICT: rework
KANBAN-DONE P-09
