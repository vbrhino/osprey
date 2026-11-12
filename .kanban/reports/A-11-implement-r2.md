# A-11 implement r2 (rework: test-coverage + architecture findings)

## Changed
- `src/ui/app.rs`: `link.session_set` reset on `Connected` (reconnect) and on a `QueryFailed` while cancelling (cancel opens a fresh server session).
- `src/ui/link.rs`: unit tests — SHOWPLAN_TEXT/ALL, SET in comment/string or unlexable script leaves chip alone, `ROWCOUNT 0` inside a longer script clears.
- `src/ui/app/tests/run.rs`: run wires the chip and Connected clears it; cancel clears it.
- `tests/live.rs`: SHOWPLAN stays on main session after explorer read; catalog + definition whole under ROWCOUNT 1 / TEXTSIZE 10; health follows the database (reader `USE` tracking) under ROWCOUNT.
- `.kanban/architecture.md`: line naming the reading connection.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1077 lib tests). Live suite vs 127.0.0.1:14330: 61 passed.

## Open
- Not done: one retry on a fresh reader after an idle drop (architecture note, non-blocking); test of the reader reset-after-failure; `SET ROWCOUNT @n` (variable) is not tracked by the chip.
- Chip per-link isolation not separately tested (state is a field on each Link).

KANBAN-DONE A-11
