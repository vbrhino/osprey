# Q-06 review — test-coverage (r1)

Ran `cargo test -q`: 668 passed, 0 failed.

Findings:

- src/ui/app/tests/connection.rs:~320 (`the_bar_names_the_connected_profile_and_its_read_only_state`) — the pill's colour is never asserted. Only the text "acc" is checked, so `theme::pill(ui, label, wrong_color)`, or the plain `panel_fill`, would still pass. AC1 says `pill(environment label, profile_color)`. A custom `profile.color` taking precedence over the environment colour is also untested on the bar. Why it matters: the colour is the whole point of the pill. Assert on `colored()` or `rects()` that the pill carries `profile_color`.
- src/ui/app/view.rs:180 / tests — the confirm-writes toggle on the bar has no test. Not its presence (only drawn when a database is known), not its label ("Confirm writes: on/off"), and not that a click calls `toggle_confirm_writes`. `catalog.rs:656` covers the tree's toggle, not the bar's. Dropping the toggle or inverting `writes_confirmed` would pass the suite. AC1 lists it. Why it matters: it guards writes, and the diff restructured its condition (`has_database &&` moved into `if let Some(database)`). Assert the label appears with a database and is absent without one, for both states.
- src/ui/app/tests/connection.rs:`only_a_production_profile_lines_the_bar_in_its_colour` — only Test is checked as a negative. Local, Dev and Acceptance are not. A `!= Local` mistake would pass. Loop over `Environment::ALL` minus Production. Also not tested: a production profile with a custom `color` gets the line in that colour (it follows from `profile_color`, but nothing pins it).
- AC1 "the bar uses the normal panel fill" — no test. The frame fill is `panel_fill`, and the old test (`..._filled_with_the_environment_colour`) is gone without a replacement that asserts the opposite. A regression back to the environment fill is caught only indirectly: the production test requires exactly one rect with `profile_color`, so it would fail for production, but not for other environments (the negative check is on Test, and it does catch it there). Low risk; mention only.
- Removed `the_bar_text_stays_readable_on_every_environment_colour` together with `bar_text`. That is consistent with AC3 (the helper is gone, the bug is gone: text is no longer drawn on a coloured fill). No finding.
- `the_bar_shows_the_server_line_in_weak_text` compares against `Style::default()` colours. This is fine for the test harness, but the strong-text assertion for the profile name is trivia-adjacent (it restates `.strong()`). Minor, not blocking.
- `profile_label` changed (the environment suffix was dropped). It is covered through `names(&drawn, "clients / example")` and `names(&drawn, "example")`; the empty-folder case is covered. OK.

VERDICT: rework

KANBAN-DONE Q-06
