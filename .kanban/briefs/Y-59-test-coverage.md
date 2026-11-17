# Review brief Y-59 — facet: test-coverage

You review ONE facet of card Y-59. You do not fix anything; you do not commit.

## The card
## Story

As a user who scrolls a big result, I want memory to stay flat and frames smooth, so that scrolling a million rows does not leave 400 MiB and 65 ms hitches behind.

## Scope

- grid cells stop registering one focusable widget id per (row, col): cell interaction ids are derived from the cell's place on screen (visible row slot, column), or the body takes one click/drag response and hit-tests rows and columns itself; selection, drag-select, double-click, context menu and hover keep working
- the same check on the other virtualised lists (`explorer`, `key_tree`, `topic_tree`, `index_tree`): a row that scrolls out must not leave a focus id behind; fix those that do with the same pattern

## Out of scope

- patching or upgrading egui; the accesskit tree of the test harness

## Acceptance criteria

- [ ] perf: `PERF_ONLY=grid_forms_1m cargo run --release --example perf_load` — RSS growth < 32 MiB (the run reports it), p95 ≤ 4 ms, no frame over 16 ms; put the before/after numbers in the report
- [ ] test: after drawing 10 different screens of a 1 000 000-row grid, egui's focus-interested id count does not grow past the first screen's (measure through `ctx.memory(|m| ...)` or by counting distinct ids the grid hands to `interact`)
- [ ] the grid tests for click, shift-click, drag selection, double-click to the cell view, right-click menu and Ctrl+C pass unedited
- [ ] a tree of 10 000 rows scrolled to the end and back keeps a bounded id count (one test per list that needed the change)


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

# Y-59 review: test-coverage, r1

Ran `cargo test -q`: 2036 passed, 0 failed. No existing test edited (no removed assert/test lines in the diff).

Findings:

- src/ui/key_tree.rs (test `scrolling_a_long_key_list_asks_egui_for_no_new_focus_ids`) — the 10 000 keys are `key0000`..: no colon, so all are leaves. The changed code (folder header named by slot via `CollapsingState` + `make_persistent_id(("keys", slot))`) is never drawn in the id-bound test. A regression back to a prefix-named folder header would pass. Use keys like `a{n}:x`, so 10 000 folders scroll past.
- src/ui/grid.rs (test `scrolling_a_million_rows_...`) — one column, no `leading`/row-number path in view of the assertion `first.len() > 20`; the row-number `interact` (`place.with(("row", slot))`) and the multi-column `("cell", slot, at)` are not separately guarded. A bug that keys the row-number target by `display` passes only if the first-screen count already exceeds 20 from cells. Add a second column and assert ids per frame stay constant (`ids.len()` per frame, not just the union).
- src/ui/grid.rs — no test that the slot-derived ids stay correct after scrolling: click on slot k after scroll selects row `display`, not the row first drawn in that slot (stale-id risk: interaction state like drag/press carried across a scroll into a re-used id). Existing click/drag tests run on unscrolled screens only.
- Acceptance "perf numbers before/after in the report": not a test; not verifiable here (`perf_load` run not done by this facet). `grid_forms_1m_warm` is a new scenario with no assertion in `cargo test`; thresholds (RSS < 32 MiB, p95 ≤ 4 ms) are enforced by nobody.
- src/ui/mod.rs `focus_ids` — helper counts nodes supporting `Action::Focus` from accesskit. Relies on `ctx.enable_accesskit()` in every caller; a caller that forgets gets an empty set and `first.len() > N` catches it. OK, no finding.

Per-list: explorer, index_tree, topic_tree tests have an id-bound test plus a floor on `first.len()`; adequate (topic/index use flat items — same caveat for any nested/folder rows they changed).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
