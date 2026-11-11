# Q-17 review — architecture, round 2

Delta checked: `git diff 7199200..HEAD` (0b88c2f, b33022b, 21c7f66). Boundaries hold: only
`src/ui/app.rs`, `src/ui/app/{connection,panels,view}.rs` and `src/ui/app/tests/*`; no new public item
(`focus_link` widened to `pub(super)` only). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`
green (808 passed).

## Round-1 findings

- `panels.rs` InsertSql — fixed: `focus_link(profile_id)` before `set_text`; tested
  (`a_select_from_a_tree_is_typed_into_a_tab_of_that_connection`).
- `show_definition` — fixed: `drain_events` passes the event's `profile_id`, tab opens with
  `add_for(Some(profile_id))`.
- `DEFAULT_PORT` duplicate — kept, doc now names the form's default; acceptable (no public item to share).
- Per-frame clones — database list now borrowed as a slice; colour map replaced by a lookup over
  `profiles`. The `current` map in `show_panels` stays, with the reason in a comment; fine.

## Findings

None.

VERDICT: accept
KANBAN-DONE Q-17
