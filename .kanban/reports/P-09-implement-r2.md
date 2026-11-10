# P-09 — implement report (r2)

Branch `kanban/P-09`, commit `4359132` — `P-09: tests for Cancel, both titles, and the ten-line cut`.
Only `src/ui/run_gate.rs` changed (+101/−54, tests only — no production code touched).

## Findings fixed (test-coverage r1)

| Finding | Now covered by |
| --- | --- |
| Cancel → `Some(false)` untested | `cancel_button_answers_no` — presses the drawn `Cancel` label, asserts `Some(false)` |
| Override title never asserted | `dialog_names_its_question_for_its_kind` — draws both kinds and asserts `Run with writes allowed?` for `Override` and `This script writes` for `Write`, plus `Database: Sales` and the reason |
| `…` only tested above 10 lines | `dialog_cuts_the_script_at_ten_lines` — `SHOWN_LINES + 2` lines: line 10 present, line 11 absent, ends in `…`; exactly `SHOWN_LINES` lines: last line present, no `…` |

The last two are asserted through the drawn dialog (`ConfirmDialog::show`), not by calling `title` /
`shown_lines` directly — the brief forbids tests of private helpers, and drawing both kinds is what a
swapped title actually breaks.

Test helpers: `click(ctx, dialog, label)` now drives both button tests (finds the drawn label's centre,
press + release); `script(lines)` builds an n-line script; `dialog_of(kind)` the dialog per kind. Also took
the code-guidelines nit: `text.contains(&X.to_owned())` → `text.iter().any(|t| t == X)` (no allocation).

## Mutation check — each new test fails on the bug it names

| Mutation | Result |
| --- | --- |
| `title` returns `WRITE_TITLE` for `Override` | `dialog_names_its_question_for_its_kind` FAILED |
| Cancel button sets `Some(true)` | `cancel_button_answers_no` FAILED |
| `shown_lines` pushes `…` unconditionally | `dialog_cuts_the_script_at_ten_lines` FAILED |

File restored after each; 13 `run_gate` tests pass.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings; `266 passed; 0 failed; 3 ignored` (lib), examples `2 passed`, `tests/live.rs`
22 ignored (never run — no connection to port 1433).

## Not changed, and why

Code-guidelines r1 also flagged `show(&mut self)`, `decide(sql, bool, bool, bool)` and
`ConfirmDialog::new(String, String, ConfirmKind, String)`. All three are the exact signatures
`.kanban/architecture.md` binds ("implement the exact public signatures; do not add public items beyond
them"), and that review accepted the card. Left for the P-10 wiring note: three positional bools and two
adjacent `String`s are easy to swap at the call site — pass `kind`/`reason` straight from the
`Gate::Confirm` that opens the dialog.

## Open

- Nothing wired: `decide` and `ConfirmDialog` still have no callers — P-10.
- One fixed modal id (`run_gate_confirm`): P-10 keeps one dialog open at a time.
- A backdrop click cancels (egui `Modal` default) — safe for a write, flagged in r1, no review asked to change it.

KANBAN-DONE P-09
