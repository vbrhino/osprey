# Review brief F-08 — facet: test-coverage

You review ONE facet of card F-08. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want warnings and bad estimates marked on the plan, so that the cause of a slow query stands out.

## Scope

- warnings `PlanAffectingConvert`, `SpillToTempDb`, `NoJoinPredicate`, `ColumnsWithNoStatistics`, `MemoryGrantWarning` per operator; skew `RunTimeInformation @ActualRows` vs `@EstimateRows` ≥ 10× on actual plans

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a fixture plan for `WHERE varchar_col = N'x'` shows the conversion warning; a list panel names each warning and selects its operator on click
- [ ] skew is flagged only on actual plans
- [ ] live: an actual plan on 14330 with an implicit conversion shows the badge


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

# F-08 review — test-coverage (r1)

Ran `cargo test -q`: green.

## Findings

1. src/ui/plan_view.rs:239-262 (`skew`, `skew_text`) — no test reaches the arithmetic or the wording. The only skew test (`skew_is_flagged_on_actual_plans_only`) uses one case, actual > estimate, 10 → 1000, and checks the text "estimate off 100×". Never exercised:
   - the overestimate branch (actual < estimate, e.g. est 1000 / actual 10). Swapping `high`/`low`, or dropping the `actual > estimated` test, would print "off 0×" or "off 1×" and no test fails.
   - the zero side (est 0 / actual 5 gives "estimate off, one side is zero rows"). Replacing `INFINITY` with a finite value, or a divide-by-zero, goes unnoticed.
   - rounding (`{:.0}`) of a non-integer factor.
   Add a pure unit test on `skew`/`skew_text` for the underestimate, overestimate and zero cases.

2. src/ui/plan_view.rs:49-78 vs `show_node` — the click test only uses two flat roots without children. `findings()` and `show_node` each number operators depth-first with their own counter, and the test never checks that the two agree for a nested tree or several roots. A divergence (e.g. one counting children before the parent, or a collapsed header skipping the increment) would select the wrong operator, and no test would catch it. Add a test: a warning on a grandchild, click its entry, assert that exact operator is highlighted and its parent and sibling are not.

3. src/model/plan.rs:732 — the plan-level warning test covers one case. Untested:
   - a root that already has its own operator warnings. `extend` must keep them, and a regression to `=` assignment passes today.
   - two statements in one batch, each getting its own plan-level warnings on its own first root.
   - the other plan-level names from the card (`MemoryGrantWarning`, `ColumnsWithNoStatistics`), though the parsing is generic.
   A statement with a `QueryPlan` warning but no `RelOp` silently drops the warning. This is untested and undocumented.

4. src/ui/plan_view.rs:515 (existing test, now load-bearing) — the card says skew is flagged at "≥ 10×", but `rows_are_off` is strict (`>`) and `rows_are_red_only_past_ten_times_the_estimate` pins exactly 10× as NOT flagged. The new skew flag inherits that. No skew-specific boundary test exists, and the card/test conflict is not recorded. Either pin the boundary for the flag/list explicitly or have the overseer confirm that strict is intended.

5. src/ui/plan_view.rs (`skew_is_flagged_on_actual_plans_only`) — the "once in list, once on operator" count of 2 is satisfied by any two runs containing the string. It does not tell the list entry from the operator-line suffix. Low value; assert the list text `"{WARNING} estimate off 100× — Index Seek"` explicitly.

6. tests/live.rs:1830 — the live test asserts that the parser output carries `PlanAffectingConvert`. It does not exercise the view, which is acceptable under the `show*` exemption. It also passes whether the warning sits on the operator or is lifted from plan level, so it does not guard the lift by itself. Fine, no action.

## Covered
- Fixture for `varchar_col = N'x'` is listed with the warning and operator name.
- Click selects the named operator and not the other (flat case).
- Skew is absent on estimated plans.
- Plan-level warnings go on the first root only.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
