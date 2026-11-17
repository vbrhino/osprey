# Y-40 — implement r1

## Files changed

| file | what it does now |
| --- | --- |
| `src/ui/value_view.rs` (new) | one value read as it is: JSON object/array → collapsible tree (keys/strings/numbers coloured, `CollapsingHeader` ids salted by path, arrays over 1 000 items cut with a count); whole number in 1e9..4e9 or 1e12..4e12 → number with its local `YYYY-MM-DD HH:MM:SS` weak beside it; non-UTF-8 → hex dump (offset, 16 bytes, ASCII with dots, `show_rows` virtualised); else wrapped text. Cap `MAX_VALUE_BYTES` = 1 MiB, cut on a character boundary, note above the value. `cached(ui, cell, bytes)` reads a cell once and hands the same `Arc<Value>` to every later frame of that cell. `compact_json` and `moment_text` are the grid's share of the same reading. |
| `src/ui/grid.rs` | a JSON cell whose text spans lines is drawn as one-line JSON; an epoch cell draws its date weak beside the number (`draw_cell_text` now takes an optional moment and lays out a `LayoutJob`); column width sampling measures the date too. Copy, export and the arena keep the raw text. |
| `src/ui/app/view.rs` | `show_value_pane` / `show_value_body` / `remember_value_width`: `Panel::right(VALUE_PANEL)` inside the results area, only on key tabs — header line `json · 1,0 MB of 3,0 MB` + `Copy` + fold button, then the value through `value_view`. Folded it leaves the `value strip` with `Show value`; `set_folded` now routes `VALUE_PANEL` as its own panel. |
| `src/ui/app.rs` | fields `value_folded` (from `panel_collapsed("value")`) and `value_width` (from the store). |
| `src/store/settings.rs` | `value_pane_width` / `set_value_pane_width` under `app_settings.value_pane_width`, default `DEFAULT_VALUE_PANE_WIDTH` = 320; a stored text that is no width falls back to the default. |
| `src/ui/mod.rs`, `src/ui/app/tests/mod.rs` | module registration. |
| `src/ui/app/tests/value_pane.rs` (new) | the pane's four tests, on a fake Redis thread with the `shop:customer:1` hash from `examples/seed_fixtures.rs`. |

## Acceptance criteria

| card | test | result |
| --- | --- | --- |
| `{"user":7,"since":1763290000000}` is JSON; `since` gets a date, `7` does not | `value_view::tests::a_json_document_draws_its_tree_and_an_epoch_leaf_its_date`, `a_value_that_is_a_moment_shows_it_and_a_number_outside_the_years_does_not` | pass |
| bytes `00 ff 10` are binary, hex line `00000000  00 ff 10` with `...` | `bytes_that_are_no_text_draw_a_hex_line` | pass |
| a 3 MiB JSON string parses only its first MiB and says so | `a_value_over_the_cap_is_cut_to_it_and_says_so` | pass |
| kittest: the `city` cell of `shop:customer:1` shows `Antwerpen` in the pane with `text · 9 B` | `app::tests::value_pane::the_picked_cell_of_a_key_shows_in_the_pane` — the cell is picked by a real click, then the AccessKit tree of the running app is queried: the `text · 9 B` heading and an `Antwerpen` under it, to the right of the grid | pass |
| a selected 1 MiB JSON value costs no parse per frame | `a_cell_shown_over_ten_frames_is_read_once` — a 1.2 MiB document shown over ten frames hands back the *same* `Arc<Value>` (`Arc::ptr_eq`); a re-parse would build another one | pass |

Also covered: the pane follows the cell the grid moves to; the pane folds to its strip and back, and the
fold is stored; the pane starts at the stored width and writes the store only when a drag ends (no drift
per start); the grid draws JSON on one line, an epoch with its date, and samples an epoch column wide
enough for the dates; the stored width round-trips and an unreadable one falls back.

14 new tests. Nothing existing was changed to accommodate them.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

clean: 1857 passed / 0 failed in the lib, plus the doc and integration suites (11 `test result: ok` lines,
0 failures).

Live suites (test servers on 14330 / 16379 / 19200):

```
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live_redis -- --ignored --test-threads=1     42 passed
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live -- --ignored --test-threads=1          108 passed
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
  cargo test -q --test live_es -- --ignored --test-threads=1         19 passed
```

The card touches no query; the SQL and ES suites were run anyway because the grid's cell drawing is
shared by every datasource. `--test uat` was not run.

## Commits

```
f1ac49b Y-40: value_view reads bytes as a JSON tree, an epoch, a hex dump or text
40dd91e Y-40: the grid draws a JSON cell on one line and an epoch cell with its date
ec884ce Y-40: the value pane beside the grid shows the picked cell of a key
3f32cb6 Y-40: one header line in the value pane, whatever it shows
caf7d94 Y-40: the acceptance test picks the cell through the accessibility tree
```

## Left open

- **Two places show the picked cell on a key tab.** The existing bottom cell viewer
  (`app::export.rs::show_cell_viewer`, `cell_view::show_cell`) also draws the picked cell, so a key tab
  now shows it in the bottom panel and in the new pane. The card asks for the pane and says nothing about
  the bottom viewer; removing it for key tabs is a behaviour decision for the owner, not an implement
  choice.
- **Objects are not capped.** The card caps arrays at 1 000 items; an object with 10 000 keys lays out
  10 000 rows. Same fix as the array cap if wanted.
- **The grid's one-line JSON parses the cell.** `compact_json` only runs on a visible cell whose text
  contains a newline and starts with `{`/`[`, so a plain cell is never touched, but a visible multi-line
  JSON cell is parsed per frame. It stays within the performance rule's "display transform of visible
  cells"; a cheaper strip-the-indentation variant would also mangle text cells that hold newlines.
- **`MAX_VALUE_BYTES` (view) and `kv::reply::MAX_VALUE_BYTES` (read) are both 1 MiB** and live in
  different modules on purpose: one bounds what is drawn, the other what a Redis read ships.
- The pane is drawn for key tabs only (`key_tab()`), so ES (Y-45) and Pulsar (Y-35) still take it in
  their own cards; `value_view` itself is engine-agnostic and already takes bytes.

KANBAN-DONE Y-40
