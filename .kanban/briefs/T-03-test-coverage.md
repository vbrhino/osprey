# Review brief T-03 — facet: test-coverage

You review ONE facet of card T-03. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want one page with every UAT scenario, its steps and screenshots, so that I review a run in a minute.

## Scope

- `tests/uat/support.rs`: `shot` appends `{scenario, step, file}` to `target/uat/steps.jsonl`; scenario drop writes pass/fail via `std::thread::panicking()`
- new `examples/uat_report.rs` → `target/uat/report.html`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] after a UAT run plus `cargo run --example uat_report` the page lists every scenario with its steps and screenshots in order
- [ ] a failed scenario is marked failed and shows its last screenshot
- [ ] dark page, relative image paths, opens from `file://` with no network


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

# T-03 review — test-coverage (round 2)

Run: `cargo test --example uat_report` 4 pass; `cargo test --test uat` 1 pass (new `relative` test), 11 ignored.

Fixed from round 1:
- passed scenario, several scenarios plus summary count, no-result scenario, zero-step failed scenario: `every_scenario_is_listed_with_its_own_result`, `a_failed_scenario_ends_on_its_last_shot` (exactly one `shot last`).
- dark ground and offline: `the_page_is_dark_offline_and_escaped`.
- bundled test split into four named tests.
- `relative` (relative image paths): `a_screenshot_is_logged_relative_to_the_uat_directory`.
- stale-scenario truncation: `LOG_STARTED` empties the log once per run; the code is correct, but see below.

Still open:
- tests/uat/support.rs:~468 — `Drop for Uat` has no test. The pass/fail write via `!std::thread::panicking()` is the writer half of AC2 ("a failed scenario is marked failed"). Inverting it, or dropping the `passed` line, leaves every test green, because the parser tests use hand-written logs. Also no round-trip test proves the writer's keys (`scenario`, `start`, `step`, `file`, `passed`) match what `parse` reads. The ignored UAT scenarios are the only place a `Uat` is built; a test that builds one inside `catch_unwind` (panicking vs. not) and reads the log would cover both gaps.
- tests/uat/support.rs:~131 — the `LOG_STARTED` truncation has no test; removing it passes all tests. Lower severity, covered only manually.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
