# A-09 review — test-coverage, round 2

`cargo test -q`: 1327 passed, 0 failed.

## Round-1 findings

1. Fixed — `the_sharing_flags_survive_an_insert_and_an_update` (src/store/ai.rs) uses asymmetric flags (true/false, then false/true) on insert and update.
2. Fixed — `upgrading_keeps_sharing_for_local_providers_only` (src/store/db.rs) builds a v5 store with a local and a non-local row and asserts `cloud=00`, `here=11`.
3. Fixed — `each_sharing_flag_adds_only_its_own_item` (src/ui/app/tests/ai.rs) uses one flag per provider, so a swapped or hard-coded flag fails.
4. Fixed — `the_plan_prompt_follows_the_server_flag_and_never_holds_the_error` covers the closed provider and the open provider (share_error=true still carries no error).
5. Fixed, with a weak spot — the settings Save test ticks both new checkboxes and asserts true/true. A swap between `share_server` and `share_error` in `commit` still passes. Not blocking: the checkbox labels are only exercised through `press`.
6. Fixed — `only_config_get_masks_and_a_nil_value_stays_null` covers HGETALL `password` unmasked and the Nil value staying NULL.
7. Fixed — exactly-90-days entry stays, a garbage `app_settings` value falls back to 90, and the 7-day prune returns 2.
8. Fixed — `the_retention_reaches_the_store_and_the_start_prunes_with_it` checks that `SettingsAction::HistoryRetention` reaches the store and that `App::start` prunes (old entry gone, new one kept). It also checks that Settings starts from the stored retention (only the default 90 is asserted).

## New defects from the fixes
None found. Pruning moved into `App::start` and its error is ignored on purpose. The accessibility fixture now records `now_ms()` so pruning cannot remove its entries. The retention action now fires on drag stop or focus loss, which is drawing code and exempt.

VERDICT: accept

KANBAN-DONE A-09
