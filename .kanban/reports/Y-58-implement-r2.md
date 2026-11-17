# Y-58 — implement report (round 2)

Round 1 verdicts: architecture accept, code-guidelines accept (nits), test-coverage **rework**.
This round answers the test-coverage findings and the code-guidelines nits. One file changed:
`examples/perf_load.rs` (+156 / −86). No `src/`, no `Cargo.toml` change this round.

## Findings → what I did

| # | finding | change |
|---|---|---|
| 1 | `summarize` (median even/odd, nearest-rank p95, clamp) untested — an off-by-one corrupts every baseline | new test `a_frame_line_reports_the_median_p95_and_max_of_its_sample`: sample 1…20 ms → `n=20, median 10.5, p95 19.0, max 20.0`; n=1 → 3/3/3. Asserted through `frame_line`, the line the report reads, not by calling the private helper (brief: "never test a private helper directly") |
| 2 | `over` only asserted false; values never asserted, so swapped fields or a flipped comparison pass | new test `over_is_the_p95_against_the_budget`: p95 19 ms > 16 → `over`; one 100 ms frame among nineteen 1 ms → `max_ms=100`, `over=false` (proves p95, not max). Values now asserted by the test above; the keys test keeps only the key set |
| 3 | `knobs()` and the `PERF_LINKS` / `PERF_PROFILES` parsing silently fall back on garbage; `PERF_LINKS=0` → divide-by-zero panic in `load_store` | one `positive(name, value)` for `PERF_RUNS`, `PERF_LINKS`, `PERF_TABS`, `PERF_PROFILES`; garbage or zero is a clean error and exit 1. Test `an_env_number_is_a_positive_number_or_absent` (replaces the `parse_runs` test) |
| 4 | `tab_switch` clicked `(frame+1) % TABS` while the store held `PERF_TABS` tabs; `idle_repaints` reported the `LINKS`/`TABS` constants instead of the load it ran with | `% tabs`; `idle_repaints` reports `links`/`tabs` from `knobs()`. Proven live: `PERF_TABS=9 PERF_LINKS=3 PERF_RUNS=20` now runs all five scenarios (before: `tab_switch` failed with "`Query 10` is not on screen") and prints `links=3, tabs=9` |
| 5 | `summary()` untested | left, as the reviewer allowed |
| 6 | nothing ties a `SCENARIOS` name to a `run()` match arm — drift errors only at run time | removed by construction: `Scenario` now carries `frames` and `run: fn(usize) -> Result<Value, Box<dyn Error>>`, so the table is the dispatch; `run()` and its `other => "no runner for scenario"` arm are gone, and `main` calls `(scenario.run)(frames.unwrap_or(scenario.frames))`. Mirrors `perf_frames`' scenario table. No test added — the drift can no longer be written |
| 7 | scenario in-run guards are the only behavioural checks | no change requested |

code-guidelines nits: `fs::OpenOptions` instead of `std::fs::OpenOptions`; `rss_kib` returns
`Ok(rss.trim().parse::<u64>()?)` instead of `.map_err(|error| error.into())`. The two "cold path,
fine" notes (intermediate `Vec` in `summary`, `process::id()` per call) left alone.

Tests now: 6, each naming the bug it catches above it.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Passes: fmt clean, clippy clean over all targets, `2004 passed; 0 failed; 6 ignored` in the lib,
every integration suite green, `6 passed` for the example. No release-only test failed in debug.
Live SQL suite not run: the card changes no query and no `src/` file.

## Live runs (release binary, this worktree's `target/`)

| command | result |
|---|---|
| `./target/release/examples/perf_load` | 2.0 s, 5 JSON lines, none `over` |
| `PERF_ONLY=grid_forms_1m …` | 45 s, `n=29 949`, `last_row=1 000 000`, median 1.48 / p95 1.57 / max 68.1 ms, `rss_growth_kib=787 120` |
| `MSSQL_TEST_PASSWORD=… ES_TEST_PASSWORD=… PERF_ONLY=threads_real_links …` | 11.4 s, loopback only, 1.05 threads/link, 2 threads after close |
| `PERF_TABS=9 PERF_LINKS=3 PERF_RUNS=20 …` | all five scenarios run, lines carry `links=3, tabs=9` |
| `PERF_LINKS=0` / `PERF_RUNS=0` / `PERF_ONLY=nope` | `PERF_LINKS: \`0\` is not a positive number` / same for PERF_RUNS / `PERF_ONLY: unknown scenario \`nope\``, exit 1 |

Default-run baselines for the next round: idle p95 0.48 ms, tab_switch p95 0.81 ms, RSS 8 128 KiB →
19.5 MiB open (240 %) → 20.0 MiB all closed (246 %), startup first frame 3.9 ms, 0 immediate
repaints in 590 idle frames.

## Commits this round (branch `kanban/Y-58`, not pushed)

- `4de29d4` Y-58: perf_load — one scenario table with its runner, validated PERF_ knobs,
  tab_switch and idle_repaints honour PERF_TABS, tests for the reported ranks and over

## Left open

- `.kanban/architecture.md:1093` — the Performance bullet still names only `perf_core` and
  `perf_frames`; the overseer adds `perf_load` and the accepted budgets (out of this card's scope).
- `~/Agent/ce/mssql-ui/perf-round.md` reproduce section still says the default run is "all seven
  scenarios" and calls `rss_open_close` an alone-run; outside the repo, so untouched.
- `grid_forms_1m` still measures the unbounded form cache (+770 MiB here); that is Y-50's fix.

KANBAN-DONE Y-58
