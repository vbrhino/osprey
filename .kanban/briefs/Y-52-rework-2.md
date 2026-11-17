# Y-52 — Tab bar borrows its owners

You implement card Y-52 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-52-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 3 of `~/Agent/ce/mssql-ui/perf-round.md`: `src/ui/app/panels.rs:666-677`, `src/ui/tabs.rs:389-401, 939-964`.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`src/ui/tabs.rs`, `src/ui/app/panels.rs`, tests, the perf example.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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




