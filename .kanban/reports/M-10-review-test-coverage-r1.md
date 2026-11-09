# M-10 review — test-coverage, round 1

Scope: `git diff build...HEAD` (`src/ui/editor.rs` only). `cargo test -q`: 46 passed, 0 failed.

## Findings

- `src/ui/editor.rs:44-49,60-61` — `consume_shortcut(...)` returns whether Cmd/Ctrl+Enter was pressed, but the bool is discarded. `show` therefore returns `Some(sql)` on **every frame** the buffer is non-blank, pressed or not. Criterion 5 is broken. No test catches it because the run decision (pressed? + blank → `None`) lives inline in `show`, which is exempt. Fix: capture the bool, and move the decision into a pure helper (e.g. `fn run_request(pressed: bool, text: &str, selection: Option<Range<usize>>) -> Option<String>`) with tests: not pressed → `None`; pressed + whitespace-only buffer → `None`; pressed + whitespace-only selection → `None`; pressed + text → `Some(trimmed)`. This is the seam whose absence let the bug through.
- `src/ui/editor.rs` tests — criterion 5's "whitespace-only SQL returns `None`" has no test at any level; `sql_to_run("   \n ", None) == ""` is the minimum (one assertion in `no_or_empty_selection_runs_the_whole_buffer`), the helper above covers the rest.
- `src/ui/editor.rs:107` `a_range_past_the_end_is_clamped` — no case with **both** ends past the end (e.g. `Some(20..30)` on `"SELECT 1"` → `""`). A clamp that only clamps `end` (`text[start_byte..]` with an unchecked start) would panic there and pass the current test. Add one assertion.

Covered adequately (each test catches a plausible bug): empty-selection fallback, selection-only slicing + trim, char-vs-byte offsets (byte slicing panics inside `€`), reversed range (unswapped slice panics), end clamping at and past the last multi-byte char.

VERDICT: rework
KANBAN-DONE M-10
