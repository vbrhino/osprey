# F-22 review: test-coverage (r2)

r1 findings:
1. Fixed — `a_referenced_column_opens_the_rows_that_point_at_it` covers `Referencing rows` (tab, chip column/value, SQL).
2. Fixed — live test asserts `pairs` in both directions and runs the reverse query (2 child rows).
3. Fixed in effect — live test now checks pair direction; chips and `follow_link` are covered by the unit tests. The live test still builds the query by hand (type "int"), which is acceptable.
4. Fixed — `entries_need_every_key_column_and_keep_apart_keys_to_one_table` covers the partial key, case-insensitive match, duplicate-label suffix and the three `follows_of` guards (Plan slot, no table, details Loading).
5. Fixed — test 1 asserts chip (column, value) pairs.
6. Fixed — `a_link_stays_out_of_the_menu_of_a_column_outside_its_key`.

New defects from the fix: none. Test suite run: no failures.

VERDICT: accept
KANBAN-DONE F-22
