# Review brief R-21 — facet: test-coverage

You review ONE facet of card R-21. You do not fix anything; you do not commit.

## The card
## Story

As a user with a big keyspace, I want the key tree to stay smooth, so that 10 000 keys do not slow down every frame.

## Scope

- `src/ui/key_tree.rs`

## Out of scope

- other trees

## Acceptance criteria

- [ ] `children(..)` is computed when a scan answer is applied (or a filter changes), cached per prefix, not every frame
- [ ] a long list of rows under one node is drawn with `ScrollArea::show_rows` (or an equivalent that lays out only visible rows)
- [ ] all existing key tree tests pass unchanged; a new test proves the cache is refreshed when a new scan answer for the same prefix arrives
- [ ] `key_tree_10k` p95 ≤ 4 ms (baseline 19,6 ms); report before/after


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

# R-21 review — test-coverage, round 2

Ran: fmt, clippy `-D warnings`, `cargo test -q` — green (891 passed).

## Round-1 findings

- Cache not tested (AC1) — fixed: `a_listed_prefix_is_cut_once_until_a_scan_answer_changes_it` counts cuts via the `cfg(test)` counter; would fail if the cache were bypassed. Weak spot: the last assert is `tree.cuts > 2` (not `== 3`), so a bug that recuts more than needed after an answer passes. Not a defect.
- Same-prefix answer — fixed enough: `request` refuses a Ready prefix, so the only same-key replacement is Failed→Loading→Ready, which is never cached. The existing test plus the cut-counter test cover the reachable cases.
- Open folder out of view — fixed: `an_open_folder_out_of_view_keeps_its_children` (asserts children drawn, no folders below).
- Mid-list scroll — fixed: contiguity and "view in the middle" asserts added to the key scroll test.
- `reset()` — fixed by removing the redundant clears (comment explains why); nothing left untested.
- **`.truncate()` / one-row key — NOT fixed.** src/ui/key_tree.rs (show_node, `Key` arm: `KIND_WIDTH`, `name_width`, `allocate_ui_with_layout`) — the constant-row-height guard grew into new layout code, still with no test: no test uses a long key name (grep for `repeat(`/long names finds none; all scroll-test keys are `keyNNN`). Mutation: drop `.truncate()` or the `allocate_ui_with_layout` width cap → every test still passes, while a long key then wraps/widens, row height ≠ measured `row`, and the skipped-rows spacer lands rows wrong. Add: a long list that includes a ~400-char key name (and a key with empty type), scroll to the bottom, assert the last key is reachable and the visible keys stay contiguous (or the long key draws as one row).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
