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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
