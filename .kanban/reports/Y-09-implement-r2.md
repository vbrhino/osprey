# Y-09 implement r2

## Changed (review-driven, test-coverage rework)
- `src/ui/app/tests/ctrl_a.rs`: frames after Ctrl+A run one by one and fail on any `ViewportCommand::Close`; password prompt and profile form tests also assert the window still draws.
- `src/main.rs` (test): backtrace asserted on a `   0: ` frame line (was loose `"0:"`); the previous panic hook is restored after the test instead of resetting to default.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: all green.

## Finding
No panic and no close request reproduced in any focus state; no fix made.

## Open (not done, judged out of scope / minor)
- `ProjectDirs("", "", "osprey")` still duplicated in main.rs (shared helper would touch other modules).
- Extra focus states (modals, tab rename, tree search box) not added; the brief lists none beyond the eight.
- Owner: send `crash.log` from the data dir if Ctrl+A still closes the app on WSL.

KANBAN-DONE Y-09
