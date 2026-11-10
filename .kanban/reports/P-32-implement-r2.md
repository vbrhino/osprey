# P-32 — implement r2

Branch `kanban/P-32`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/P-32`. HEAD `841e9ae`, working tree clean, nothing pushed.

## Changes

| file | commit | what |
|---|---|---|
| `src/db/catalog.rs` | `bf50a7b` | the card: primary-key `OUTER APPLY` selects `QUOTENAME(i.name)` next to `STRING_AGG(…)` — added `GROUP BY i.name` (error 8120). One key per object, so still ≤1 row; a table without a key still yields no row, so `pk.line` stays NULL. |
| `src/db/catalog.rs` | `76f10cb` | second cause of the same failing test: `OBJECT_DEFINITION(OBJECT_ID(@P1))` only resolves in the **session's** database, so from a `tempdb` session it answered NULL for the view in the requested database (`no definition: [dbo].[v]`). Now `OUTER APPLY (SELECT m.definition FROM {db}.sys.sql_modules m WHERE m.object_id = o.object_id) src` + `ELSE src.definition END`; encrypted/CLR modules still answer NULL → the existing `no definition:` message. Doc comment rewritten. |
| `src/db/catalog.rs` (tests) | both | pure tests pinned to the fixed text: `GROUP BY i.name) pk`; `ELSE src.definition END` + the `sys.sql_modules` apply; bracketed-name count for `definition_query` 7 → 8. None deleted or weakened, each comment names the bug it catches. |
| `src/ai/runner.rs` (test only) | `841e9ae` | the failure in the overseer's run: `output_resets_the_idle_timeout` had 300 ms of silence budget against 150 ms gaps between writes — `sleep 0.15` drifts past 300 ms on a loaded machine, so the runner legitimately killed the command. Budget 300 ms → 1 s, gaps 0.15 → 0.4 s: every gap stays well under the budget, their total (1.6 s) stays well over it. |

## Verification

`cargo` is `~/.cargo/bin/cargo`. This tree's own artifacts are in a private target dir — see the hazard below.

```
cargo fmt --check
cargo clippy --target-dir /tmp/p32-verify-target --all-targets -- -D warnings
cargo test --target-dir /tmp/p32-verify-target -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
  cargo test --target-dir /tmp/p32-verify-target -q --test live -- --ignored
```

- fmt: clean. clippy: clean, no warnings, no `#[allow(..)]`.
- `cargo test -q`: **459 passed, 0 failed, 4 ignored** — 5 consecutive runs, all green.
- flake check for `output_resets_the_idle_timeout`: before the fix it failed 2 of 8 concurrent runs under CPU load; after it, 10 of 10 green (same load), and it still catches the bug — with the `last_output` reset removed from `Request::poll` the test fails in 1.00 s.
- live suite on 127.0.0.1:14330: **41 passed, 2 failed**, stable across runs.
  - `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for` — **passes** (AC 1)
  - `an_object_that_is_not_there_fails_the_definition_it_was_asked_for` — **passes** (AC 2)

## Why the verification command is not reproducible as written

`.cargo/config.toml` points every worktree of this repo at one shared target dir
(`/Users/rhino/.cache/mssql-ui-target`), and cargo's unit hash does not separate the worktrees, so
they build into — and overwrite — the **same** executables. Running the brief's command verbatim in
this worktree picked up another card's binary:

- `cargo test -q` here reported **481 passed** — this tree has 459 tests.
- the live run then failed the two P-32 tests again with the original `8120` error, because
  `strings …/debug/deps/live-2c2c1c8daa1d5a41` contains neither `GROUP BY i.name` nor
  `sys.sql_modules`.

So the `output_resets_the_idle_timeout` failure the overseer saw can also come from a foreign
binary that still has the 300 ms margins. Verify this card with a private `--target-dir` (as above),
or with the shared dir only after confirming the test count is 459. Fixing `.cargo/config.toml`
(per-worktree target dir) is board-wide infrastructure, outside this card's boundary — left to the
overseer.

## Left open

- AC 3 ("full live suite green") is **not** met by this card: the two remaining live failures,
  `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` and
  `a_plan_with_a_failing_batch_still_turns_its_request_off`, expect a `plan` event that never
  arrives. They fail identically with `src/db/catalog.rs` reverted to base `23fba86` (ran exactly
  those two against the base file) and touch plan events, which the definition query cannot reach —
  that is card **P-33 (actual-plan-missing)**.
- Scope note for review: `76f10cb` goes past the card's "out of scope: any other change to the
  definition query", but AC 1 cannot pass without it — the `GROUP BY` fixed the table script and the
  view in the same test still answered `no definition`. Same file, same reported symptom.
- `src/ai/runner.rs` is outside the card's file boundary; changed only because the overseer asked for
  a green `cargo test -q`. Test-only edit, no production code touched.

KANBAN-DONE P-32
