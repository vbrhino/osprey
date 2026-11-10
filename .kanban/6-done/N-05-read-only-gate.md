---
id: N-05
title: Read-only gate: refuse every statement that could write
type: build
complexity: hard
depends_on: [N-04]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a user on a read-only client connection, I want the app to refuse any script that could change data, schema, rights or server state before it is sent, so that my safety never depends on the rights of the login.

## Scope

- `src/sql/readonly.rs`: `Refused`, `check_read_only`, tests

## Out of scope

- running anything (N-08 wires the gate and the rollback backstop)
- a SQL parser: the gate works on tokens

## Acceptance criteria

- [x] allowed: `SELECT …`, `WITH … SELECT …`, `(SELECT …)`, `DECLARE @v …`, `SET @v = (SELECT …)`, `SET NOCOUNT ON`, `SET STATISTICS IO ON`, `SET SHOWPLAN_XML ON`, `SET TRANSACTION ISOLATION LEVEL READ UNCOMMITTED`, `PRINT …`, `USE x`, `EXEC sp_help 'dbo.t'`, `EXECUTE sys.sp_helptext 'v'`, `SELECT … OFFSET 0 ROWS FETCH NEXT 5 ROWS ONLY`, several of these in one script separated by `;`, newlines or `GO`
- [x] refused, each with a test of its own bypass shape: `INSERT`/`UPDATE`/`DELETE`/`MERGE`/`TRUNCATE`; DDL (`CREATE`/`ALTER`/`DROP`); `GRANT`/`REVOKE`/`DENY`; `SELECT … INTO`; `WITH x AS (…) DELETE FROM x`; `SELECT 1; DROP TABLE t` and the same without `;`; a write after a `GO` batch
- [x] refused: `EXEC` of a proc not on the list, `EXEC('…')`, `EXEC @p`, `EXEC sp_executesql …`, `EXECUTE AS LOGIN = …`, `xp_cmdshell`, `BEGIN TRAN`/`COMMIT`/`ROLLBACK`/`SAVE`, `BEGIN … END`, `OPENQUERY`/`OPENROWSET`/`OPENDATASOURCE`, `NEXT VALUE FOR s`, `DBCC`, `BACKUP`, `RESTORE`, `BULK INSERT`, `KILL`, `SHUTDOWN`, `RECONFIGURE`, `SET IDENTITY_INSERT t ON`, any other `SET` option not on the list
- [x] a keyword inside a string, a comment or a `[quoted]` identifier is ignored (`SELECT 'DELETE' AS [drop] -- update` is allowed)
- [x] statement starts are checked at the start of each batch and after each `;`: a start not on the list (e.g. `WAITFOR`, `OPEN c`) is refused there; inside a batch without `;` the deny list is what protects
- [x] refused mid-batch without `;`, each with a test: `SELECT 1` newline `DISABLE TRIGGER trg ON t`, `ENABLE TRIGGER`, `CHECKPOINT`, `RECEIVE`, `SEND ON CONVERSATION`, `END CONVERSATION`, `SETUSER`
- [x] lock safety: `SET TRANSACTION ISOLATION LEVEL` only with `READ UNCOMMITTED`, `READ COMMITTED` or `SNAPSHOT` (`SERIALIZABLE`, `REPEATABLE READ` refused); the table hints `UPDLOCK`, `XLOCK`, `HOLDLOCK`, `TABLOCK`, `TABLOCKX`, `PAGLOCK`, `SERIALIZABLE` refused anywhere
- [x] a lex error and an empty script are refused
- [x] the `Refused` reason names the offending word, e.g. `read-only connection: DELETE is not allowed`

## Artifacts

- brief (= plan): `.kanban/briefs/N-05.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-05-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:19 kanban-flow: implement on local
- 2026-11-10 08:36 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — mutation check: 7 rule deletions (CHECKPOINT, SETUSER, NEXT VALUE, SET options, isolation, statement starts, xp_ prefix) each fail a test → 6-done
