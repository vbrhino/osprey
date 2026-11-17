# Y-43 review r2 — test-coverage

`cargo test -q` passes (1951 unit tests; live tests are `#[ignore]` and were not run).

r1 findings:
1. 4 pipelines — fixed. `folder_batches` is the one split, used by `read_folder`; its test pins 450 keys to 4 batches of 50, and a smaller folder to one.
2. Mixed folder — fixed. The key_tree test now right-clicks `shop 3` (hashes plus a string) and asserts no entry.
3. Non-hash key — fixed. Live test `a_folder_table_keeps_a_key_that_is_no_hash`.
4. Cancel, error and reopen — fixed. Live tests for a cancelled read (`cancelled`) and a dropped connection (marked lost, next read reopens).
5. 100-field boundary — fixed. An `exact` hash of 100 fields with cursor 0 gets no mark.
6. Reopen of a folder — fixed. `open_folder_reuses_its_tab_and_puts_it_over_with_the_keys_it_is_given`.
7. `key` column outside a folder table — fixed. `a_key_column_in_a_run_that_is_not_a_folder_table_leads_nowhere`.
8, 9: minor, not required.

No new defect in the changed tests.

VERDICT: accept

KANBAN-DONE Y-43
