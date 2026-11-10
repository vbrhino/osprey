# P-10 — implement report (r3, rework)

Branch `kanban/P-10`, commit `3c440af` — `P-10: the retire test holds a question open across disconnect and reconnect`.
Only `src/ui/app.rs` changed (+45/−3), all of it inside `#[cfg(test)] mod tests` — no production code touched. Not pushed. r1 `0c24721`, r2 `aef9eb5` unchanged.

## Finding fixed (test-coverage r2)

`retire_run_state` dropped the open question on `Disconnected` / `Connected`, but no test covered that half: by those steps the question was already gone and only `override_on` was asserted, so deleting `self.confirm = None` passed the suite.

`a_database_switch_or_a_new_connection_retires_the_question_and_the_override` now holds a question open in front of every event it tests:

| Step | State before the event | Asserted after |
| --- | --- | --- |
| `ContextChanged` | override question open on `reporting`, `sandbox` chosen `on` in the store | `confirm.is_none()`, no run sent, `confirm_writes` now the setting of the database it landed in |
| `Disconnected` | a second question open, plus `override_on` ticked and not yet spent by a run | `confirm.is_none()`, no run sent, `override_on` false, `confirm_writes` false |
| `Connected` (a connection replacing the one the question was asked on) | question open, `override_on` ticked again | `confirm.is_none()`, no run sent, `override_on` false |

The `override_on = true` written just before the two events is what makes the override assertions bite: opening a question already spends the tick, so without it the assertion could not fail.

Also covered on the way, same helper: the third line of `retire_run_state` (`confirm_writes = false`) was uncovered too — dropping it passed the suite; it now fails.

New test helper `no_run_sent(&Receiver<Command>)`: the channel may hold the tree's `Explore` after a `Connected` (`Command` is deliberately not `Debug`, so it is matched, not printed); it asserts no `Execute`/`Explain` went out for a retired question.

## Mutation check

| Mutation | Result |
| --- | --- |
| `retire_run_state` keeps the open question (`confirm = None` removed) | `a_database_switch_or_a_new_connection_retires…` FAILED — "a connection that drops mid-question leaves no question behind" |
| `ContextChanged` keeps the open question | same test FAILED — "a switch drops the question about another database" |
| `retire_run_state` keeps the override | same test FAILED — "and it retires the override ticked for it" |
| `retire_run_state` keeps the database's setting | same test FAILED — "and the setting of the database it ran in" |

Source restored after each. r1's 11 and r2's 8 mutations were not re-touched by this round; their tests still pass.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Run after `cargo clean -p mssql-ui` (shared `target-dir`: without a forced rebuild the numbers can be another worktree's crate). `cargo fmt --check` clean. Clippy: no findings under `-D warnings`. Unit: `318 passed; 0 failed; 3 ignored`. Examples: `2 passed`. `tests/live.rs`: `30 ignored` — never run, nothing touched port 1433. No `unwrap()`/`expect()`/`#[allow]` outside `mod tests`.

## Left open (unchanged from r2)

- **P-18 must keep the cache in sync**: the explorer's `SetConfirmWrites` writes the store directly; applying that action has to push the value into `confirm_writes`, or the bar and `decide` keep the old one.
- `decide` reads the cached `confirm_writes`, not the store: two windows on one database would drift. One connection per app today.
- A setting that cannot be read is treated as `on` for acc/prod (fail closed) and shown in red; elsewhere off. Not in the criteria, chosen deliberately, tested.
- `into_sql()` on `ConfirmDialog` (code-guidelines r1, taste) not done: a public item in `ui/run_gate.rs`, outside this card's boundary and beyond the signatures `architecture.md` fixes.
- `Explain` has no gate/confirm/cancel wiring yet (P-06); the editor bar carries the run path only.

KANBAN-DONE P-10
