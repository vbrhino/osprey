# Review brief P-23 — facet: test-coverage

You review ONE facet of card P-23. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want several editor tabs, each keeping its own results, and to pin a result set so the next run does not replace it, so that I compare and switch without re-running.

## Scope

- `src/ui/tabs.rs`: `Tab`, `Tabs`, tests

## Out of scope

- wiring (P-24)

## Acceptance criteria

- [ ] `new(saved)` restores titles and SQL, at least one tab (`Query 1`)
- [ ] `add` appends `Query N` (lowest free N) and selects it; `close` of the last tab leaves one empty tab; closing the running tab keeps `running` pointing at nothing (its results are dropped)
- [ ] `start(query_id)` marks the active tab running and clears its sets and plans (not its pinned sets); `running(id)` returns that tab only for the current id; `finish` clears `running`
- [ ] `pin(i)` copies set `i` of the active tab into `pinned` titled `Result i — HH:MM`; pinned sets survive later runs
- [ ] `saved()` returns title + editor text per tab in order
- [ ] the tab strip: click selects, `×` closes, `+` adds, double-click renames inline; the running tab shows a spinner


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

# P-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` = `src/ui/tabs.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (19 tab tests) all green.

Each finding was checked as a mutation against the current tests: the mutation still passes.

## Findings

- `src/ui/tabs.rs:94` — no test closes the only tab **while it runs**. Mutation: delete `self.running = None;`, and the suite still passes. Then `running(id)` hands the fresh empty `Query 1` the closed query's rows. This is where two AC items meet ("close of the last tab leaves one empty tab" and "closing the running tab keeps `running` pointing at nothing"). `closing_the_only_tab_leaves_one_empty_tab` never calls `start`, and `closing_the_running_tab_leaves_no_query_running` uses two tabs. Fix: a test that calls `start(7)` on one tab, then `close(0)`, then asserts `running(7).is_none()`.
- `src/ui/tabs.rs:101` — no test closes the active tab when it is the right-most one. Mutation: drop `.min(self.tabs.len() - 1)`, and every test passes. In the app, `active()` then panics with index out of bounds the first time the user closes the last tab in the strip, which is the most common close. Closing the active tab in the middle (active should move to the next tab) is also untested. Fix: with three tabs, `select(2)`, `close(2)`, assert that the active tab is `Query 2`. Also `select(1)`, `close(1)`, assert that the active tab is the former `Query 3`.
- `src/ui/tabs.rs:102-106` — no test closes a tab to the **right** of the running tab, so the `running => running` arm is never checked. A rewrite that decrements on any index other than the running one passes every test and sends rows to the wrong tab. Fix: start in tab 0, `close(1)`, and assert that `running(id)` is still tab 0.
- `src/ui/tabs.rs:448` (`pin_copies_the_set_titled_by_number_and_minute`) — the test uses one set and index 0. So `sets.first()` in place of `sets.get(set_index)`, or a hard-coded `"Result 0"`, both pass. The AC is "`pin(i)` copies set `i`". Fix: push two sets, call `pin(1)`, and assert the label `Result 1` and the second set's cell.
- `src/ui/tabs.rs:460` — `clock.len() == 5` only checks the length, not `HH:MM`. `%M:%S`, for example, passes. Fix: check that the clock parses as `NaiveTime::parse_from_str(clock, "%H:%M")`, or compare it with `Local::now().format("%H:%M")` and allow for a minute rollover.
- `src/ui/tabs.rs:332-333` — the second half of `new_starts_with_one_empty_query_tab` (`set_text` and then `saved`) does not test `new`. It repeats `saved_returns_every_tab_in_order_with_its_own_text` and catches no extra bug. Drop it.
- `src/ui/tabs.rs:235-243` — the rename commit logic (trim the title, ignore an empty one) is pure, but it sits inside `show_bar`, so it cannot be tested. Today it is exempt as drawing code. Moving it into a `rename(index, title)` method would make the AC's "double-click renames inline" testable for empty and whitespace titles. This one is not blocking.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
