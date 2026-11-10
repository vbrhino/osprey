# N-05 — implement report (r2, rework after review r1)

## Changed

`src/sql/readonly.rs` only (+121 / -41). Committed: `8aee1cd N-05: gate review r1: case-insensitive tests, empty batches, isolation clause shape`.

### test-coverage findings (verdict was rework)

- **case-insensitive deny list** — new test `denied_words_are_refused_whatever_their_case`:
  `("SELECT 1\ndelete from t", "delete")` and `("SELECT * FROM t WITH (updlock)", "updlock")`.
  Mutation `text == *word` now fails 2 tests (was: all 25 passed).
- **`dynamic_sql_and_extended_procs_are_refused` caught no deny-list bug** — split: the two EXEC-operand
  attacks (`EXEC sp_executesql N'…'`, `EXEC xp_cmdshell 'dir'`) moved into
  `exec_must_name_an_allowed_info_proc` (plus the new `EXEC master..xp_cmdshell 'dir'` → `master`, a
  three-part name that hides behind the `sys.` qualification); the new
  `dynamic_sql_and_extended_procs_are_denied_words` tests the deny path where the name is **not** the
  EXEC operand: `EXEC sp_help xp_cmdshell` / `EXEC sp_help sp_executesql`.
- **empty script edge cases** — `check_read_only` now refuses a batch whose tokens are all `;` (which
  includes a batch with no tokens at all: comments/whitespace only). Test `empty_script_is_refused`
  covers `""`, whitespace, `\nGO\n`, `-- only a comment`, `/* x */`, `;`, `;;`, `SELECT 1\nGO\n-- done`.
- **isolation clause shape** — new test `isolation_clause_must_be_complete`:
  `SET TRANSACTION ISOLATION LEVEL READ` → `READ`, `SET TRANSACTION ISOLATION LEVEL` → `LEVEL`,
  `SET TRANSACTION foo` → `foo`. `check_isolation` now carries the last accepted word so the refusal
  always names a word that is in the script (was: a fixed fallback).
- **duplicate DDL case** — `ddl_is_refused` now uses `DROP TABLE t` at batch start;
  `write_without_semicolon_is_refused` covers both no-`;` shapes: newline **and** same line
  (`SELECT 1 DROP TABLE t`).
- **start check in a later GO batch** — `unknown_statement_starts_are_refused` adds
  `SELECT 1\nGO\nWAITFOR DELAY '00:00:01'`.

### architecture findings

- A batch with no tokens is refused as `empty script` (see above).
- `TRANSACTION` dropped from `SET_OPTIONS`: `check_set` handles it before the list, so the entry was dead.
- `SET NOCOUNT ON, IMPLICIT_TRANSACTIONS ON` (comma list) — **parked, see open points**.

### code-guidelines findings

- `check_batch` is now linear: deny check → start check → `continue` for non-words → one
  `match keyword(token.text)` dispatch (`Keyword::{Next, Exec, Set}`); no double `if let Some(text) = word`,
  no chain of `eq_ignore_ascii_case` ifs.
- `check_isolation(tokens, mut at: usize, mut previous: &str)` — parameter is `mut`, no `let mut at = at;`.
- Comment above `write_statements_are_refused` names the bug it catches (word missing from the deny
  list: mid-batch nothing refuses it, at batch start the start-check reason names no word).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished`, no warnings; lib **138 passed / 0 failed / 2 ignored** (the 2 are the live
tests); integration + doc tests ok. 27 tests in this file.

Mutation re-check (scratch, source restored after each): case-sensitive deny → 2 tests fail; `READ`
alone accepted → `isolation_clause_must_be_complete`; empty-batch rule off → `empty_script_is_refused`;
start rule off → `unknown_statement_starts_are_refused`; NEXT rule off → `sequence_values_are_refused`;
SET rule off → 3 tests; EXEC rule off → `exec_must_name_an_allowed_info_proc`; isolation levels
unrestricted → 2 tests; `sys.` qualification dropped → `read_only_scripts_pass`.
Removing `SP_EXECUTESQL` / `SEND` from the deny list was blocked by the local arbiter (source edit that
removes a security rule); verified by reasoning instead: `EXEC sp_help sp_executesql` would pass, and
`… SEND ON CONVERSATION …` would be refused with `CONVERSATION` instead of `SEND`, so both tests fail.

## Open points

- **`SET` comma lists** (`SET NOCOUNT ON, IMPLICIT_TRANSACTIONS ON`): still accepted. `check_set` judges
  the option after `SET`; the rest of the clause is unchecked, and finding its end needs a parser — a
  `,` may legitimately follow a value in other shapes (`SET NOCOUNT ON SELECT a, b FROM t`), so a blanket
  rule would refuse valid read-only scripts. No write is possible: the deny list still blocks every write
  word and N-08's rollback backstop undoes one. Parked as a known limitation; if the board wants it
  closed, the honest fix is per-option arity (option → number of value tokens), which is a bigger rule set.
- A comment-only or `;`-only batch is now refused as `empty script`, so `SELECT 1 GO -- done` is refused
  too. That is the fail-closed reading the architecture review asked for; N-08 should not append a
  trailing comment batch to a script.
- Deny-list words are refused anywhere, so a column literally named `send`/`save`/`into` is refused —
  accepted cost of failing closed.
- Nothing wires the gate yet: N-08 (gate + `BEGIN TRAN` / `IF @@TRANCOUNT > 0 ROLLBACK` backstop).

KANBAN-DONE N-05
