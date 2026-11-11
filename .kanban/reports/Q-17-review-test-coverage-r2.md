# Q-17 review — test-coverage (r2)

`cargo test -q`: 808 passed, 0 failed.

r1 findings 1, 2, 3 and 5 are closed: form contents per action, Explorer `Send` / `InsertSql` / `ScriptDefinition` / `ToggleFavorite` / `SetConfirmWrites` on a connection that is not on screen, two-profile dot test with a custom `color`, refused delete keeps the link. Each new test fails under the old active-tab routing.

## Findings

1. `src/ui/app/tests/tree.rs:496` (`the_bar_offers_the_databases_of_its_own_connection`): r1 finding 4 is only half closed. The bar under test belongs to erp (97), which is both the active link and the last one `drain_events` walks (`src/ui/app.rs:351` follows `self.links` order: shop, then erp). The two likely ways to key the list wrong still pass:
   - one shared list that each answer overwrites. erp's answer lands last, so the bar shows `ledger` and no `archive`.
   - storing every answer under the active profile instead of the event's `profile_id`. Same result.

   The comment names this bug ("a database list kept under the wrong connection"), but the test cannot catch it. Fix: `app.tabs.select(0)` before line 535 and check shop's bar (`archive` offered, `ledger` not). Or check both bars.

VERDICT: rework
KANBAN-DONE Q-17
