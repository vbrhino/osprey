# P-22 review: test-coverage (r2)

## r1 finding: no test for "in one transaction"

Fixed in ced9cde. `a_save_that_fails_halfway_leaves_the_tabs_saved_before_it` installs a `BEFORE INSERT` trigger that aborts on title `bad`. It saves `[ok, bad]` over `kept`, then asserts that:
- the save returns the trigger's error;
- the rows still read `0:kept/SELECT 0`;
- `tabs()` still returns `kept`.

Mutation check: with the transaction removed (plain connection, no commit), this test fails and the other 5 matching tests pass. The file was restored afterwards and the working tree is clean.

No new defect from the fix. The test only adds a trigger inside its own in-memory store.

VERDICT: accept

KANBAN-DONE P-22
