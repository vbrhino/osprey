# Q-17 review — test-coverage (r3)

`cargo test -q`: 808 passed, 0 failed.

r2 finding 1 is closed. `src/ui/app/tests/tree.rs:497` (`the_bar_offers_the_databases_of_its_own_connection`) now checks both bars: the connection on screen first, then the other one after `tabs.select(0)`. Both mis-keyings from r2 now fail:
- one shared list that each answer overwrites: the erp bar offers `ledger`.
- every list stored under the active profile: the erp bar has no `archive`.

All acceptance criteria have a test that fails when the behaviour breaks; no new findings.

VERDICT: accept
KANBAN-DONE Q-17
