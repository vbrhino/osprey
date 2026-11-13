# Y-09 implement r1

## Changed
- `src/main.rs`: panic hook (default hook kept) appends time, version, message, location, forced backtrace to `crash.log` in the data dir (`ProjectDirs("", "", "osprey")`, as the store). Test: thread panic appended to temp-dir log.
- `src/ui/app/tests/ctrl_a.rs`: kittest Ctrl+A (COMMAND+A, plus AZERTY physical-key + `\u{1}` text) in no focus, SQL editor, filter bar, grid cell, ES index tree, Redis key tree, password prompt, profile form.
- `src/ui/app/tests/redis.rs`: three helpers made `pub(super)` for reuse.
- `src/ui/app/tests/mod.rs`: registers `ctrl_a`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: all green.

## Finding
No panic reproduced in any focus state. No fix guessed. Likely cause unconfirmed in kittest (WSL/winit-specific); the crash hook will record it if it recurs.

## Open
- Owner should run on WSL and send `crash.log` if Ctrl+A still closes the app.

KANBAN-DONE Y-09
