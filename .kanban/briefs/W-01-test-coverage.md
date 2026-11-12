# Review brief W-01 — facet: test-coverage

You review ONE facet of card W-01. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want the tiberius patch kept as a small, re-appliable diff and ready to propose upstream, so that we can return to the registry crate one day.

## Scope

- `scripts/tiberius-patch.sh`: `diff` prints the patch against the pristine 0.13.0 (commit `b265dee`), `apply <dir>` applies it to a newer tiberius source tree and reports conflicts
- the PR proposal text (motivation, API, tests) written to `/Users/rhino/Agent/ce/mssql-ui/tiberius-upstream-pr.txt` (outside the repo; nothing is sent)

## Out of scope

- opening the PR (the owner decides)

## Acceptance criteria

- [ ] `scripts/tiberius-patch.sh diff` prints a diff of 5 files (+87/−17 today)
- [ ] `apply` on a fresh copy of the registry 0.13.0 source reproduces `vendor/tiberius` exactly (report the check)
- [ ] the proposal text exists and names the three changes and their tests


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

# W-01 review — test-coverage (r1)

Checked: `scripts/tiberius-patch.sh diff` -> 5 files, +87/-17 (matches AC1). `apply` on a fresh copy of registry 0.13.0 -> clean, `diff -r -x .cargo-ok -x Cargo.lock` vs vendor/tiberius: IDENTICAL (AC2). Proposal exists, names the three changes and their tests; the test names it cites exist in tests/live.rs (AC3).

Findings:

1. scripts/tiberius-patch.sh:43 — `apply` on an already-patched tree is not guarded: `patch` prints "Reversed (or previously applied) patch detected! Assume -R? [y]", defaults to yes non-interactively, REVERSES the patch on all 5 files, then the script prints "applied cleanly" and exits 0. Reproduced (second `apply` on the identical tree). Silent un-patching with a success message; no `--forward`/dry-run check. Real defect in an edge case of the `apply` criterion (it must "report conflicts").
2. scripts/tiberius-patch.sh — no test or self-check at all. Nothing fails if `diff` stops being 5 files/+87/-17, if `apply` stops reproducing vendor/tiberius, or if the pristine lookup breaks (e.g. CARGO_HOME glob, exit 2 path). AC2 was verified by hand only. A small script mode (e.g. `check`: apply onto a copy of pristine and `diff -r` against vendor) or a shell test would make the criterion repeatable.
3. Conflict path untested — the `*.rej` / exit 1 branch was never exercised (no fixture of a drifted tree). The "reports conflicts" half of the scope is unverified.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
