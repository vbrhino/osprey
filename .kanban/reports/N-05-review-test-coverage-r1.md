# N-05 review — test-coverage, round 1

Base: `git diff build...HEAD` (only `src/sql/readonly.rs`). fmt, clippy `-D warnings` and `cargo test` are green.
I checked findings with mutations in a scratch copy; the worktree is untouched.

## Findings

- `src/sql/readonly.rs:160-162` + tests 311-531 — nothing tests that the deny list ignores case. Every refusal test writes the denied word in upper case. Mutation `text == *word` (case-sensitive) passes all 25 tests, and then `SELECT 1\ndelete from t` goes through. A batch with no `;` has only the deny list to protect it (see the AC), so this is the main bypass shape. Fix: add a lower-case or mixed-case mid-batch write, e.g. `("SELECT 1\ndelete from t", "delete")`, plus a lower-case hint or DDL word.
- `src/sql/readonly.rs:417-429` (`dynamic_sql_and_extended_procs_are_refused`) — this test catches no deny-list bug. Both scripts are refused by `check_proc`, because neither name is an info proc, before `SP_EXECUTESQL` or the `xp_` prefix in `is_denied` matters. Mutation: remove `SP_EXECUTESQL` and the `xp_` branch → all tests still pass. Its only effect is to repeat `EXEC sp_weird`. Fix: test the deny path directly, with a script where the name is not the `EXEC` operand (e.g. `EXEC sp_help 'x', xp_cmdshell` or `EXEC @r = xp_cmdshell 'dir'` with an assert on the word). If no reachable shape exists, drop the dead deny entries.
- `src/sql/readonly.rs:113-114` + `empty_script_is_refused` (600-605) — the empty-script AC misses its edge cases. `-- only a comment`, `/* x */`, `;` and `;;` each return `Ok(())`: the batch is non-empty but has no tokens, so `check_batch` passes. No test covers a batch with only comments or only `;`. A script the gate judged nothing in is allowed. Fix: refuse a script with no tokens at all, and add these four to the test.
- `src/sql/readonly.rs:236-242` + `isolation_level_is_limited` — no test for an isolation clause that is cut short or has the wrong shape. Mutation "`READ` alone → Ok" passes all tests. Fix: add `SET TRANSACTION ISOLATION LEVEL READ`, `SET TRANSACTION ISOLATION LEVEL` and `SET TRANSACTION foo`, each with its refusal word. This covers the `refuse_at` fallback paths, which nothing tests now.
- `src/sql/readonly.rs:335` vs `376-381` — `ddl_is_refused` has the case `SELECT 1; DROP TABLE t`, which is exactly `write_after_semicolon_is_refused`. Two tests, one bug. Fix: make one of them a different shape, e.g. `SELECT 1 DROP TABLE t` on one line, which the AC calls "the same without `;`". As written, only the newline form is tested.
- `src/sql/readonly.rs:587-597` (`unknown_statement_starts_are_refused`) — the statement-start check is tested at the first batch's start and after `;`, but not at the start of a later `GO` batch (AC: "at the start of each batch"). Fix: add `SELECT 1\nGO\nWAITFOR DELAY '0'`.

VERDICT: rework

KANBAN-DONE N-05
