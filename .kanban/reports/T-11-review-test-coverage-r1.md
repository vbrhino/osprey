# T-11 review — test-coverage (r1)

Checked: `git diff build...HEAD` = src/ui/app.rs, src/ui/app/events.rs only; app.rs 843 lines; clippy -D warnings clean; cargo test passes.

Findings:
- none. Criteria are structural (line count, no test file in diff, moves only). The diff touches no test file. Behaviour is unchanged, so the existing suite is the regression guard. Only visibility changes (`pub(super)`) and rustfmt reflow differ from the removed lines.

VERDICT: accept
KANBAN-DONE T-11
