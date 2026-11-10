# Review brief N-05 — facet: test-coverage

You review ONE facet of card N-05. You do not fix anything; you do not commit.

## The card
## Story

As a user on a read-only client connection, I want the app to refuse any script that could change data, schema, rights or server state before it is sent, so that my safety never depends on the rights of the login.

## Scope

- `src/sql/readonly.rs`: `Refused`, `check_read_only`, tests

## Out of scope

- running anything (N-08 wires the gate and the rollback backstop)
- a SQL parser: the gate works on tokens

## Acceptance criteria

- [ ] allowed: `SELECT …`, `WITH … SELECT …`, `(SELECT …)`, `DECLARE @v …`, `SET @v = (SELECT …)`, `SET NOCOUNT ON`, `SET STATISTICS IO ON`, `SET SHOWPLAN_XML ON`, `SET TRANSACTION ISOLATION LEVEL READ UNCOMMITTED`, `PRINT …`, `USE x`, `EXEC sp_help 'dbo.t'`, `EXECUTE sys.sp_helptext 'v'`, `SELECT … OFFSET 0 ROWS FETCH NEXT 5 ROWS ONLY`, several of these in one script separated by `;`, newlines or `GO`
- [ ] refused, each with a test of its own bypass shape: `INSERT`/`UPDATE`/`DELETE`/`MERGE`/`TRUNCATE`; DDL (`CREATE`/`ALTER`/`DROP`); `GRANT`/`REVOKE`/`DENY`; `SELECT … INTO`; `WITH x AS (…) DELETE FROM x`; `SELECT 1; DROP TABLE t` and the same without `;`; a write after a `GO` batch
- [ ] refused: `EXEC` of a proc not on the list, `EXEC('…')`, `EXEC @p`, `EXEC sp_executesql …`, `EXECUTE AS LOGIN = …`, `xp_cmdshell`, `BEGIN TRAN`/`COMMIT`/`ROLLBACK`/`SAVE`, `BEGIN … END`, `OPENQUERY`/`OPENROWSET`/`OPENDATASOURCE`, `NEXT VALUE FOR s`, `DBCC`, `BACKUP`, `RESTORE`, `BULK INSERT`, `KILL`, `SHUTDOWN`, `RECONFIGURE`, `SET IDENTITY_INSERT t ON`, any other `SET` option not on the list
- [ ] a keyword inside a string, a comment or a `[quoted]` identifier is ignored (`SELECT 'DELETE' AS [drop] -- update` is allowed)
- [ ] statement starts are checked at the start of each batch and after each `;`: a start not on the list (e.g. `WAITFOR`, `OPEN c`) is refused there; inside a batch without `;` the deny list is what protects
- [ ] refused mid-batch without `;`, each with a test: `SELECT 1` newline `DISABLE TRIGGER trg ON t`, `ENABLE TRIGGER`, `CHECKPOINT`, `RECEIVE`, `SEND ON CONVERSATION`, `END CONVERSATION`, `SETUSER`
- [ ] lock safety: `SET TRANSACTION ISOLATION LEVEL` only with `READ UNCOMMITTED`, `READ COMMITTED` or `SNAPSHOT` (`SERIALIZABLE`, `REPEATABLE READ` refused); the table hints `UPDLOCK`, `XLOCK`, `HOLDLOCK`, `TABLOCK`, `TABLOCKX`, `PAGLOCK`, `SERIALIZABLE` refused anywhere
- [ ] a lex error and an empty script are refused
- [ ] the `Refused` reason names the offending word, e.g. `read-only connection: DELETE is not allowed`


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
