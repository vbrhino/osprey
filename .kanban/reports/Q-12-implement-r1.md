# Q-12 — implement r1

## Changed

| file | what |
| --- | --- |
| `src/ui/explorer.rs` | `ExplorerAction::OpenTable { database, schema, name }`; `show_object` for Table/View on `CollapsingState::load_with_default_open(..).show_header(..).body(..)`; `retry_toggled` now takes the header `&Response`; menu split into `object_menu(ui, ..)`; helpers `open_table`, `columns_node`; `object_label` lost its `text_style` parameter; two new tests + drawing helpers |
| `src/ui/app/panels.rs` | one match arm: `OpenTable` → `select_top_sql(..)` into the editor (Q-24 replaces it) |

## How the row works now

```
arrow (indent, toggles columns)  |  name label (Sense::click)  ->  OpenTable
row response (hover)             ->  container_context_menu: Select top 1000 · Copy name · Favorite · Script definition
```

* The arrow is the `CollapsingState` toggle button; its response feeds `retry_toggled`, so the
  retry-on-toggle behaviour of a failed branch is unchanged.
* The name label is the only clickable thing in the header, so a click on it never toggles.
* `container_context_menu` (not `context_menu`) on the row: the row itself only senses hover, and
  the menu still opens on a right-click anywhere in the row, including on the name.

## Behaviour decisions worth a reviewer's eye

* **Double-click → `InsertSql` is gone.** A single click now opens the table; keeping the shortcut
  would make one double click yield two `OpenTable` plus one `InsertSql`. `Select top 1000` in the
  context menu is unchanged.
* **Favorites rows** (`show_row`, not `show_object`) got the same click → `OpenTable` and lost their
  double-click, so a table name behaves the same wherever the tree shows it. Same file, one line
  each; say the word and I revert them to the old double-click.

## Tests (`src/ui/explorer.rs`, bottom)

* `a_click_on_a_table_name_asks_to_open_it` — drives the tree open to `Sales.dbo.Orders`, clicks the
  painted name, asserts exactly one `OpenTable` with those three parts and no `Send` (no toggle).
* `a_click_on_the_arrow_asks_for_the_columns` — clicks the indent in front of the same name, asserts
  exactly one `Explore` for `Node::Columns { Sales, dbo, Orders }` and no `OpenTable`.

Test helpers: `frame` runs one `ctx.run_ui` pass and returns its actions plus every painted text and
its rect; `tree_at_the_table` clicks the tree down to the table row; `ctx_without_animation` sets
`style.animation_time = 0` so a branch is drawn open the frame it opens (egui tweens it open over
time, and the test frames do not advance egui's clock).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy no warnings, `685 passed; 0 failed; 5 ignored` (the 5 are the live-server tests), plus
`43 ignored` integration tests and `2 passed` in the example target.

Committed on this branch: `564cac8 Q-12: Explorer: click a table name to open it`. Not pushed.

## Open

* The app arm is a stand-in: `OpenTable` puts the `SELECT TOP (1000)` in the editor instead of
  opening a tab — Q-24.
* No app-level test for that arm: it is two already-covered pieces (`select_top_sql`, editor insert)
  glued together, and Q-24 rewrites it.

KANBAN-DONE Q-12
