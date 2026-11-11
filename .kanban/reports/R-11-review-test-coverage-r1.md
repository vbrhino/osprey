# R-11 review: test-coverage, round 1

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 902 passed / 0 failed. `grep -rn is_kv src` is empty. The diff adds and removes no test (`git diff build...HEAD --stat -- src/ui/app/tests` is empty), so the by-name and by-count criterion holds.

## Covered by an existing test that would fail on a regression

- explain cap: `explain_the_ai_and_the_search_are_off_for_a_redis_tab`
- ai cap: same test
- palette cap: same test, plus `ctrl_p_still_opens_the_search_on_a_sql_tab` as the SQL half
- Redis `Disconnect` in `disconnect_link`: `disconnecting_a_redis_connection_sends_its_own_disconnect`
- Redis `Execute` in `run.rs`: `a_redis_run_goes_to_the_redis_thread_and_into_the_log`
- key tree instead of SQL tree (`conn_tree.rs`, `catalog` cap): `the_key_tree_lists_keys_and_a_click_opens_one_with_its_command`
- SQL side of completion, `request_catalog` and `request_databases`: `tests/catalog.rs` and `tests/tree.rs`

## Findings

1. `src/ui/app/connection.rs:111-119` (`tab_caps`): the closed-connection branch is untested. A tab bound to a closed Redis profile resolves its caps from `profile.kind`, and the removed `tab_is_kv` had the same fallback. Every Redis test opens the link first, so the link branch is the only one exercised. If the profile lookup broke (wrong `find`, `map_or_else` default), a closed Redis tab would get the AI panel, Ctrl+P and SQL completion, and no test would fail. Add a test: a Redis profile whose connection is closed, the tab bound to it, then `tab_caps()`, `show_ai_panel` or `pressed_ctrl_p`. The same test can assert that the no-link, no-profile case gives Mssql caps.
2. `src/ui/app/panels.rs:258` (`completion` cap): there is no Redis-tab test that completion gets no objects. `typing_in_the_editor_completes_from_the_objects_of_the_current_database` is the SQL half only. If the cap check were dropped or inverted for Redis, only a Redis link whose `catalog` cache holds objects would show it, and no test builds that. Add a test: a Redis tab, SQL objects seeded under its key, type a table name, assert no popup.
3. `src/ui/app/connection.rs:~118` and `src/ui/app/panels.rs:~212` (`databases` / `catalog` caps in `request_databases` / `request_catalog`): the early-return for Redis has no test. No Redis test asserts that connecting a Redis profile sends no `Command` to a SQL thread, or that no catalog or database ask is queued. If the guard broke, `send_to` would hit a Kv link and drop the command silently. Add a test: after `open_redis`, call `request_databases(7)` and `request_catalog(7, &key)` and assert nothing is asked and `catalog_pending` stays `None`.
4. `src/ui/link.rs:77` (`Link::kind`): the `Backend` to `Kind` mapping has no direct test. Swapping `Sql` and `Kv` would be caught only through the Redis tests above, so it is covered indirectly. A small test pinning `Link::kind()` for a SQL link and a Kv link would fail locally and name the cause. Low priority.

VERDICT: accept

KANBAN-DONE R-11
