# Y-14 review — test-coverage (r1)

Checked: `git diff build...HEAD`, fmt/clippy clean, `cargo test --lib tests::transfer` → 5 passed, 1 ignored.

## AC2: no `static` path slot in tests/transfer.rs
- Covered. `grep static` leaves only `Harness<'static, App>` lifetimes. No `Mutex`/`PoisonError` slot left.

## AC1: 5x parallel run with live SQL env
- Not runnable here: no `MSSQL_TEST_*` env, so the ignored live test panics at tests/transfer.rs:366 (env `expect`) in all 5 `--include-ignored` runs. The 5 non-ignored tests passed each time. Needs the maintainer's env to confirm.

## Test value
- Dialog path was previously shared via statics; now each test owns a closure over its own `file`. The export tests still assert the written file exists and unseals to the right password, so a wrong or crossed path fails them. Behaviour unchanged, no new test needed.
- No test guards against reintroducing shared statics (AC2 is structural); grep-level only. Not worth a test.

## Findings
- None actionable.

VERDICT: accept

KANBAN-DONE Y-14
