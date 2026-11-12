# Review brief T-02 — facet: test-coverage

You review ONE facet of card T-02. You do not fix anything; you do not commit.

## The card
## Story

As a user with a 20 000-object catalog, I want completion to answer in about a millisecond, so that typing never stutters.

## Scope

- `src/ui/complete.rs`: `object_class` without `format!`, `fold` with an ASCII fast path, early stop at `limit`
- `examples/perf_core.rs`: scenario `complete_20k`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `complete_20k` (20 000 objects × 12 columns, tails `SEL`, `FROM obj`, `o.col`) p95 ≤ 1.5 ms (today ~5–6 ms)
- [ ] existing completion tests pass unchanged
- [ ] no `format!` or `to_lowercase` in the per-object path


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

# T-02 review — test-coverage (r2)

`cargo test -q`: 1229 passed, 0 failed. Re-check of r1 findings:

1. ascii_class edges — fixed (`ascii_and_non_ascii_names_and_filters_match_without_case`: `AB` vs `ab_2`, filter longer than name, non-ASCII names).
2. non-ASCII / fold path — fixed (same test: `Ünder_ab`, `café`, `ÉCOLE`, filter `é`).
3. limit early stop — fixed (`the_limit_counts_label_prefixes_and_earlier_column_prefixes`: label prefix, schema-skip, earlier column prefix). Minor: the `sales.` case asks limit 3 over 2 matches, so it exercises the skip but not the break; not blocking.
4. NOT fixed — examples/perf_core.rs:200 `is_over` still compares the **median** to `budget_ms`; acceptance criterion is p95 ≤ 1.5 ms. A p95 regression with a healthy median passes the gate; the `complete_20k` criterion is unenforced. Fix: gate this scenario (or all) on `p95_ms`.
5. fixed — each tail now asserts its first candidate (`SELECT`, `s0.Obj_0`, `col_0`), so a wrong trigger fails the run.

No new defects from the fixes.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
