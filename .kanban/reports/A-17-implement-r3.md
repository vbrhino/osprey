# A-17 implement — round 3

Finding (architecture r2): `statements_in` counted only `;`-separated runs and understated a script whose statements have no `;`.

Fix: dropped the statement count, the second option the review allowed. A count by statement starts is not possible:
`readonly.rs` checks statement starts only at batch start and after `;`. Without `;` it relies on the deny list
(architecture.md, SQL section), so there is no rule to reuse. A keyword heuristic would count `INSERT … SELECT`, CTEs and
`UNION` wrong.

## Changed
- `src/ui/run_gate.rs`: `counts` shows `lines: N, batches: N` (`GO 3` counts three); its doc says why statements are not counted. `statements_in` and the `lex` import are removed. Test expectations and the `counts_are_of_what_runs` comment are updated.
- `.kanban/*/A-17-*.md`: added a log line saying the statement count was dropped, and why.

Acceptance: `dialog_shows_the_whole_script_and_its_counts` shows writes on lines 3 and 40 (the whole script is in a scroll area) and the counts.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1425 + 2 + 3 + 7 + 16 + 2 passed, 0 failed).

Commit: `ad80ab8 A-17: drop statement count, T-SQL statements have no reliable boundary`.

## Open
- The card scope still says "batch and statement counts". The overseer decides whether to accept the drop or adjust the scope.

KANBAN-DONE A-17
