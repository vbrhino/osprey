# N-05 review — test-coverage, round 2

Re-review of 8aee1cd against the r1 findings. fmt, clippy `-D warnings` and `cargo test` (138 passed) are green.
I re-ran the r1 mutations in a scratch copy, and each one is now caught.

## r1 findings

- Deny list ignores case: fixed. `denied_words_are_refused_whatever_their_case` fails under the `text == *word` mutation.
- `SP_EXECUTESQL` / `xp_` deny path: fixed. `dynamic_sql_and_extended_procs_are_denied_words` (`EXEC sp_help xp_cmdshell`, `EXEC sp_help sp_executesql`) fails when either entry is removed. The old operand cases moved into `exec_must_name_an_allowed_info_proc`, together with `master..xp_cmdshell`.
- Empty/comment-only/`;`-only scripts: fixed. The new per-batch check is caught by `empty_script_is_refused` when it is removed.
- Isolation clause cut short or wrong shape: fixed. `isolation_clause_must_be_complete` catches both "`READ` alone → Ok" and a hard-coded fallback word.
- Duplicate `SELECT 1; DROP TABLE t`: fixed. `ddl_is_refused` now uses `DROP TABLE t`, and the same-line `SELECT 1 DROP TABLE t` is tested.
- Statement start in a later GO batch: fixed (`SELECT 1\nGO\nWAITFOR …`).

## New defects from the fix

None in this facet. One behaviour change is outside this facet: because empty batches are checked per batch, `SELECT 1\nGO\n-- done` is now refused as an empty script. This is deliberate and tested. It fails safe, but a trailing `GO` plus a comment is a common script ending. That is for the functional reviewer to judge.

VERDICT: accept

KANBAN-DONE N-05
