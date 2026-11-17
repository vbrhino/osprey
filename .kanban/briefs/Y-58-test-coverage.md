# Review brief Y-58 — facet: test-coverage

You review ONE facet of card Y-58. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the load scenarios of the performance round in the repo, so that the next round compares against these numbers.

## Scope

- merge `examples/perf_load.rs` from the Y-48 worktree (`git -C ~/Work/.worktrees/mssql-ui/Y-48 show HEAD:examples/perf_load.rs`); `grid_forms_1m` and `threads_real_links` run only when named in `PERF_ONLY`
- the scenarios print the same JSON line shape as `perf_frames`

## Out of scope

- editing `.kanban/architecture.md` (the overseer adds the budgets the owner accepts)

## Acceptance criteria

- [ ] `cargo run --release --example perf_load` runs the default scenarios in under 60 s and prints one JSON line each
- [ ] `PERF_ONLY=grid_forms_1m` still runs the long one
- [ ] clippy clean for examples


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
