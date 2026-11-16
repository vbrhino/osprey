# Y-22 — implement report (round 1)

Branch `kanban/Y-22`, commits `be7fceb`, `e1b2f76`, `24c8c05`, `75063dc` on top of `2f46494`.

## What changed

| file | change |
| --- | --- |
| `src/ui/tabs.rs` | `TabOwner` (architecture signature), `show_bar(ui, owner_of)` draws three rows — folders (`selectable_label`, tree order, `No connection` last), environments of the shown folder (`theme::pill` / `theme::pill_selected`, `Environment::ALL` order, `Environment::label()`), the tabs of the shown folder+environment (kind glyph, colour dot, title, spinner, `×`, `+`) — plus the environment band under the rows. `Tabs` keeps a session-only `shown_in: HashMap<(String, Option<Environment>), u64>`: the tab last shown per environment and per folder, by tab id; a folder or environment click shows that tab, else the group's first. One flat `Vec<Tab>` and all its indices/`active`/`running`/`close`/`select` unchanged — grouping is a view. Private helpers `group_of`, `folder_label`, `row` (per-row `ScrollArea::horizontal`, `id_salt` per row), `band`. |
| `src/ui/icons.rs` | `pub fn kind_icon(kind: Kind) -> &'static str` — the Y-19 kind→glyph map, moved here. |
| `src/ui/conn_tree.rs` | `kind_glyph` now calls `icons::kind_icon`; no behaviour change. |
| `src/ui/app/panels.rs` | the `show_bar` call builds a `TabOwner` from `self.profiles` (folder, environment, `profile_color`, kind, name). `+`/Cmd+T unchanged. |
| `src/ui/theme.rs` | `pill_selected` (same pill, fill at 200 instead of 89 alpha; `pill` delegates to a private `pill_filled`), and `fill_text_color(color)` — the text colour readable straight on a filled surface (reuses the existing `LIGHT_TEXT`/`DARK_TEXT`/`luminance`). |
| `src/ui/app/tests/tabs.rs` | new test `the_bar_names_the_environment_of_the_profile_its_tab_runs_on`: the app's bar draws the `prod` pill and the `PROD · seed` band, one rect filled with `environment_color(Production)`, spanning the editor panel. |
| `src/ui/tabs.rs` (tests) | 7 new tests + adapted helpers (`owner_of` table over folders/environments/kinds, `saved_on`, `click`, `dots`, `band_rect`): rows of the shown group and their order; folder click shows last-shown-else-first; environment pill same; kind glyph leads every tab; `(no folder)` grouping; closing the last tab of an environment drops its pill; band colour/text and no band/no environment row for an unbound tab. Existing strip tests pass unedited except the two the card allows ("row lookup adapted"): the colour test now checks the bound and the unbound tab in their own rows, and `colour_of` became `owner_of`. |
| `tests/uat/sql.rs`, `tests/uat/support.rs` | `two_connections_side_by_side` switched tabs that are now in different rows: it clicks the tab bar's environment pill first. New `Uat::click_tab_pill` (the connection bar and every tree row carry a pill with the same accessible name; the tab bar's is the first one below the bar) and `bar_row` extracted from `bar_texts`. |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
→ fmt clean, clippy clean (`-D warnings`, `--all-targets`), **1622 lib tests + all integration/example tests pass, 0 failed**. No `unwrap()` outside tests.

UAT:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test uat -- --ignored --test-threads=1
```
→ 10 passed, 3 failed: `sql::browsing_a_table_shows_its_first_thousand_rows`, `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`. **These three fail identically on the base commit `2f46494`** (verified by checking it out and re-running): they panic on `get_by_label("demo_shop")` while the tree labels its database rows `"\u{e1de}demo_shop"` since Y-20 put a glyph in front of each tree row. Not Y-22's, left untouched. `sql::two_connections_side_by_side` failed with my first version and now passes after the pill adaptation. The release-only sort perf test did not fail in this debug run.

## Notes / open points

- **Outside the stated boundaries, minimal:** `src/ui/theme.rs` (the brief asks for a pill "filled stronger" and for theme's light text constant; `pill`'s architecture signature is unchanged, only added to) and the two UAT files (the card allows adapting existing tab tests; the UAT tab click had to follow the new rows). `src/store/profiles.rs` untouched.
- **Band wording:** the card's example reads `PRODUCTION · <profile>`; the app's word for an environment is its `label()` (`prod`, `tst`, `acc`, `dev`, `local`) and `Environment` has no full name, so the band reads `PROD · <profile>`. One word in `Environment` (out of bounds) would change it.
- **Group key:** `(folder label, Option<Environment>)`; the folder-level key `(folder, None)` doubles as the memory of the `No connection` group. A folder literally named `No connection` would merge with the unbound group — same kind of clash the tree already has with a folder named `(no folder)`.
- **Duplicate accessible names:** the tab bar's environment pill shares the name `environment tst` with the connection bar's pill and the tree row's pill (theme::pill names them all). Only the UAT helper had to disambiguate; if the reviewers want distinct names, `theme::pill` needs a name parameter.
- Acceptance criteria are covered by tests in `src/ui/tabs.rs` (egui frames over the drawn shapes, the pattern the existing tab and tree tests use) rather than `egui_kittest` harnesses; the app-level wiring is covered by the kittest-free app test above. No screenshot review was possible: the current model cannot read images.

KANBAN-DONE Y-22
