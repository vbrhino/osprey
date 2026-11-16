# Y-19 implement r1

## Changed

- `src/ui/icons.rs`: `FILE_SQL` `\u{ED4E}`, `STACK` `\u{E466}`, `BINOCULARS` `\u{EA64}`, all three in
  `ALL`; `all_holds_every_icon_const` now counts 41.
- `src/ui/conn_tree.rs`: `kind_glyph(ui, kind)` — a `theme::icon_label` per kind
  (Mssql→FILE_SQL, Redis→STACK, Elastic→BINOCULARS), hover/name = `Kind::display()`; called in
  `show_profile` between `colour_dot` and the name `Label`, so the name label and its elide/hover
  (Y-07) are untouched. `use crate::store::profiles::{Kind, Profile}`.
- `src/ui/conn_tree.rs` tests: `a_row_carries_its_colour_its_lock_and_its_plugs` extended — three
  rows (SQL Server / Redis / Elasticsearch, the last two writable so the lock still counts once);
  per kind: its glyph drawn exactly once, on the row's line, right of that row's colour dot and
  left of its name; then the pointer rests on the Redis glyph (`tooltip_delay = 0.0`) and the panel
  paints `Redis`. New `Drawn::dot_on_row(y)`; `arrow_of` now uses it instead of its own lookup.
- `src/ui/app/tests/profile_tls.rs` (outside the stated boundary, see Open): `pick` no longer
  `get_by_value("SQL Server")` — that now matches the tree row's kind label too; it queries
  role `ComboBox` with value `SQL Server`.

## Verification

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q` — green:
1593 lib tests + 28 integration tests passed, 0 failed, 168 ignored. The release-only
`a_million_number_rows_sort_in_under_a_second` passed in this run.

Mutation check: moving `kind_glyph` after the name label fails the extended test
(`… sits between the colour dot and the name`), so the ordering assertion bites.

## Open

- The `profile_tls.rs` fix: the tree row now carries an AccessKit label named `SQL Server`, which
  collided with the profile form's Kind combo in that test's query. One query made specific; no
  behaviour changed. Flagging it because it is a file the brief put out of bounds.
- Hover text is asserted for one kind only; the other two go through the same
  `theme::icon_label(icon, kind.display())` call, and that widget's hover text is already covered
  by `theme::tests::icon_label_is_named_and_says_its_name_on_hover`.

KANBAN-DONE Y-19
