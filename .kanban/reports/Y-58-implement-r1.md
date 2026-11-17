# Y-58 — implement report (round 1)

## Files changed

| file | change |
|---|---|
| `examples/perf_load.rs` | new (1 032 lines): the Y-48 load/memory suite, merged and adapted |
| `Cargo.toml` | `[[example]] name = "perf_load" test = true` so its tests reach `cargo test` |

Merged with `git -C ~/Work/.worktrees/mssql-ui/Y-48 show HEAD:examples/perf_load.rs`, then:

- `Scenario { name, in_default_run }` + `const SCENARIOS: [Scenario; 7]` and `selected(only)`:
  `grid_forms_1m` (36 s of frames) and `threads_real_links` (needs the scratch servers) run only
  when `PERF_ONLY` names them; a `PERF_ONLY` name that matches nothing is an error, not a silent
  fall-through to the default set.
- `rss_open_close` moved to the front of the run order: its baseline is this process's own RSS, so
  in the old order the two frame scenarios before it were counted as load (`open_percent_of_start`
  read 100 instead of 240). First in line, the default run now reproduces the report's numbers.
- `frame_line(name, links, tabs, timings)`: the two frame scenarios built the same JSON object
  inline; now they share one builder, so their keys cannot drift from `perf_frames`.
- `parse_runs`: `PERF_RUNS=0` passed the "positive number" check and then underflowed in
  `summarize` (`timings.len() - 1` on an empty sample).
- 4 tests, one plausible bug each: default set excludes the long/server scenarios; `PERF_ONLY`
  selects by exact name and refuses a typo; `PERF_RUNS` is positive or absent; a frame line carries
  the keys the report reads (`scenario, links, tabs, n, median_ms, p95_ms, max_ms, budget_ms, over`).

No `src/` file touched; row heights, `show_rows` and the architecture's object-tree signatures are
untouched.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Passes: fmt clean, clippy clean over all targets (examples included), `2004 passed; 0 failed;
6 ignored` in the lib plus every integration suite and the 4 example tests. No release-only test
failed in debug. The live SQL suite was not run: the card changes no query and no `src/` file.

## Live runs (release, this worktree's `target/`)

| command | result |
|---|---|
| `cargo run --release --example perf_load` | 4 s wall, 5 JSON lines, none `over` |
| `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load` | 36.6 s, reached row 1 000 000, `+873 696 KiB`, p95 1.26 ms, max 51.4 ms |
| `MSSQL_TEST_PASSWORD=… ES_TEST_PASSWORD=… PERF_ONLY=threads_real_links cargo run --release --example perf_load` | 11.7 s, loopback only, 1.05 threads/link, 2 threads left after close |

Default-run numbers, for the next round to compare against:

| scenario | numbers |
|---|---|
| rss_open_close (20 links, 50 tabs) | start 8 128 KiB → open 19 504 (240 %) → all closed 20 000 (246 %); threads 1 → 1 → 1 |
| idle_20_links_50_tabs | median 0.28 / p95 0.48 / max 0.72 ms (budget 16) |
| tab_switch_50_tabs | median 0.81 / p95 0.86 / max 0.93 ms |
| startup_1k_100k | store open 0.31 ms, app build 22.6 ms, first frame 3.9 ms, idle p95 3.79 ms |
| idle_repaints | 1 frame to idle, 0 immediate repaints in 590, 1 app site (`src/ui/app/health.rs:21`), 0.26 ms/frame |

## Commits (branch `kanban/Y-58`, not pushed)

- `5537a95` Y-58: merge perf_load — default run skips grid_forms_1m and threads_real_links
- `3b6acb2` Y-58: perf_load — PERF_RUNS must be a positive number
- `f763693` Y-58: perf_load — run the memory scenario first, its baseline is the fresh process

## Left open

- `.kanban/architecture.md` `## Performance rules`: the budgets stay with the overseer (out of scope
  for this card); the measured values above are what they can accept.
- `~/Agent/ce/mssql-ui/perf-round.md` reproduce section still says the default run is "all seven
  scenarios" and calls `rss_open_close` an alone-run; both are now five-by-default with the memory
  scenario first. That report lives outside the repo, so I did not edit it.
- `grid_forms_1m` still reports the unbounded form cache (+853 MiB here, worse than the report's
  +456 MiB); that is Y-50's fix, the scenario only measures it.

KANBAN-DONE Y-58
