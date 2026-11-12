# Review brief F-06 — facet: test-coverage

You review ONE facet of card F-06. You do not fix anything; you do not commit.

## The card
## Story

As a DBA watching activity or waits, I want a tab to refresh itself and show what changed, so that I see trends without re-running.

## Scope

- result tab: refresh every 10 / 30 / 60 s, stop button, changed cells highlighted one cycle
- `delta-key` scripts: `Compare with previous run` turns numeric columns into differences and per-second rates

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] minimum 10 s; a hidden tab sends nothing; a failed run stops the loop and shows the error (tested with a fake clock)
- [ ] a read-only profile refreshes only gate-approved scripts
- [ ] waits with two snapshots 30 s apart give non-negative deltas (tested on data, live check optional)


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

# F-06 review — test-coverage (r1)

`cargo test -q` passes. Findings:

1. src/ui/app/tests/refresh.rs (whole file) — no test for "changed cells highlighted one cycle". `Refresh::take_in` computing `changed` and `send_refresh` clearing it are never asserted. Breaking either (never populated, never cleared, stale across cycles) passes. Also `Refresh.changed` is read only for the "N changed" count in `show_refresh_menu`; no grid code consumes it (grep: no other reader). The highlight itself is therefore missing or untestable; the pure part (`take_in` → `changed`, cleared on next send) needs a test.
2. src/ui/app/tests/refresh.rs:~118 — read-only criterion has only the negative case (`UPDATE` refused). A bug that stops every refresh on a read-only profile (e.g. `unasked` always false) passes. Add: read-only profile + a SELECT script → run is sent. Also missing: script that passes `check_read_only` but whose gate asks (Production confirm) → stops with `REFRESH_NEEDS_THE_GATE`.
3. src/ui/app/refresh.rs `send_refresh` — `REFRESH_CONNECTION_CLOSED` branch, the `busy` retry branch (confirm open / session running → nothing sent, refresh kept) and `Status::Running` → nothing sent are untested. A bug sending a second run while one is in flight would pass.
4. src/ui/app/run.rs `start_run(refresh=true)` — contract "leaves query log, results area and override untouched" untested. A regression that records every refresh in history or consumes the write override passes.
5. Stop — no test that stopping (`refreshes.remove`) ends the loop; the stop path lives inside `show_refresh_menu` (UI), so extract/test a `stop_refresh`-style helper or assert via `refresh_step` after removal. Acceptance names "stop button".
6. src/model/delta.rs — `Delta::Fraction` path (float inputs, float counter reset, `trimmed` rounding), mixed int/float cells, and `i64` overflow in `checked_sub` have no test. Non-negativity for float columns (the "non-negative deltas" criterion) is only proven for integers.
7. src/model/delta.rs `text_columns_pass_through_and_null_numbers_stay_null` — name and comment claim a NULL numeric cell stays NULL, but no assertion covers that (`delta`/`per s` = None when `now` is NULL). Either test it or fix the claim; the first half only checks `compare` returns None.
8. src/model/delta.rs `changed_cells` — no test for identical sets (empty result), differing columns (returns empty), or a key column not in the sets (positional fallback). Only the happy/moved-row case is covered.
9. src/ui/app/tests/refresh.rs:~96 `a_hidden_tab_...` — covers an inactive tab only; the "tab closed loses its refresh" `retain` is untested.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
