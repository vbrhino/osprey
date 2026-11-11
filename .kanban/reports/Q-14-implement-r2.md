# Q-14 — implement r2 (rework of the test-coverage findings)

## Changed

| File | What |
| --- | --- |
| `src/ui/app/run.rs` | the refusal block that was duplicated in `send_run`/`send_explain` extracted into `fn start_query_in_tab(&mut self) -> Option<u64>` (session id + tab binding in one place; on refusal: session back on its last query, `run_error` set, nothing sent); `TAB_OF_ANOTHER_CONNECTION` now `pub(super)` so the app tests name it |
| `src/ui/app.rs` | `pub(super) const NO_PROFILE: i64 = 0` for "connected without a stored profile" (was a bare `0` in `tab_profile_id`) |
| `src/ui/tabs.rs` | `show_bar` no longer collects a `Vec<usize>` per frame: the spinner check reads `self.running` directly (disjoint field borrow) |
| `src/ui/app/tests/mod.rs` | `APP_PROFILE = NO_PROFILE`; `STORED_PROFILE: i64 = 1` used by `connect_as` |
| `src/ui/app/tests/run.rs` | 2 new tests (item 1) |
| `src/ui/app/tests/tabs.rs` | 2 new tests (item 1, real profile id) |
| `src/ui/tabs.rs` tests | 4 new tests (items 2, 3, 4, 5) + `profile_id` of the reused key tab asserted (item 6, minor) |

## Findings → what covers them now

| # | Finding | Test |
| --- | --- | --- |
| 1 | refusal path untested | `a_run_in_a_tab_of_another_connection_is_refused` (nothing sent, `session.status` unchanged, tab still `Idle`, refusal on the status line, history unchanged) and `a_plan_request_in_a_tab_of_another_connection_is_refused` (`no_run_sent`) |
| 1 | `tab_profile_id` / `Disconnected` wiring never with a real id | `a_run_on_a_stored_profile_reports_under_its_own_id` (rows and status line under `STORED_PROFILE`) and `disconnecting_ends_the_run_of_the_stored_profile` (run ends, rows stay) |
| 2 | unbound tab accepted by `start`, stays `None` | `a_tab_with_no_connection_takes_the_run_of_the_open_connection` |
| 3 | `running.retain(owner != profile_id)` | `a_new_run_on_a_connection_replaces_the_tab_it_ran` |
| 4 | `close` with several running tabs | `closing_a_tab_shifts_every_running_tab_around_it` (runs before, after and on the closed tab; two closes) |
| 5 | `disconnected` for a profile running nothing | `disconnected_of_a_connection_running_nothing_changes_nothing` (other profile's run and this profile's finished result untouched) |
| 6 | `open_table`/`open_key` reuse across profiles | already caught by `the_same_table_on_two_connections_opens_two_tabs` and `open_key_reuses_the_key_tab_of_its_connection_only` (see mutation table); `profile_id` of the reused key tab now asserted |
| 7 | `add()` on an unbound active tab | already covered: `add_takes_the_lowest_free_number_and_shows_the_new_tab` compares `saved()`, whose `SavedTab` helper carries `profile_id: None` |

## Mutation check (each mutation reverted after running)

All 14 mutations below make a test fail — none slips through:

| Mutation | Failing test |
| --- | --- |
| `start`: `is_some_and` → `map_or(true, ..)` | `a_tab_with_no_connection_takes…` |
| `start`: drop `running.retain(owner != …)` | `a_new_run_on_a_connection_replaces…` |
| `close`: shift only the first running entry | `closing_a_tab_shifts_every_running_tab_around_it` |
| `close`: `running.clear()` instead of retain-by-index | same |
| `open_table`: drop the `profile_id` check | `the_same_table_on_two_connections_opens_two_tabs` |
| `open_key`: drop the `profile_id` check | `open_key_reuses_the_key_tab_of_its_connection_only` |
| `disconnected`: clear every run | `disconnected_of_a_connection_running_nothing_changes_nothing` |
| `disconnected`: drop the "still Running" guard | `disconnected_keeps_the_failure_a_tab_found_itself` |
| refusal: drop status restore / drop `run_error` / drop the refusal | the two `…another_connection…` app tests |
| `send_run`: `record(&sql)` moved back before the tab start | `a_run_in_a_tab_of_another_connection_is_refused` |
| `Disconnected`: `tabs.disconnected(NO_PROFILE)` | `disconnecting_ends_the_run_of_the_stored_profile` |
| `tab_profile_id`: always `NO_PROFILE` | `a_run_on_a_stored_profile_reports_under_its_own_id` |

One test the r1 round added was **dropped** in this round: `a_tab_with_no_connection_is_not_reused_for_a_table_or_a_key`. No
mutation of `open_table`/`open_key` makes it fail — a tab with `profile_id: None` also has `table`/`key` `None`, so the
reachable form of that rule is the cross-profile one, which the two tests in the table above already catch. Keeping it
would be a coverage-only test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: no clippy warnings; `701 passed; 0 failed; 5 ignored` (lib), `2 passed` (integration), `43 ignored` (live tests,
no server touched). Committed on this branch: `e6aaa0a Q-14: cover the per-connection tab rules; one refusal helper in
the app`. Not pushed.

## Left open

- `session.status.clone()` in `start_query_in_tab` still runs on every run (code-guidelines note, "taste"): it is the
  price of letting `Tabs::start` be the only place that decides. Avoiding it means the app re-checking the tab binding,
  which duplicates the rule; Q-15 replaces this path anyway.
- Architecture note kept as-is: a second `start` on a connection that still runs a tab drops the old entry but leaves
  that tab `Status::Running`. The app cannot reach it (`ANOTHER_RUNNING` guards it); the new test documents that the
  running slot moves. A `Tabs`-level invariant (finish or refuse the old run) is a Q-15 decision.
- `open_key` leaves the editor empty — `kv::reply::view_command(key, kind)` needs the key's type: Q-23.
- App routing (links, "not connected" restored tabs, closing a connection keeping its tabs) is Q-15.

KANBAN-DONE Q-14
