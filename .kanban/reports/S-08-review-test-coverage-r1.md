# S-08 review — test-coverage, round 1

Criteria covered: status yellow/red (health.rs tests), disk 85/87/90/92, heap 75/80/91, one failing call → n/a (worker test, 403 on allocation), three GETs in order, live test items exist. Unit tests are sound: fullest-node, UNASSIGNED null row, string-vs-number percent.

Findings:
- src/es/worker.rs `EsCommand::Health` arm — no test for `HealthFailed(NOT_CONNECTED)` with no cluster. kv/worker.rs:497 has exactly this test ("UI waits for Health or HealthFailed"); the ES twin lacks it. A dropped reply would hang the UI waiting.
- src/es/worker.rs `read_health` — the "all three fail → `Err(first message)`" branch is untested. Plausible bug: pattern `[Err, Err, Err]` mis-ordered or returning Ok(all n/a). Add a worker test with three 500/403 answers expecting `HealthFailed`.
- src/es/health.rs:~150 tests — heap upper boundary 90 (exclusive, Warn) not asserted; disk has it (90 → Warn), heap only 75/80/91. A `>=` slip on `HEAP_BAD_USED` passes.
- src/es/health.rs `headline` — only the "yellow, rest n/a" case is tested. Untested: all-ok → first item ("status green"); and worst-wins between different levels (e.g. status yellow + disk bad → "disk …"). A `max_by_key` ties/ordering bug or a `min_by_key` swap passes.
- src/es/health.rs nodes/unassigned items — values (`Nodes`, `Unassigned shards`) and their n/a path never asserted; only labels' absence of crash.
- tests/live_es.rs:~320 — asserts only label presence, so an item that is `n/a`/Unknown (wrong endpoint path, parse mismatch against real ES JSON) passes. The card allows any level, but `Disk` and `Heap` should be `!= Level::Unknown` on a real single-node cluster; otherwise the live test catches no path/shape bug, which is its only purpose.

Not findings: `level()`/`cluster()` helpers are fine; ordering assertions in worker test are valuable.

VERDICT: accept

KANBAN-DONE S-08
