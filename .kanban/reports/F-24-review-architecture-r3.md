# F-24 review — architecture, round 3

fmt, clippy `-D warnings` clean; full `cargo test` green (1420 passed), new test `the_menu_of_the_apps_own_session_offers_no_kill` passes.

Previous open item (3, entry on own-session row) — fixed. `kill_link` fills `GridLink.skip` with source rows where `is_me == 1`; `show_grid` skips the entry for those rows (`src/ui/grid.rs:394`, source index, so sorting/filtering stay correct). `kill_session` still refuses the own session as a backstop. Change stays inside the card boundary (`grid.rs`, `follow.rs`, `kill.rs`, tests); `Follows`/`add` only gain `skip: Vec::new()`.

No new defect from the fix.
- Low, not blocking: `skip` is rebuilt per frame (`view.rs:875`) and checked with `Vec::contains`; fine at Activity row counts.

VERDICT: accept
KANBAN-DONE F-24
