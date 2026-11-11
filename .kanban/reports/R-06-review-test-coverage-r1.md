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
KANBAN-DONE R-06
