# Review brief M-10 — facet: test-coverage

You review ONE facet of card M-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to press Cmd/Ctrl+Enter to run the selected SQL or the whole buffer, so that I can run one statement out of a larger script.

## Scope

- `src/ui/editor.rs`: `sql_to_run`, `Editor`, tests for `sql_to_run`

## Out of scope

- syntax highlighting
- autocomplete
- multiple tabs

## Acceptance criteria

- [ ] no selection or an empty selection → the whole text, trimmed
- [ ] a selection → that text, trimmed; ranges are char indices, so a selection after multi-byte chars (`é`, `€`) returns the right slice
- [ ] a reversed range (start > end) is treated as the same selection
- [ ] a range past the end is clamped to the text
- [ ] Cmd/Ctrl+Enter makes `show` return `Some(sql)` and does not insert a newline; whitespace-only SQL returns `None` (checked by the overseer)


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

# M-10 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/ui/editor.rs` only). `cargo test -q`: 46 passed, 0 failed.

## Findings

- `src/ui/editor.rs:44-49,60-61` — `consume_shortcut(...)` returns whether Cmd/Ctrl+Enter was pressed, but the bool is discarded. `show` therefore returns `Some(sql)` on **every frame** the buffer is non-blank, pressed or not. Criterion 5 is broken. No test catches it because the run decision (pressed? + blank → `None`) lives inline in `show`, which is exempt. Fix: capture the bool, and move the decision into a pure helper (e.g. `fn run_request(pressed: bool, text: &str, selection: Option<Range<usize>>) -> Option<String>`) with tests: not pressed → `None`; pressed + whitespace-only buffer → `None`; pressed + whitespace-only selection → `None`; pressed + text → `Some(trimmed)`. This is the seam whose absence let the bug through.
- `src/ui/editor.rs` tests — criterion 5's "whitespace-only SQL returns `None`" has no test at any level; `sql_to_run("   \n ", None) == ""` is the minimum (one assertion in `no_or_empty_selection_runs_the_whole_buffer`), the helper above covers the rest.
- `src/ui/editor.rs:107` `a_range_past_the_end_is_clamped` — no case with **both** ends past the end (e.g. `Some(20..30)` on `"SELECT 1"` → `""`). A clamp that only clamps `end` (`text[start_byte..]` with an unchecked start) would panic there and pass the current test. Add one assertion.

Covered adequately (each test catches a plausible bug): empty-selection fallback, selection-only slicing + trim, char-vs-byte offsets (byte slicing panics inside `€`), reversed range (unswapped slice panics), end clamping at and past the last multi-byte char.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
