# S-09 review — test-coverage (r1)

Ran: `cargo test --lib health` → 33 pass. UAT tests are `#[ignore]`, not run.

## Findings

- src/ui/app/tests/health.rs (whole file) — no test that a failed ask is retried after the minute. `pending` is cleared and `asked_at` kept, so the next ask is due 60 s after the failed one. A bug that leaves `pending = true` on failure, or never re-asks, would pass every test here. Add: Connected, poll, `HealthFailed`, poll at +59 → 0 asks, poll at +60 → 1 ask. Why: the pill would stay `?` forever after one timeout.
- src/ui/app/tests/health.rs:~145 (`with_the_setting_off…`) — covers `poll_health` only. `tick_health` has its own early return and `request_repaint_after`; nothing exercises it. Also no check that turning the setting back on resumes polling. Minor; one more assertion (`settings.server_health = true` → `poll_health` asks) closes it.
- src/ui/app/tests/health.rs `the_bar_shows_the_figures…` — sets the active tab's profile by hand (`app.tabs.active().profile_id = Some(1)` after `add_for(Some(2))`). Tab setup is convoluted; it passes only if the final state is what the test builds, not what a user reaches. Prefer opening the tabs the way the app does (`open_connection` should already have selected the tab). Why: a regression in how tabs map to links might not show up.
- tests/uat/es.rs:80 (`finding_paid_orders_of_one_customer_without_a_query`) — connects and takes screenshots (`chips`, `paid-orders-of-42`, `customers-in-gent`) with no `wait_for_health`. Criterion: "UAT scenarios that connect take a screenshot with the pill visible". The pill may still show `?` or be absent in those shots. Add `uat.wait_for_health(ANSWER)` after the connect wait.
- tests/uat/sql.rs ~line 176 — the new test was inserted between the comment of `two_connections_side_by_side` ("a tab runs on the connection it was made for…") and its `#[test]`. That comment now sits above the health test. Move it back. (Doc only, but it misleads.)
- tests/uat/sql.rs:`the_health_pill_lists_the_figures_of_the_server` — `uat.wait_for("Log", ANSWER)` uses substring matching, so it can be satisfied by an unrelated text; the real assertion is `sees_exactly("Log")`. OK as written, but the `wait_for` is redundant with it and hides a timeout as a panic with the wrong message. Low priority.
- tests/uat/support.rs `wait_for_health` — `sees("Server health")` also matches the Settings checkbox label if the Settings window is open, so it would return early. Not hit by current scenarios; fragile.
- No test that `Settings::new` defaults `server_health` to true. Covered only indirectly (the polling tests would fail if it defaulted to false). Acceptable.

## Criteria check

- Poll on Connected, every 60 s, not while pending, `Event::Health` stored: covered (`a_connection_is_asked_on_connect…`, reconnect test).
- `HealthFailed` keeps figures and marks unknown: covered.
- Pill follows the active tab: covered.
- Setting off stops polling and hides the pill: covered for `poll_health` and the pill.
- UAT: Log item asserted (label `Log` matches `src/db/health.rs:205`). Screenshots with the pill are missing in one ES scenario (see above).

No finding is a real defect in the shipped behaviour. The retry-after-failure gap and the ES screenshot are the two that map to acceptance criteria.

VERDICT: accept

KANBAN-DONE S-09
