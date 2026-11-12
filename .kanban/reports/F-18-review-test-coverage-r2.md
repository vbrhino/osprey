# F-18 review — test-coverage (r2)

`cargo test -q` green (1414 passed). Judged against r1 findings 1-3 and the rework commit 260b02b.

1. Fixed. `block_comments_nest_and_may_stay_open` covers unclosed and nested block comments, with code after the closing `*/`.
   - The r1 follow-up asked for a second case where the comment ends far below its start. That is not added and is not required.
   - The tests still run unscrolled, but they pin `sql_spans`, which is whole-text, so the off-screen criterion holds.
2. Fixed in substance. `brackets_pair_by_depth_in_both_directions` covers backward search from a closer, nesting and caret positions. `brackets_in_comments_and_names_do_not_pair` covers comments and `[ident]`.
   - Not covered, minor: mixed bracket kinds, `BRACKET_REACH`, and a true before/after tie-break (`)(` at the caret).
   - Not blocking, and not a defect from the fix.
3. Fixed. `colours_follow_the_text_and_the_engine` shows, edits, switches the engine and re-asserts the colours, so a stale `LaidOut` would fail.

The rework also added tests for SQL `''` and `--`, redis escaped quotes and multi-line console `"""`. The helper folds (`line_end`, `escaped_end`, `is_bracket`) are behaviour-preserving and exercised by those tests. No new defects.

VERDICT: accept

KANBAN-DONE F-18
