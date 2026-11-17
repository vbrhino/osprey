# Y-56 review — test-coverage, round 2

Re-review of the round-1 findings. I ran `cargo clippy --all-targets -- -D warnings` (clean) and the `count` and `paused` unit tests (pass). The live tests need a server and were not run.

## Round-1 findings

1. Late answer after close: fixed.
   - `close_link` now removes `self.paused[profile_id]`. That drops the count's receiver, so the late `answer.send(...)` returns `Err`.
   - The test asserts both the `Err` and `app.paused.is_empty()`. It fails if `close_link` stops clearing the pause, which is the real stale-total bug.
   - The test also keeps the assertion that the cancel flag is raised.
2. `cancellable` unit tests: fixed.
   - `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` catches an ignored flag.
   - `an_unset_cancel_flag_lets_the_answer_through` catches an inverted flag.
   - Neither needs a server.
3. Cancel during connect: fixed.
   - `a_count_cancelled_while_it_connects_ends_within_a_second` points the count at a stalled `half_open_proxy`, cancels, and expects the thread over within 1 s and the `CANCELLED` answer.
   - It is live-gated (`#[ignore]`), as is the sibling live test. It was not run here.
4. Not a defect in round 1. No change needed.
5. Minor in round 1. No change needed.

## New defects from the fixes

None. The `count.rs` change that returns `u64::try_from` inside the `read` future is behaviour-neutral. Closing the link now clears `paused`, which is the intended behaviour and is tested.

VERDICT: accept

KANBAN-DONE Y-56
