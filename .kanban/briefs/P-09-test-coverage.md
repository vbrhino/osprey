# Review brief P-09 — facet: test-coverage

You review ONE facet of card P-09. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want one place that decides whether a run needs a confirmation, and a dialog that shows what I am confirming, so that writes on sensitive databases never happen by accident.

## Scope

- `src/ui/run_gate.rs`: `Gate`, `ConfirmKind`, `decide`, `ConfirmDialog`, tests

## Out of scope

- wiring (P-10)

## Acceptance criteria

- [ ] read-only, override off → `Run { allow_write: false }` (the worker refuses writes itself)
- [ ] read-only, override on → `Confirm { Override, reason }`; reason = the gate's text, or `no write detected` when `check_read_only` passes
- [ ] not read-only, confirm on, `check_read_only` refuses → `Confirm { Write, reason }`; passes → `Run { allow_write: false }`
- [ ] not read-only, confirm off → `Run { allow_write: false }`
- [ ] the dialog shows the kind as title (`Run with writes allowed?` / `This script writes`), the database, the reason and the first 10 lines of the SQL; `Confirm` → `Some(true)`, `Cancel` or Esc → `Some(false)`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-09 review — test-coverage, round 1

Scope: `git diff build...HEAD` (e506c1a, `src/ui/run_gate.rs`). `cargo fmt --check`, `clippy -D warnings`, `cargo test` (11 run_gate tests) green.

`decide` (AC 1–4): every branch has a test that fails on a plausible break: wrong branch order, `allow_write: true`, override reason, `no write detected`, Write kind on refusal, run on pass, setting off. No findings.

## Findings

- `src/ui/run_gate.rs:159` — Cancel button → `Some(false)` is untested. AC 5 names it explicitly. A bug that wires Cancel to `Some(true)`, or drops it, passes every test (`confirm_button_answers_yes` clicks only Confirm; Esc goes through `should_close`, not the button). This is the dialog's "no", the only thing that stops a write. Add a click-Cancel test that mirrors `confirm_button_answers_yes`.
- `src/ui/run_gate.rs:84-88` / `:314` — the Override title `Run with writes allowed?` is never asserted. The only title test uses `ConfirmKind::Write`. If `title` returned `WRITE_TITLE` for both kinds, or swapped them, half of that would pass. AC 5 requires both titles. Add an assertion for the Override dialog's heading. A direct `title(ConfirmKind::Override)` check is enough, since `draw` is exempt.
- `src/ui/run_gate.rs:95-98` / `:314` — the `…` is tested only on a script longer than 10 lines. An unconditional `push('…')`, or an off-by-one that cuts a script of exactly 10 lines, passes. Add a `shown_lines` case with exactly `SHOWN_LINES` lines: all lines are kept and there is no `…`. This is a pure helper, so it is not exempt.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
