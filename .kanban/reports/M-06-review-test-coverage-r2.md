# M-06 review — test-coverage (r2)

Scope: delta 3ef035a..07c39c7 (src/db/protocol.rs). `cargo fmt --check`, `clippy -D warnings`, `cargo test`: green.
Mutants were run on a scratch copy of HEAD.

## r1 findings

- AC3 age clock (`age_clock_starts_at_the_first_row_of_each_chunk`) — fixed. Row c starts 20 ms after the ship. The test expects `None` at +40 ms after c and `Some` at +50 ms. Mutant "clock restarts at the ship" now fails at protocol.rs:221.
- `flush` resetting the clock — fixed. The reset moved into `take_chunk`, which both paths share. The new flush test checks the stale-clock case. Mutant "flush replaces the chunk without resetting the clock" fails at protocol.rs:251.
- Double `row_done` per row — fixed. Every `row_done` now follows a pushed row. The realistic 2-row age ship at exactly `max_age` is tested, with the 49 ms boundary. The `row_done` doc now states that a chunk only ages out on a later call or `flush`.

No new defects in this facet.

VERDICT: accept
KANBAN-DONE M-06
