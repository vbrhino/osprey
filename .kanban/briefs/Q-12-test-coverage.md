# Review brief Q-12 — facet: test-coverage

You review ONE facet of card Q-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a click on a table or view name to open its rows, and the arrow to show its columns, so that the most common action is one click.

## Scope

- `src/ui/explorer.rs`: `ExplorerAction::OpenTable`, table/view rows
- elsewhere only the compile fix the signature change forces (callers, struct literals, test helpers)

## Out of scope

- what the app does with it (Q-24)

## Acceptance criteria

- [ ] a table or view row is an arrow (toggles the columns, lazy-loaded as now) plus a clickable name; a click on the name returns `OpenTable { database, schema, name }` and does not toggle
- [ ] the context menu keeps Select top 1000, Copy name, Favorite, Script definition
- [ ] an explorer test drives a click on a table name and finds exactly one `OpenTable` with the right parts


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

# Q-12 review — test-coverage (r1)

fmt, clippy -D warnings, cargo test: all green (685 passed).

Findings:

- src/ui/explorer.rs:~1060 — `a_click_on_a_table_name_asks_to_open_it` covers only the tree row. The `show_row` path (favorites branch, explorer.rs:336) also returns `OpenTable` and has no test. If its `response.clicked()` push is dropped or its sense changed, nothing fails. Criterion 1 says "a table or view row"; favorites rows are rows. Why it matters: second, separate click site with its own code.
- src/ui/explorer.rs:~1060 — no test with a view. The match arm is shared (`Table | View`), but the test fixture answers `Objects` with items for `ObjectKind::Table` only. A split of the arm would go unnoticed. Low risk; cheap to extend (answer a `Views` item, click it).
- src/ui/explorer.rs:~1060 — criterion 2 (context menu keeps Select top 1000, Copy name, Favorite, Script definition) has no test. The menu was moved from `response.context_menu` to `header.response.container_context_menu` on the new header; a secondary click on the name or row could silently stop opening the menu. `object_menu` is drawing code (exempt), but the attachment point is the behaviour that changed. A secondary-click frame asserting the four labels are painted would catch it.
- src/ui/explorer.rs:~1060 — name click "does not toggle" is asserted only indirectly (no `Send` action). It would not catch a toggle when the columns are already loaded (cached; no `Send` is emitted then). Assert the body is not drawn after the click (e.g. `OrderId` not in `drawn.texts()`).
- src/ui/app/panels.rs:70 — new `ExplorerAction::OpenTable` handler (puts `select_top_sql` in the editor) has no test. It is new app behavior, not only a compile fix. Check whether panels.rs has a test harness for explorer actions; if so, one test: `OpenTable` sets the active editor text to the SELECT.
- Removed behaviour: double click on a table name used to push `InsertSql`; now gone. No test pins its removal (a leftover double-click handler would double-fire with the click). Minor.

Not findings: `a_click_on_the_arrow_asks_for_the_columns` is a useful counterpart (catches name swallowing the arrow). Helpers (`frame`, `answer`, `click_at`, `ctx_without_animation`) are test scaffolding, fine.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
