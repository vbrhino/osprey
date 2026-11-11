# R-26 review: test-coverage (round 1)

Diff: `src/ui/theme.rs` only (`pill` gains `widget_info`, plus test `pill_is_named_after_its_environment`).

Checked:
- AC1 (`Label` named `environment <text>`) and AC2 (kittest finds `environment prod` by label) are both covered by `pill_is_named_after_its_environment`, `src/ui/theme.rs:482`.
- The test fails if `widget_info` is removed (no AccessKit node), if the role changes, or if the label prefix or text changes. `get_by_role_and_label` panics on a miss.
- Ran on a fresh target dir (`--lib pill_is_named`): 1 passed.
- Note: the shared `~/.cache/mssql-ui-target` was stale in this worktree and silently skipped the new test (`--list` did not show it). That is a build-cache artifact, not a defect in the card.

Findings:
- none actionable. The remaining edge (`tst` vs `prod`, text interpolated) is the same code path as the one tested.

VERDICT: accept

KANBAN-DONE R-26
