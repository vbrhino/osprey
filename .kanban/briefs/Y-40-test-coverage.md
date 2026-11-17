# Review brief Y-40 — facet: test-coverage

You review ONE facet of card Y-40. You do not fix anything; you do not commit.

## The card
## Story

As a user reading a stored value (a Redis field, an ES field, a Pulsar payload), I want it shown in the shape it has, so that I read JSON as a tree, an epoch as a date and binary as hex.

## Scope

- `ui::value_view`: takes bytes or text and draws: JSON (object/array that parses) as a collapsible tree with coloured keys/strings/numbers; a whole number between 1e12 and 4e12 (or 1e9..4e9) with its local date-time weak beside it; non-UTF-8 as a hex dump (offset, 16 bytes, ASCII); else wrapped text
- a size cap: above 1 MiB only the first MiB is parsed/drawn, with a note
- a value pane: right of the grid in Redis key tabs, shows the selected cell through `value_view`, with its kind and size and `Copy`; the pane is foldable and its width is stored in `app_settings`
- the grid shows a detected JSON cell as compact one-line JSON and an epoch cell with its date as weak suffix (RX2)
- formatting runs once per selected cell, never per frame (cache by cell id)

## Out of scope

- ES and Pulsar use it in their own cards (Y-45, Y-35)
- editing values

## Acceptance criteria

- [ ] test: `{"user":7,"since":1763290000000}` classifies as JSON; `since` gets a date suffix; `7` does not
- [ ] test: bytes `00 ff 10` classify as binary and render a hex line `00000000  00 ff 10` with `...` in the ASCII column
- [ ] test: a 3 MiB JSON string parses only its first MiB and says so
- [ ] kittest: selecting the `city` cell of `shop:customer:1` shows `Antwerpen` in the pane with `text · 9 B`
- [ ] perf: drawing a selected 1 MiB JSON value costs no parse per frame (a counter in the test shows one parse over 10 frames)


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

# Y-40 review — test-coverage, round 2

Only commit since r1: dd5981e (value pane reads the row behind the sort order). It adds
`the_pane_reads_the_row_behind_the_order_the_grid_draws_in` and touches `view.rs`.
`src/ui/value_view.rs`, `src/ui/grid.rs`, `src/store/settings.rs` and the other tests in
`src/ui/app/tests/value_pane.rs` are unchanged since r1. The new test is sound and introduces no defect.

## r1 findings still open

1. value_view.rs `a_cell_shown_over_ten_frames_is_read_once` — still builds a >1 MiB document, so the kind is `Text`; the cached JSON tree is not exercised. Unfixed.
2. value_pane.rs `the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves` — still never drags; the store is seeded with 500 and read back as 500. Unfixed.
3. `cut` — no multi-byte-straddle test. Unfixed.
4. `cached` / `Entry::holds` — no same-id/different-bytes test. Unfixed.
5. `Copy` button — untested. Unfixed.
6. "no cell picked" state and no pane on non-key tabs — untested. Unfixed.
7. `document` non-documents (`[oops`, `{`, `"x"`, leading whitespace) — untested. Unfixed.
8-11. (range edges, hex line 2/padding, grid compact-JSON width, settings fallback/clamp) — unchanged; low priority.

Findings 1 and 2 are real defects of the facet (tests that do not test their acceptance criterion).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
