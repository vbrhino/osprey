# Y-58 — Keep the load scenarios and the memory budget that can be measured

You implement card Y-58 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-58-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 7 and the reproduce section of `~/Agent/ce/mssql-ui/perf-round.md`.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`examples/perf_load.rs`, `Cargo.toml` only if an `[[example]]` entry is needed.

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
# Y-58 review — test-coverage (r1)

Ran: clippy --all-targets -D warnings clean; `cargo test -q --example perf_load` 4/4 pass; default run 1.6 s, 5 JSON lines.

Acceptance criteria vs tests:
- default run < 60 s, one JSON line each: not testable in a unit test; `the_default_run_skips...` pins the selection, manual run confirms. OK.
- `PERF_ONLY=grid_forms_1m` runs the long one: covered by `perf_only_selects_one_scenario_by_name`. OK.
- clippy clean: gate, not a test. OK.

Findings:
1. examples/perf_load.rs:~236 `summarize` (median even/odd, nearest-rank p95, clamp) — no test. Every scenario's median_ms/p95_ms/max_ms/`over` flows through it; an off-by-one in p95 or the even-n median silently corrupts all baselines the next round compares against. Add a test on a known sample (odd n, even n, n=1, n=20 → p95 = 19th value).
2. `a_frame_line_has_the_keys...` asserts only `over == false`; no case with p95 > APP_BUDGET_MS, so a flipped/dropped comparison (`over`) passes. Also all-equal 1 ms timings: values median/p95/max are never asserted, so it would pass with swapped fields. Add an over-budget case and assert the values.
3. `parse_runs` is tested, but `knobs()` (PERF_LINKS/PERF_TABS) and the PERF_LINKS/PERF_PROFILES parsing in `threads_real_links`/`startup` silently fall back to defaults on invalid input ("0", "x") — the same class of bug the PERF_RUNS test guards. PERF_LINKS=0 → `ids[tab % links]` divide-by-zero panic in `load_store`. Untested and unvalidated.
4. `tab_switch` (~line 466) picks `(frame + 1) % TABS` while the store holds `knobs().1` tabs; with PERF_TABS != 50 it clicks a non-existent tab or never reaches the last ones. No test catches it. Likewise `idle_repaints` reports `LINKS`/`TABS` constants instead of the knob values it ran with (JSON mislabels the load). Not covered by the key-set test (it checks keys, not values).
5. `summary()` (stderr row) untested: drops `scenario`, falls back to empty string on a non-object. Low value; fine to leave, noted only because it is pure.
6. `the_default_run_skips...` and `perf_only...` hard-code the full name list, restating `SCENARIOS`; they do guard `in_default_run` flips, so keep, but nothing asserts that every `SCENARIOS` name has a runner in `run()` (a name added to the table but not the match errors only at run time, "no runner for scenario"). A test iterating SCENARIOS and checking `run` dispatch is not trivial (runs scenarios); a cheap alternative is a match-exhaustive check — optional.
7. Each scenario's own in-run guards (tab shown, links answered) are the only behavioural checks for the load scenarios; acceptable for an example, no finding.



