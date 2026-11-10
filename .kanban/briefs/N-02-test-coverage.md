# Review brief N-02 — facet: test-coverage

You review ONE facet of card N-02. You do not fix anything; you do not commit.

## The card
## Story

As a user whose Cmd+Enter belongs to Karabiner, I want Ctrl+Enter and a Run button to run my SQL, and other panes to be able to load SQL into the editor, so that running a query never depends on a single shortcut.

## Scope

- `src/ui/editor.rs`: shortcut, Run button, `set_text`, hint text, tests

## Out of scope

- Cmd+Enter (must no longer run)
- syntax highlighting
- any other file

## Acceptance criteria

- [ ] Ctrl+Enter (the physical Control key, also on macOS) returns `Some(sql_to_run(..))`; Cmd+Enter does not
- [ ] a `Run` button above the editor returns the same `Some(sql)` when clicked
- [ ] a blank buffer runs nothing (both ways)
- [ ] `set_text` replaces the buffer and clears the remembered selection, so the next run sends the whole new text
- [ ] an empty editor shows the hint `SQL — Ctrl+Enter or Run`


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

# N-02 review — test-coverage (r1)

Checked: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. Mutation probes ran in a scratch copy, not in the repo.

## Findings

- `src/ui/editor.rs:163` (`set_text_clears_the_remembered_selection`): the test feeds `editor.selection` straight into `sql_to_run` and never goes through `show()`. But `show()` overwrites `self.selection` from the TextEdit's `cursor_range` (`editor.rs:78-80`) before it calls `run_request`, so clearing the field has no effect on what actually runs. The cursor that matters is stored in egui's `TextEditState`, and `set_text` leaves it alone.
  - Probe: editor focused with 0..8 selected, then `set_text("SELECT 1234567890")`, then Ctrl+Enter. `show()` returned `Some("SELECT 1")` instead of the whole new text. The AC fails and every test still passes.
  - When it happens: any load while the editor has focus, i.e. a keyboard or programmatic load. A mouse click in another pane surrenders focus (`egui context.rs:1850`), which hides the bug. Panes that call `set_text` are coming in later cards.
  - Fix: make the test drive `show()`: focus, select, `set_text`, Ctrl+Enter, expect the whole text. That test fails today. Making it pass means `set_text` must also reset the widget's cursor, e.g. by keeping the TextEdit id and clearing its `TextEditState`. That fix is in `editor.rs`, so it is in scope.
- `src/ui/editor.rs:262` (`the_run_button_runs_like_the_shortcut`): it only clicks with no selection, so it can't tell `sql_to_run(text, selection)` apart from `self.text.trim()`. A Run button that ignores the selection would pass. Add the case "select 0..8 of a two-statement buffer, click Run, expect the selection only". My probe shows the current code passes it: the button is drawn before the TextEdit, so the selection is read before focus is surrendered. The same applies to Ctrl+Enter at `:243`: no test sends a selection through `show()`, only through `run_request` directly.
- `src/ui/editor.rs:289` (`an_empty_editor_shows_the_hint`): it asserts against the `HINT` constant, not the literal from the AC. A typo or a change of wording in `HINT` (for example back to "Cmd+Enter") still passes. Assert `"SQL — Ctrl+Enter or Run"` literally.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
