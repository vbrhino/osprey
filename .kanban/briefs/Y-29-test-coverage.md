# Review brief Y-29 — facet: test-coverage

You review ONE facet of card Y-29. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a Preferences menu next to File with the tree options and the text size, so that I set up Osprey my way in one place and keep it across restarts.

## Scope

- menu `Preferences` right of `File`: `Tree` ▸ `Grouped view` / `Filtered view` (Y-25 setting), `Sticky path`, `Row counts`, `Recent` (checkboxes); `Text size` ▸ `Compact` / `Normal` / `Big`; separator; `All settings…` opens the existing Settings window
- every choice applies at once and is saved in `app_settings`

## Out of scope

- a separate preferences window
- themes/colours

## Acceptance criteria

- [ ] store test: each preference round-trips; missing values read the defaults (grouped, sticky on, row counts on, recent on, normal)
- [ ] kittest: `Preferences` ▸ `Tree` ▸ `Filtered view` switches every tree, the same as the context menu (one setting, both places show it checked)
- [ ] kittest: `Row counts` off → no count text at table rows; `Recent` off → no `Recent` branch; `Sticky path` off → no bar
- [ ] kittest: `Text size` ▸ `Big` makes the body and monospace text larger and `Compact` smaller and tighter (item spacing and indent), and tree rows still line up with the virtualisation (a long list scrolls to its last row)
- [ ] app test: a restart (new App on the same store) comes up with the saved choices
- [ ] `All settings…` opens the same window the gear button opens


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

# Y-29 review — test-coverage (r1)

`cargo test -q` passes. Findings:

1. src/ui/app/tests/preferences.rs — no test switches `Sticky path` off through the Preferences menu. AC 3 names three switches; only Row counts and Recent are driven via the menu. The sticky-off test (src/ui/conn_tree.rs `switching_off_the_pinned_path_leaves_no_strip_over_the_list`) passes `sticky_path: false` straight into the tree. A broken menu-to-tree wiring (view.rs `sticky_path: preferences.sticky_path`, or the checkbox writing another field) goes unnoticed, and the pinned bar would stay on after the user switched it off.
2. src/ui/app/tests/preferences.rs — the restart test saves only Tree view and Text size. `sticky_path`, `row_counts` and `recent` are `true` both before and after, so equal-to-default passes even if `save_preferences` never persists them from the app. The store round-trip covers the store only, not the app's save path. Switch at least one flag off before the restart (e.g. Row counts) and assert it comes back off.
3. src/ui/app/tests/preferences.rs — the Preferences menu's own checked state is never asserted. Only the `View options` marks are checked. AC 2 says "both places show it checked"; nothing would fail if the menu showed `Grouped view` checked after choosing Filtered, or checkbox/radio states ignored the saved values (e.g. after a restart).
4. src/ui/app/tests/preferences.rs `the_text_size_menu…` — AC 4 asks for "Big makes body and monospace larger". Only a hard-coded tuple is checked: Normal is never asserted through the menu, so a Big-to-Normal return and the default look at startup have no app-level check. The values are also duplicated from `apply_size` and its unit test (`theme.rs`), so this test mostly restates the implementation. Assert relative ordering (Compact < Normal < Big) and a Big→Normal round trip.
5. src/ui/conn_tree.rs `a_long_list_reaches_its_last_row_under_every_text_preset` — the size is applied after `long_panel` has drawn its first frame; `scroll_down` redraws, so it probably works. But with 500 uniform rows it only proves the end is reachable, not that row height and virtualisation agree: a row-height mismatch of a few px still reaches the last row. Weak against the bug named in its own comment ("a gap under them"). Assert the last row sits at the panel bottom, with no gap.
6. src/ui/app/tests/preferences.rs `all_settings_in_the_menu_opens_the_settings_window` — AC 6 says "same window as the gear". The test only checks that a window titled "Settings" appears, and defers the gear to another suite. Add the gear click in the same test and compare, or drop the claim.
7. src/ui/app/tests/preferences.rs `under()` / `choose(…, TREE, ROW_COUNTS)` — the Recent switch is found by pixel pitch (`y(ROW_COUNTS) - y(STICKY_PATH)`) because the label collides with the tree's branch name. The test breaks on a layout change (a new entry between rows) and could click the wrong entry (e.g. `Recent` vs another row) without failing loudly. Weak but it does assert the effect.

Not findings: store defaults and round-trip, unknown-value fallback, shared `tree_view` key, and TreeView switching are well covered.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
