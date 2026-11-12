# Review brief F-21 — facet: test-coverage

You review ONE facet of card F-21. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want templates for an object, so that I write DML and EXEC calls without looking up columns.

## Scope

- explorer menu → Script as CREATE / SELECT / INSERT / UPDATE / DELETE template / EXEC into a new tab

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] table DDL recreates PK, defaults and FKs on an empty database (live test)
- [ ] identity and computed columns left out of INSERT
- [ ] EXEC lists every parameter with its type as a comment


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

# F-21 review — test-coverage, round 1

`cargo test -q` passes. The live test is `#[ignore]` and was not run (no server).

Criteria: all three have a test. Findings are about gaps and weak assertions.

## Findings

1. src/sql/script_as.rs:~380 (`create_carries_...`) — the AC "table DDL recreates PK, defaults and FKs" is checked with `contains` on fragments. Two bugs would pass:
   - Wrong clause order or a missing `;` between statements.
   - A composite PK or FK emitting the wrong column order.
   No unit test has a multi-column PK or FK, although `name_list` and the fold in `script_foreign_keys` exist for that case. Add one exact-output CREATE test with a 2-column PK and a 2-column FK.

2. src/sql/script_as.rs (`column_line`) — `PERSISTED` computed columns (`computed.1 == true`) are untested in the unit tests. The unit fixture only uses `false`. The live test covers it only indirectly, through the subject comparison, and a dropped `PERSISTED` would still diff as a persisted flag. Assert `[total] AS (...) PERSISTED` in the unit test.

3. src/sql/script_as.rs (`action`) — the ON UPDATE branch is untested. The fixture's `on_update` is `NO_ACTION` and the live test has no ON UPDATE. If `ON DELETE` and `ON UPDATE` were swapped in `create`, the fixture would not notice. Add an FK with `on_update: "SET_DEFAULT"` and check that the underscore becomes a space.

4. src/sql/script_as.rs (`insert`) — the `DEFAULT VALUES` branch (all columns server-filled) is untested. Without it, an empty column list would emit invalid `INSERT INTO t ()`. Likewise, `update` returning `Err("no column to update")` is untested. Add one test for each.

5. src/sql/script_as.rs (`script`) — the dispatch error arms are untested:
   - `Exec` on a table.
   - Non-`Exec` on a routine.
   - `Update` and `Delete` on a view (only `Insert` is tested).
   - `Delete` output is never asserted anywhere, although the DELETE template is in scope.
   Add exact-string tests for `Delete` and `Select` on a table, and error tests for the arms above.

6. src/sql/script_as.rs (`exec`) — the no-parameter case (`EXEC [db].[s].[p];`) is untested. A procedure with no parameters could regress to a trailing-newline or malformed `EXEC` line.

7. src/sql/script_as.rs — `timestamp` omission is tested only for INSERT and UPDATE, and the `rv` column is in the fixture. `server_filled` also matches case-insensitively, but only the lowercase name is exercised. This is acceptable. The SELECT test does not include `rv`, so nothing checks that SELECT keeps server-filled columns.

8. src/db/catalog.rs (`script_*_query`, `type_expression`, row folding in `script_primary_key` and `script_foreign_keys`) — no unit test. Existing neighbours (`fold_foreign_keys`) have unit tests. The folding logic here is pure and testable if split out of the async functions. Today only the ignored live test exercises it, and the live test has no composite FK, no `char`/`varbinary`/`nchar` or `max` types, and no `numeric`/`time`/`datetimeoffset`. A wrong branch in `type_expression` (for example `nvarchar` length not halved, or the `-1` case) would ship unnoticed. The live comparison also cannot catch it for types it does not use.
   - Extend the live fixture with an `nchar(10)`, a `varchar(max)`, a `varbinary(16)` and a `time(3)` column, plus one composite FK. The subject-equality assertion then covers them.

9. tests/live.rs:~3010 — the INSERT assertion in the live test checks only the column list. It does not check that the identity column and the computed `total` are absent from the VALUES. The live test also never runs the generated INSERT, so the claim that the template is valid T-SQL is unproven. Run `INSERT ... DEFAULT VALUES` or a filled template once, or at least assert the placeholders.

10. tests/live.rs — the live subject comparison would pass if `script_subject` returned the same wrong data for both databases (for example, dropping defaults). The comparison is subject-to-subject and only proves create→read round-trips. The source is never compared against hand-written expectations. Add one direct assert on the source subject: `identity == Some(("5","2"))` for `script_customer`, the default constraint name, the PK kind `NONCLUSTERED` and `on_delete == "SET_NULL"`. Without them, a regression that loses data on both sides stays green. The `script_customer` seed of 5 and increment of 2 are exactly what the test sets up for this.

11. src/ui/app/tests/catalog.rs:1141 — only the success path of `show_script` is tested. Untested:
   - The stale `request_id` being dropped.
   - Error text reaching `definition_error` (for example `INSERT` on a view, `EXEC` on a table).
   - The `Event::ScriptSubjectFailed` handling in `drain_events`.
   - `definition_error` clearing on the next success.
   Add a stale-id test and a failure test. Both are plausible regressions in the `definition_id` sharing with the definition flow.

12. src/ui/explorer.rs — which kinds get which menu entries is untested. For example, procedures offering only EXEC and tables/views offering the five scripts. This is a pure choice (`TABLE_SCRIPTS` and the `kind == Procedure` branch) buried in `show*` drawing code, so it is exempt unless extracted. Views offer INSERT/UPDATE/CREATE/DELETE that always fail with "needs a table", and nothing pins that behaviour. Either test or filter the menu by `is_table`.

13. src/sql/script_as.rs (`a_view_only_has_a_select`) — asserts only `is_err()`, so any error passes. Assert the message (`"INSERT needs a table"`), otherwise a wrong branch such as `"no column to update"` would satisfy it.

## Test-quality notes

- `exec_lists_every_parameter...` and `insert_and_update_leave_out...` are exact-string and valuable.
- The `!text.contains("[shop]")` assertion in the CREATE test is good.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
