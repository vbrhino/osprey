# R-19 review — test-coverage (round 2)

`cargo test -q`: 968 passed, 0 failed. No project files touched.

## Round-1 findings

1. Routing of tree commands — fixed. `a_tree_command_goes_to_the_thread_of_its_own_profile` now opens two ES links and asserts the other thread hears nothing.
2. Listing answers reach their own tree — fixed. `a_listing_failure_reaches_the_tree_of_its_own_connection` answers for link 32 and asserts 32 re-requests while 31 still waits; `EsListFailed` now covered. `EsListed` shares the same match arm and `link_mut(profile_id)` lookup.
3. Local sort of hits — fixed. `the_hits_of_an_index_tab_sort_on_a_header_click` opens an index tab, feeds rows, clicks the header and asserts the permutation.
4. `open_index` assertions — fixed. Title, profile_id, index, script, select-on-reuse, distinct index and distinct connection all asserted.
5. App-level reuse — fixed. `a_second_click_on_an_index_reruns_its_tab` asserts no new tab and a second Execute.
6. `send_es` error arms — fixed. SQL-backend and stopped-thread tests assert the failed status with the engine/stop message.
7. Comment placement — fixed; the key-tab comment sits above `open_key_reuses…` again.
8. Minor, accepted as is.

No new defects from the fixes: the `pub(super)` widening in `tests/sort.rs` is test-only and the new tests would fail on the bugs they name.

VERDICT: accept

KANBAN-DONE R-19
