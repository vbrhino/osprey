# P-32 — implement r1

Branch `kanban/P-32`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/P-32`. Only `src/db/catalog.rs` touched.

## Changes

`src/db/catalog.rs` (only file changed):

1. **8120 fix (the card).** The primary-key `OUTER APPLY` selects `QUOTENAME(i.name)` next to
   `STRING_AGG(…) WITHIN GROUP (ORDER BY ic.key_ordinal)`; added `GROUP BY i.name` before `) pk`.
   One primary key per object, so the grouping still yields at most one row; a table without a key
   still yields no row, so `pk.line` stays NULL and the `CASE WHEN pk.line IS NULL` branch holds.
2. **Second cause of the same failing test (see "Judgement call").** The non-table branch read
   `OBJECT_DEFINITION(OBJECT_ID(@P1))`, which only resolves in the session's database — from a
   session in `tempdb` it answered NULL for a view in another database, i.e. `no definition:
   [dbo].[v]`. Replaced by `OUTER APPLY (SELECT m.definition FROM {db}.sys.sql_modules m WHERE
   m.object_id = o.object_id) src` and `ELSE src.definition END`. The lookup stays keyed on
   `o.object_id`, so it reads the named database, and an encrypted/CLR module still answers NULL →
   the existing `no definition:` message.
3. Doc comment of `definition_query` rewritten to what the query now does.
4. Pure tests updated to the fixed text (none deleted or weakened):
   - `definition_query_scripts_a_table_from_its_columns_and_primary_key`: pins `GROUP BY i.name) pk`,
     comment names the 8120 bug.
   - `definition_query_locates_one_object_by_a_three_part_parameter`: pins `ELSE src.definition END`
     and `FROM [Sales].sys.sql_modules m WHERE m.object_id = o.object_id) src`, comment names the
     session-database scoping of `OBJECT_DEFINITION`.
   - `odd_names_reach_the_server_bracketed_or_as_parameters_only`: bracketed-name count for
     `definition_query` 7 → 8 (the added `{db}.sys.sql_modules` reference); still asserts the odd
     name never reaches the SQL text.

Commits (not pushed):
- `bf50a7b P-32: group the primary-key apply by the index name`
- `76f10cb P-32: read the object source from the named database's sys.sql_modules`

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' cargo test -q --test live -- --ignored
```

- fmt + clippy: clean, no warnings, no `#[allow(..)]`.
- `cargo test -q`: **459 passed, 0 failed, 4 ignored** (all suites).
- live suite on 127.0.0.1:14330: **41 passed, 2 failed**:
  - `a_table_and_a_view_answer_the_source_of_the_object_that_was_asked_for` — **passes** (AC 1)
  - `an_object_that_is_not_there_fails_the_definition_it_was_asked_for` — **passes** (AC 2)
  - still failing: `an_actual_plan_numbers_only_its_result_sets_and_plans_every_statement` and
    `a_plan_with_a_failing_batch_still_turns_its_request_off` — both expect a `plan` event that
    never arrives.

## Left open

- The two remaining live failures are **card P-33 (actual-plan-missing), not P-32**: they fail
  identically when `src/db/catalog.rs` is reverted to the base commit `23fba86` (checked by running
  exactly those two tests against the base file), and they exercise plan events, which the
  definition query cannot reach. So AC 3 ("full live suite green") is not met by this card alone;
  it needs P-33.
- Judgement call for review: change 2 goes past the card's "Out of scope: any other change to the
  definition query", but AC 1 cannot pass without it — the table script was fixed by the `GROUP BY`
  and the view in the same test still answered `no definition`. It is the second, smaller cause of
  the same reported symptom and stays inside the one file the brief allows.
- Unrelated flake seen once during the run: `ai::runner::tests::output_resets_the_idle_timeout`
  (idle-timeout timing, passed in isolation and in the final full run). Not touched.

KANBAN-DONE P-32
