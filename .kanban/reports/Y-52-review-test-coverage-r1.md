# Y-52 review — test-coverage (r1)

Ran: `cargo test -q` passes. fmt/clippy not run.

## Findings

1. src/ui/tabs.rs `Bar::refresh` (tab-staleness check, ~l.431-440) — no test fails if the `bound` comparison is weakened to the length only, or dropped. Only profile-side invalidation is tested (`the_bar_lists_the_folders_of_the_connections_it_is_shown`). The tab-side path is untested: a tab rebound `None → Some(id)` (real path: `connection.rs:266`) with an unchanged tab count, a tab closed and another opened (same count), and a tab opened onto a new folder. A stale `folders`/`unbound` leaves the new folder or `No connection` row missing, so its tab is unreachable. Add a test that draws a frame and mutates `tabs.active().profile_id` (or opens or closes tabs) with no profile change. It should assert the folder row follows on the next frame.
2. src/ui/tabs.rs `Bar::refresh` (`self.count != profiles.len()`) — no test fails if the `count` half of `profiles_are_new` is removed. The one rebuild test bumps `revision` with the same count. Add a case that grows or shrinks the profile list at the same revision, or drop `count` as redundant if `revision` always moves with the list.
3. src/ui/tabs.rs `Bar::refresh` (`folders.sort_by_key` + `dedup_by`) — the folder order and the dedup are covered only by the unedited Y-22 tests. The Y-22 tests are exempt from change, but nothing here pins "several tabs of one folder give one row" or the sort order against the new index-based path. Add one test: tabs on PROFILE+OTHER (both folder A) and THIRD (B), with a folderless tab, asserting the exact folder row order once.
4. examples/perf_load.rs `idle_tab_bar` (~l.632) — the acceptance criterion "p95 ≤ 1 ms at 50 tabs / 1 000 profiles" is only reported (`over` flag in the JSON). No test or assert fails on it. The `mod tests` there only pin the scenario list and the `frame_line` shape. This matches the existing perf style, so it is acceptable. It still means a regression to a per-frame scan is caught only by a human or CI reading `over`. No other test checks that the bar does not rebuild on an idle frame. Add a cheap deterministic guard: a unit test that `Bar::refresh` leaves `by_id`/`folders` untouched on an unchanged second call, for example by emptying `by_id` after the first frame and asserting it is still empty after an idle frame.

## Judged as sound

- `a_tab_bound_to_a_connection_the_app_no_longer_has_...` catches an `unbound` check that ignores ids missing from `by_id`.
- `the_bar_lists_the_folders_of_the_connections_it_is_shown` catches a `revision` that is ignored.

VERDICT: rework

KANBAN-DONE Y-52
