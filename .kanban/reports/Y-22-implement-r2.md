# Y-22 — implement report (round 2)

Branch `kanban/Y-22`, one new commit `c48c814` on top of round 1 (`be7fceb`…`75063dc`).
Round-1 reviews: architecture **accept**, code-guidelines **accept**, test-coverage **rework**. All findings from the three reviews are addressed.

## What changed

| file | change | why (finding) |
| --- | --- | --- |
| `src/ui/tabs.rs` | `Group<'a>` enum (`Profile { folder: &str, environment }` / `Unbound`) and `Picked<'a>` enum (`Folder` / `Environment` / `Unbound`) replace the `(String, Option<Environment>)` key with the `"No connection"` string sentinel | architecture: a real folder named `No connection` could merge with the unbound group |
| `src/ui/tabs.rs` | memory is now `shown_in: HashMap<String, HashMap<Option<Environment>, u64>>` + `unbound: Option<u64>`; lookups take `&str` (no allocation), `remember` writes only when the stored id differs, `folder_label` returns `&str`, `group_of` borrows the owner — no `String` per tab per frame any more | code-guidelines: per-frame allocation in `show_bar` / `group_of` / `folder_label` / `chosen.clone()` |
| `src/ui/tabs.rs` | `forget_closed()` on both `close` paths drops remembered ids of tabs that are gone and empties folders that lost their entries | code-guidelines + architecture: `shown_in` was never pruned |
| `src/ui/tabs.rs` | band label `environment_name(env).to_uppercase()` → `PRODUCTION · <profile>` | architecture: doc and card say `PRODUCTION · <profile>`, the code said `PROD · <profile>` |
| `src/ui/tabs.rs` | local `NO_FOLDER` const dropped, imports `crate::ui::profiles::NO_FOLDER`; test const `NO_FOLDER: i64` renamed `FOLDERLESS` | code-guidelines: duplicate constant, and a test const shadowing it |
| `src/ui/profiles.rs` | `NO_FOLDER` made `pub(crate)`; new `pub fn environment_name(Environment) -> &'static str` next to `environment_color` (the spelled-out environment word) | the two fixes above; pills keep `Environment::label()` |
| `src/ui/tabs.rs` (tests) | fixture gains `DEV_B` (folder `B` on Development, an environment folder `A` lacks) and `FOLDERLESS`; helpers `drawn_in`, `pills`, `chosen`; band test now expects `PRODUCTION · shop` and no longer duplicates the panel-width check | coverage 1, 5, 6, 7 |
| `src/ui/tabs.rs` (tests) | extended: `the_rows_list_…` asserts `dev` is absent while A is shown and `prod` is absent while B is shown (row 2 is per folder), and that folder B's own environments appear; `clicking_a_folder_…` now uses a folder with two environments and asserts the folder click returns to the tab left in A across environments; `a_tab_of_a_profile_without_a_folder…` asserts against the shared `NO_FOLDER` | coverage 1, 4, 7 |
| `src/ui/tabs.rs` (tests) | new: `closing_the_last_tab_of_a_folder_drops_its_label` (AC 6 second half), `clicking_a_group_after_its_remembered_tab_closed_shows_its_first_open_tab`, `tabs_of_no_connection_are_a_group_of_their_own` (unbound tab shown: its own tab only, folders still listed, `No connection` is the chosen label, other folders are not, zero environment pills; clicking A returns to the tab left there) | coverage 2, 3, 5, 8 |
| `src/ui/app/tests/tabs.rs` | band text assertion follows the spelled-out name (`PRODUCTION · seed`) | band wording fix |

Mutation checks (each reverted after checking): dropping the pill's click sense, dropping the row-2 folder filter, dropping the folder-level memory entry, and marking every folder label chosen each make the new tests fail; the tests are not vacuous.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
→ fmt clean, clippy clean (`--all-targets -D warnings`), **1625 lib tests + all integration/example tests pass, 0 failed** (54 in `ui::tabs`).

UAT:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test uat -- --ignored --test-threads=1
```
→ 10 passed, 3 failed: `sql::browsing_a_table_shows_its_first_thousand_rows`, `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`. Identical on the base commit `2f46494` (verified in round 1): they panic on `get_by_label("demo_shop")` while tree rows have been labelled `"\u{e1de}demo_shop"` since Y-20 put a glyph in front of each row. Not Y-22's; left untouched. `sql::two_connections_side_by_side` passes. The release-only sort perf test did not fail in this debug run.

## Left open

- **Files beyond the brief's list** (all minimal, each asked for or implied by a review): `src/ui/theme.rs` (`pill_selected`, `fill_text_color`; `pill`'s architecture signature unchanged) and `src/ui/profiles.rs` (`NO_FOLDER` visibility, `environment_name`). `src/store/profiles.rs` untouched — the long environment word lives with the other environment UI wording.
- **`owner_of` still clones `folder` and `name` per tab per frame**: fixed by the architecture contract (`TabOwner` owns `String`s). The architecture review called this a cost of the contract; changing it would mean changing `TabOwner`'s signature.
- **Three widgets share the accessible name `environment tst`** (connection bar pill, connection-tree row pill, tab-bar row-2 pill) because `theme::pill` names them. Only the UAT helper needed to disambiguate (`Uat::click_tab_pill` picks the first one below the connection bar). Distinct names would need a name parameter on `theme::pill` — not done, awaiting a decision.
- Acceptance criteria are covered by tests over the drawn shapes in `src/ui/tabs.rs` (the pattern of the existing tab and tree tests) plus one app-level test, not by `egui_kittest` harnesses; no screenshot review was possible (this model cannot read images).

KANBAN-DONE Y-22
