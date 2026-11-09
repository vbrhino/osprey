# M-10 review — test-coverage, round 2

Scope: `git diff build...HEAD` (`src/ui/editor.rs`). fmt, clippy `-D warnings` clean; `cargo test -q`: 49 passed, 8 of them in `ui::editor`.

R1 findings resolved:
- `show` now gates on the `consume_shortcut` result; the decision lives in `run_request`, tested by `no_press_is_no_run_request` (fails if `pressed` is ignored), `a_press_on_blank_text_is_no_run_request` (fails if the blank filter goes; covers blank buffer and whitespace-only selection), `a_press_requests_the_trimmed_selection` (fails if the selection is dropped or untrimmed).
- Whitespace-only buffer → `""` asserted in `no_or_empty_selection_runs_the_whole_buffer`.
- Both-ends-past-the-end case (`20..30` → `""`) added.

Every criterion now has a test that fails when it breaks; no test restates the implementation.

Note (not a code finding): incremental build was stale after checkout; editor tests only compiled after a `touch -c src/ui/editor.rs`. Verify runs counting tests should build clean.

No findings.

VERDICT: accept
KANBAN-DONE M-10
