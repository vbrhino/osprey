# Review brief Y-61 — facet: test-coverage

You review ONE facet of card Y-61. You do not fix anything; you do not commit.

## The card
## Story

As a user of a database with thousands of tables, I want to click in the tree and type `paa5` to land on `GBVPAA51`, highlighted, so that I find a table without scrolling or a filter box.

## Scope

- tree-active flag on the left panel (set by a click in it, cleared by a click outside), keys taken only while no TextEdit has focus
- `SpeedSearch { query, hits, at }`: hits from the scope link's loaded `Contents`, current database first, ranked by `palette::rank` with a final tiebreak on name
- the current hit revealed with `Explorer::reveal`, the matched span on `bracket_fill`; next / previous / Esc / Backspace as in the architecture
- overlay at the bottom of the panel: `query  n / m`, or the no-match line; a hint `type to find` in the tooltip of the object filter box

## Out of scope

- Redis, Elasticsearch, Pulsar trees
- fuzzy (subsequence) matching
- merging the connection filter or removing per-link boxes
- loading unexpanded databases

## Acceptance criteria

- [ ] kittest: with `GBVPAA01`, `GBVPAA51`, `GBVPAA52` loaded, a click in the tree then typing `paa5` reveals and lights `GBVPAA51`, and its label highlights `PAA5`
- [ ] kittest: Enter moves to `GBVPAA52`, Enter again wraps to `GBVPAA51`; Shift+Enter goes back; the overlay shows `1 / 2`
- [ ] kittest: `dbo.paa` matches by `schema.name`; a hit in the current database comes before an equal hit in another loaded database
- [ ] kittest: with the editor focused, typing does not start a search; after a click in the grid, typing does not either
- [ ] kittest: Esc ends the search and the overlay; a query without hits shows the no-match line and lights nothing
- [ ] perf: typing a character with 10 000 loaded objects costs one ranking (counter), not one per frame; frame p95 within the tree budget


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

# Y-61 review — test-coverage (r1)

`cargo test -q`: 2060 passed, 0 failed. Findings below are gaps, not failures.

## Findings

1. src/ui/conn_tree.rs:3187 (`enter_walks_the_hits_and_wraps_at_both_ends`) — Shift+Enter does not prove direction. With 2 hits, "back" from 1/2 and "forward" from 1/2 both land on 2/2. If `MOVES` lost the Shift entries or the order were swapped, plain Enter would consume the key (`consume_key` ignores extra Shift) and the test still passes. AC 2 ("Shift+Enter goes back") is unguarded. Fix: a fixture with ≥3 hits; Enter, Enter, Shift+Enter must land on 2/3.

2. src/ui/conn_tree.rs:3289 (`esc_ends_the_search_and_a_query_hitting_nothing_lights_nothing`) — "lights nothing" is only checked after Esc, where `clear_reveal` has already run. The real bug is a query that goes from a hit to no hit (`paa5` then `z`): if `show` or `rank` left the old reveal in place, the old row stays lit. The `zzz` branch checks `drawn.marks.is_empty()` only, not the lit band. Fix: type `paa5`, then `z` without Esc; assert NO_MATCH and `!lit_at(GBVPAA51)`.

3. src/ui/conn_tree.rs:298 `take_keys` — Backspace is untested. Missing cases:
   - Backspace shortens the query and re-ranks.
   - Backspace to empty clears hits, overlay and light.
   - Esc and Backspace with an empty query are not consumed (the keys must stay free for the rest of the app).
   Any of these could break with no failing test. The scope names Backspace explicitly.

4. src/ui/conn_tree.rs:3321 (`one_keystroke_ranks_once…`) — its comment claims "a frame that only moves between hits ranks nothing", but the test sends no Enter, F3 or arrow. A `hit_changed` path that re-ranks would pass. Fix: after the typed frames, send Enter and assert `ranks` is unchanged.

5. Perf AC, "frame p95 within the tree budget" — no test or harness exists. Only the ranking counter is covered. Typing with 10 000 objects also builds a `Hit` (2 `String` clones + span) for every hit (`rank(.., usize::MAX)`), and nothing measures that cost. Add a budget test, or mark the AC explicitly unmet.

6. src/ui/explorer.rs:588 `loaded_objects` — a new pub function with no unit test. Ordering rule: current database first, "the rest in the order the server listed them". `rotate_left` puts the databases before `current` after those following it, so for [A, B, C] with current=B it yields B, C, A, not B, A, C. The existing test uses only 2 databases and cannot see this, so the code and its docstring disagree and no test says which is right. Also untested: unloaded databases skipped, `current` absent or `None`.

7. src/ui/conn_tree.rs:166 / 280 — the fallback to `active` and the scope reset are untested. The scope test sets `active: Some(1)` but clicks a profile row, so the `self.scope.or(active)` path is never exercised without a row click. A click on blank panel space (sets `scope = None`, `tree_active = true`) must fall back to the active tab's connection. Also untested: a scope whose link has no object tree (`Tree::Objects` guard in `speed_scope`).

8. src/ui/explorer.rs:683 — the `type to find` tooltip on the object filter box is in the scope but has no test (hover, then assert the text). Likewise untested: the explorer's own filter box inside the tree, with the panel tree-active, must not start a search. The app test covers only the connection filter box.

9. src/ui/palette.rs:790 (`a_dotted_query_names_the_schema_and_the_name`) — covers only a full `schema.name`. Typing `dbo.` (empty name part; `classify` with an empty query hits every object in the schema as Prefix) and `.paa` are common mid-typing states and are untested. They show whether the span is `None` and the overlay counts are sane.

10. src/ui/app/tests/speed_search.rs:130 (`typing_with_the_editor_focused…`) — a click in the editor also clears `tree_active`, so it cannot tell the `text_edit_focused` guard from the tree-active clearing. It passes even if the guard is deleted. The guard is isolated only by the filter-box test (:177), which is fine; this one is redundant with the grid test (:151), and each only asserts "no overlay". Low value; keep one or make the editor case start tree-active with the editor focused through the keyboard.

## Acceptance coverage

| AC | Covered by | Gap |
|---|---|---|
| click then `paa5` lights `GBVPAA51`, label highlights `PAA5` | conn_tree `typing_in_the_panel_lights…` | none (the app-level test asserts only the overlay and the listed name) |
| Enter → 52, Enter wraps → 51, Shift+Enter back, `1 / 2` | conn_tree `enter_walks…` | direction (1) |
| `dbo.paa` by `schema.name`; current database first | palette unit + conn_tree `the_current_database…` | 6, 9 (the test uses `pay.paa`, fine) |
| editor focused / grid click: no search | app tests | (10) |
| Esc ends; no-match shows the line, lights nothing | conn_tree `esc_ends…` | 2, 3 |
| perf: one ranking per char; p95 | `ranks` counter | p95 missing (5), Enter does not rank (4) |

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
