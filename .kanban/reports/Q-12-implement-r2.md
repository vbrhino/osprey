# Q-12 — implement r2 (review round 1 rework)

Board verdicts on r1: architecture **accept**, code-guidelines **accept**, test-coverage **rework**.

## Changed

| file | what |
| --- | --- |
| `src/ui/explorer.rs` | `retry_toggled(..)` now takes `toggled: bool` (was `&egui::Response`) — the new header's retry was dead, see below; four new tests, two extended, test helpers take favorites and a branch name |
| `src/ui/app/panels.rs` | `OpenTable` arm shrunk to one statement (behaviour kept, see "kept on purpose") |
| `src/ui/app/tests/panels.rs` | new test for the `OpenTable` arm |

## The bug the rework found

`CollapsingState::show_button_indented` toggles the state but never calls `mark_changed()` on its
response (`CollapsingHeader::begin` does that itself). So `retry_toggled(&arrow, ..)` from r1 never
fired: **a table whose column list failed could not be retried by its arrow.**

Fix: `retry_toggled(toggled: bool, ..)`; the `CollapsingHeader` sites pass `header_response.changed()`,
the table/view row passes `arrow.clicked()` — the arrow toggles exactly when it is clicked.
Pinned by `the_arrow_retries_a_failed_column_list_once`: failure shown, an open header asks for
nothing, one toggle asks once.

## Test-coverage findings, one by one

| finding | what landed |
| --- | --- |
| favorites row (`show_row`) returns `OpenTable`, untested | `a_click_on_a_starred_table_name_asks_to_open_it` — tree opened to the ★ Favorites branch, click the starred row, one `OpenTable { Sales, sales, Invoice }` |
| no test with a view | `a_click_on_a_view_name_asks_to_open_it` — fixture now answers `Views` with `RecentOrders`, click it, one `OpenTable` |
| criterion 2 (context menu) untested | `right_clicking_a_table_row_opens_its_menu` — secondary click on the name, then asserts the four labels are painted: `Select top 1000`, `Copy name`, `Favorite`, `Script definition` |
| "does not toggle" only indirect | name test now loads the columns (arrow), closes them (arrow), clicks the name, and asserts on the **frame after** the click that `OrderId` is not drawn — a toggle with cached columns emits no `Send`, so only the body gives it away |
| app `OpenTable` arm untested | `a_clicked_table_name_lands_its_select_in_the_editor` in `src/ui/app/tests/panels.rs` |
| double-click removal not pinned | not tested — see Open |

Helpers: `frame` takes the favorites map, `tree_at(ctx, explorer, favorites, branch)` opens down to
`Tables` or `Views`, `tree_at_a_starred_table` to the ★ Favorites branch, `arrow_of` finds the arrow,
`opened`/`asked` read a frame's actions, `right_click_at`/`fail` drive the menu and a failed answer.

## Mutation checks (each new test must be able to fail)

| mutation | result |
| --- | --- |
| drop `container_context_menu` on the row | `right_clicking_…` fails |
| name click also toggles the state | `a_click_on_a_table_name…` fails on "does not open the columns" (it did **not** fail before the frame-after assertion was added) |
| drop the `clicked()` push in `show_row` | `a_click_on_a_starred_table_name…` fails |
| split the arm so `View` is a leaf | `a_click_on_a_view_name…` fails |

## Kept on purpose

The `OpenTable` arm in `panels.rs` still builds the SELECT and puts it in the editor. Both reviewers
called it beyond "the compile fix the signature forces" and suggested a no-op; the brief is explicit
("The app handles `OpenTable` like `InsertSql(select_top_sql(..))` for now … Q-24 replaces that"), so
the behaviour stays and is now covered by a test. It is one statement, and the only shared code with
`src/ui/app.rs:621` is the already-tested `select_top_sql` — that call site also *runs* the query, so
a helper would fit neither.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: no clippy warnings, `690 passed; 0 failed; 5 ignored` (live-server tests), `43 ignored`
integration tests, `2 passed` example target.

Committed on this branch, not pushed:

- `9096b8c Q-12: review round 1: cover the click sites, the menu and the retry`
- `564cac8 Q-12: Explorer: click a table name to open it`

## Open

* App arm is a stand-in: `OpenTable` writes the `SELECT TOP (1000)` into the editor instead of
  opening a tab — Q-24.
* The removed double-click shortcut is not pinned by a test: a test for absent behaviour is coverage
  only. The name-click test does assert exactly one `OpenTable` per click.
* `star_entry` still allocates its label per open menu frame (r1 note, "no action" from the reviewer).

KANBAN-DONE Q-12
