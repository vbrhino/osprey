# U-01 review — test-coverage (r1)

`cargo test -q` passes. Each criterion has a test that fails if the behaviour breaks.

- Chips test (`filter_bar.rs:468`): an unwrapped row puts the later boxes past 600 pt, so it would fail. Gap: every chip has a value box, so the no-value operator path (`takes_value` false, such as IS NULL) is not covered in wrapped layout. Low severity.
- Backup test (`health.rs:578`): None, 7d+1h, 7d and 5h pin the boundary and the never case. Gap: no test that the warn reaches the headline or pill. Headline selection already has its own coverage, so this is low severity.
- Pill test (`health_widget.rs:123`): compares the galley font size of the pill with a body label. The egui default Small is smaller than Body, so it fails if the Small override is dropped.
- Not asserted: "never" still renders as the value text.

No actionable defects.

VERDICT: accept
KANBAN-DONE U-01
