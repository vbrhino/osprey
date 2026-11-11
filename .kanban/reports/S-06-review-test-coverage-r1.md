# S-06 review r1 — test-coverage

Findings:

1. src/db/health.rs:~446 (`the_headline_is_the_most_severe_item_else_the_disk`) — the Bad item (Log) comes before the Warn item (Blocked) in display order, so a "first item at warn or worse" headline also passes. The test's own comment claims it guards that bug; it does not. Put the Warn item first (e.g. blocked=2 plus a Bad disk, since Disk precedes Log, or a Bad blocked is impossible, so use warn-Disk + bad-Log) and assert the Bad one wins.
2. src/db/health.rs `needs()` — pure helper that maps server refusals to `n/a (needs …)` has no unit test. The criterion's "or the permission the error names" is only covered live for VIEW SERVER STATE. Untested: "The SELECT permission was denied…" -> `needs SELECT`, message without " permission" -> `needs access to the database`. A change to the split or the "The " trim would go unnoticed offline.
3. src/db/worker.rs:324-331 — no test for `Command::Health` while not connected (`HealthFailed("not connected")`), nor for a non-permission query error becoming `HealthFailed`. Both are explicit branches of the criterion. Also no test that Health works on a read-only connection ("outside the read-only gate"); a regression routing it through the gate passes every current test.
4. src/db/health.rs `assess` — untested branches that carry the "others still report" guarantee: `volumes` Err (item "Disk" n/a, headline `disk n/a`), empty volume list, `backups` Err, `backups` Ok with `recovery` Err (model None => log backup silently Ok), `full_hours_ago` None ("never"). Only the uptime Err path is tested.
5. src/db/health.rs `the_headline...` — multi-volume case untested: headline must be the least free volume (`reduce(f64::min)`), and volumes sorted by mount. A single-volume fixture cannot catch picking the first/last/most-free volume. Add two volumes.
6. src/db/health.rs log test — boundary 95 untested (only 96): `>` vs `>=` on LOG_BAD_USED goes unnoticed, while the other three thresholds are tested at their edge. Add (95.0, Warn).
7. src/db/health.rs `uptime()`, `ago()`, `free_percent` (total 0 => 100) — pure helpers with branches (d/h/m formats, 48 h switch to days) and no test; display strings reach the user's pill/panel.
8. tests/live.rs `a_figure_the_login_may_not_read…` — asserts only Uptime n/a and Recovery model ok; does not assert that other readable items (Log, Blocked, Disk) report, nor that the permission-denied path for a non-server-state error (e.g. msdb backupset, DENIED 229) names the permission. Weak for a limited login: the criterion is "the others still report".

Criteria coverage: 15 %/8 %/log 96 %/FULL 30 h/2 blocked table tests exist; live master + user DB test exists. Findings 1 and 3 are real defects in test strength; the rest is gaps.

VERDICT: rework

KANBAN-DONE S-06
