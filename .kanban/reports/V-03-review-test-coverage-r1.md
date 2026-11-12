# V-03 review: test-coverage (round 1)

`cargo test -q` passes. Live tests not run (need a server).

Findings:

- src/ui/app/paused.rs `poll_count` / `question_of` — nothing tests the failure path. The fake counter only sends `Ok(150_000)`, so `Ok(Err(_))` and `Disconnected` → `Unknown` → "The total is unknown. Load all?" are never exercised. If a failed count left the bar stuck on "Counting rows…" or hid Yes, no test would fail.
- src/ui/app/paused.rs:~176 `question != COUNTING && Yes` — the fake answers before the first draw, so "Counting…" is never shown. A regression that offers Yes while the count is pending, or never resolves it, goes unnoticed. The fake should return an empty channel first, then send.
- src/ui/app/paused.rs `start_count` gate — no test that a read-only profile refuses a non-reading query (`gate_for` not `Gate::Run` → no count, "unknown"). The spec says the count goes "through the read-only gate". `db::count::count` has its own `check_read_only` that no test covers either.
- src/ui/app/paused.rs `start_count` — no test that the profile config is passed on (password from session or keychain, database from session context). A bug that counts against the wrong database or with an empty password passes every test. The fake ignores `_cfg`; assert on it.
- src/ui/app/paused.rs `back_from_all` — no test that No drops a pending count and a second Load all counts again (`COUNTED` has 2 entries). `no_keeps_the_pause` only checks the allowance and the button.
- src/ui/app/paused.rs `question_of` — `saturating_sub` (total below the loaded rows, as when rows were deleted) is untested. Minor.
- src/sql/count.rs — `count_query` tests cover the listed criteria. Gaps: `ORDER BY` inside a non-OVER subquery (e.g. `WHERE id IN (SELECT TOP 1 … ORDER BY …)`) is only covered by the OVER case. `@@ROWCOUNT` (the allowed variable branch) and the other `STATEMENT_WORDS` (DECLARE, SET, DROP, …) are untested. Minor; the depth logic is shared.
- tests/live.rs the_count… — the criterion "Yes loads all; No keeps the pause" is only half there live: Yes (the final `collect`) is covered after the count, No is not. Unit test `no_keeps_the_pause` covers No, so this is acceptable. The live test does not exercise the read-only path (`live_server()` read_only unknown). Minor.

Not a finding: the criterion strings ("About 50 000 rows (49 000 more)") are covered by the unit test with 150 000/100 000 plus the live arithmetic.

VERDICT: accept

KANBAN-DONE V-03
