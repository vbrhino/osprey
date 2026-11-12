# A-08 review — test-coverage (r2)

cargo test -q: green (1314 passed).

r1 findings:
- Env default for unvisited USE target: fixed — gate.rs `a_write_after_use_on_a_sensitive_profile_asks_by_default_and_names_that_database` (Production, no stored row, asks, dialog names `other`).
- Mixed script, first-Confirm-wins: fixed — `a_mixed_script_asks_for_any_write_on_a_confirming_database_and_only_then` (master write before `USE off_db` asks; `USE on_db; SELECT` runs).
- Cache branch + case: fixed — `use_judges_a_database_by_the_connections_cached_setting_in_any_case` (cache true vs store false, `USE PROD`).
- Actual-plan path: fixed — `an_actual_plan_after_use_is_judged_on_the_database_it_switched_to`.
- `unquote`: fixed — bracket/double-quote doubled closers, lowercase `use`.
- Trailing `;`, bare `USE x`, untokenisable script: fixed — `the_semicolon_of_a_use_belongs_to_no_piece`, `a_script_that_cannot_be_tokenised_...`.
- `Box::leak` helper: fixed (String compare).
- Two Production profiles each store their default: fixed — `two_production_profiles_with_one_server_name_each_store_their_default`.

New defects from the fixes: none found. History/favourites stay server-keyed (untouched; note in the report).

VERDICT: accept
KANBAN-DONE A-08
