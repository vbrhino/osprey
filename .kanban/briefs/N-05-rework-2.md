# N-05 — Read-only gate: refuse every statement that could write

You implement card N-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `check_read_only` in `src/sql/readonly.rs` exactly as in `.kanban/architecture.md`. Read the
section **Read-only connections** there first: it is the specification. Fail closed: when in doubt, refuse.

## Algorithm (tokens from `crate::sql::lex::tokenize`, per batch from `crate::sql::batch::split_batches`)
1. No batches, or a lex error in any batch → refused.
2. Every `Word` anywhere (case-insensitive) on the deny list → refused:
   `INSERT UPDATE DELETE MERGE TRUNCATE CREATE ALTER DROP GRANT REVOKE DENY INTO BEGIN COMMIT ROLLBACK SAVE
   BACKUP RESTORE DBCC KILL SHUTDOWN RECONFIGURE BULK WRITETEXT UPDATETEXT OPENQUERY OPENROWSET OPENDATASOURCE
   SP_EXECUTESQL DISABLE ENABLE CHECKPOINT RECEIVE SEND CONVERSATION SETUSER UPDLOCK XLOCK HOLDLOCK TABLOCK
   TABLOCKX PAGLOCK SERIALIZABLE`, and every word starting with `XP_`. (`SERIALIZABLE` covers both the hint
   and the isolation level.)
3. `NEXT` followed by `VALUE` → refused (`FETCH NEXT 5 ROWS` stays allowed).
4. Every `EXEC`/`EXECUTE` anywhere: the next token must be a `Word` that is an allowed proc, optionally as
   `sys.` + proc (Word `sys`, Punct `.`, Word proc). Anything else → refused. The allowed procs are listed in
   `architecture.md`; keep them in one `const` slice.
5. Every `SET` anywhere: the next token must be a `Variable` or a `Word` in the allowed options:
   `NOCOUNT STATISTICS SHOWPLAN_XML SHOWPLAN_TEXT SHOWPLAN_ALL TRANSACTION ROWCOUNT LANGUAGE DATEFORMAT DATEFIRST
   ARITHABORT ANSI_NULLS ANSI_WARNINGS ANSI_PADDING QUOTED_IDENTIFIER CONCAT_NULL_YIELDS_NULL LOCK_TIMEOUT
   DEADLOCK_PRIORITY XACT_ABORT TEXTSIZE`. Else → refused. After `SET TRANSACTION ISOLATION LEVEL` only
   `READ UNCOMMITTED`, `READ COMMITTED`, `SNAPSHOT` (so `REPEATABLE READ` is refused here).
6. Statement starts: the first token of each batch and every token after a `Semicolon` (skip runs of `;`)
   must be `SELECT`, `WITH`, `DECLARE`, `SET`, `PRINT`, `USE`, `EXEC`, `EXECUTE`, or Punct `(`. Else → refused.
   A trailing `;` at the end is fine. T-SQL does not need `;` between statements, so this rule only sees
   the starts it can see; do not try to find other statement boundaries (that needs a parser) — rules 2–5
   apply to every token and are what protect a batch without `;`.
- Word comparison: `eq_ignore_ascii_case`; no `to_uppercase` allocation per token.
- Reason text: `"<WORD> is not allowed"` with the word as written, `"empty script"`,
  `"<lex error>"`, `"only SELECT, WITH, DECLARE, SET, PRINT, USE and info procs may start a statement"`.

## Tests
One test per bypass shape in the acceptance criteria (they are the attack list; a reviewer will delete a
rule and expect a test to fail). Group the allowed scripts in one table-driven test.

## Pointers
- `src/sql/lex.rs`, `src/sql/batch.rs` (done).
- Prior art the user trusts: `~/Agent/ce/tools/dicco/dicco.js` lines 22–27 (strip comments, start with
  SELECT/WITH, deny write keywords). This gate is the stricter, token-based version of it.

## Boundaries
Only `src/sql/readonly.rs`.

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

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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




