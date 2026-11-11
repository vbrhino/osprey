# Review brief R-06 — facet: test-coverage

You review ONE facet of card R-06. You do not fix anything; you do not commit.

## The card
## Story

As a screen-reader user and as a UI test, I want every icon-only button to have a name, so that it can be found and understood.

## Scope

- `src/ui/theme.rs`: `icon_button`
- every icon-only button in `src/ui` uses it (tabs close, filter chip close, result tab close, pin, settings, star toggles, …)

## Out of scope

- buttons that already show text
- visual changes

## Acceptance criteria

- [ ] `icon_button(ui, icon, name)` shows only the glyph, sets the accessible label to `name` (`Response::widget_info`) and `name` as hover text
- [ ] names: close tab `Close tab`, close result `Close result`, filter chip mark `Remove filter`, pin `Pin result`, settings `Settings`; others: a short verb phrase
- [ ] a test walks the AccessKit tree of the app (egui_kittest harness on `App::with_env` with a tab showing a result set) and finds no `Button` whose label is only private-use characters (U+E000–U+F8FF)
- [ ] `Settings` is found by `get_by_label("Settings")` and opens the settings window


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

# R-06 review — test-coverage, round 1

Ran: the 3 new tests pass (`cargo test --lib -- accessibility icon_button`, private target dir; the shared `~/.cache/mssql-ui-target` served a stale binary without the new tests). A scratch-copy probe shows the glyph walk does reach every icon button of the fixture: Settings, Remove favorite, Close tab, New tab, Remove filter, Close result, Pin result.

Findings:

- src/ui/app/tests/accessibility.rs:62 — `no_button_of_the_window_is_named_only_by_its_glyph` asserts only absence of glyph-only labels, never that the icon buttons exist. If the fixture stops rendering the pinned set, filter chip or starred row (side tab changed, layout change), the test passes vacuously. Assert that the walk finds the expected names (`Close tab`, `Close result`, `Remove filter`, `Pin result`, `Remove favorite`, `Settings`) — this also covers AC2, whose names are tested nowhere now: a typo or rename of any `CLOSE_TAB`/`CLOSE_RESULT`/`REMOVE_FILTER`/`PIN_RESULT` constant changes nothing the tests see.
- src/ui/app/view.rs:233 — the connected-bar gear (second `icon_button(SETTINGS…)` call site) is untested: the fixture is never connected, so only the "Not connected" gear at :173 is in the tree. Reverting this site to a bare glyph button would pass. Medium/low; needs a connected fixture, or a note accepting the gap.
- src/ui/history.rs:131 — the star builds its own button (coloured RichText) rather than `icon_button`; its two names (`Favorite`, `Remove favorite`) and the unstarred state are untested. The fixture has only a favorite row, so the `Favorite` branch is unexercised. Add a non-favorite row and check both names.
- src/ui/app/tests/accessibility.rs:91 — "settings window is on screen" is proved by label `New`; a weak proxy, but `settings_open` assert already carries the criterion. Acceptable; no action required beyond preferring the window title if it has one.
- src/ui/theme.rs:450 — `icon_button` test uses `get_by_label`, which does not check role `Button`; a regression to a non-button role would pass. Minor; assert `.accesskit_node().role()`.

Not a finding: the `+` tab button (`ADD`) is not a private-use glyph, so the walk cannot catch it; its name `New tab` is untested (covered by the names assertion above).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
