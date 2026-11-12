# F-26 implement r2

## Changed
- `src/ui/app/run_on.rs`: Cancel now also marks the tab whose question was open as `cancelled` (it was left blank); `Ordering` imported.
- `src/ui/app/tests/run_on.rs`: asserts that tab; 4 new tests: cancel outside the run is an ordinary cancel; a finished run lets the next one open tabs; `NOT_READY`/`ANOTHER_RUNNING` fail their own tab and the queue goes on; closing the asked tab does not stall the queue.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Cancel-all works from a tab of the run only (accepted by the architecture review).
- Merged `connection` grid (optional) not built.
- Review items 5, 7, 8 not acted on (covered indirectly / low).

KANBAN-DONE F-26
