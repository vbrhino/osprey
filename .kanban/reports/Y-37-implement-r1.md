# Y-37 — implement report (round 1)

## What changed

| File | Change |
|---|---|
| `src/ui/console_strip.rs` (new) | `CONSOLE` (`"console"`) and `show_strip(ui, command, font)`: terminal glyph, first line of the command middle-elided (`text_fit::elide_middle`), `console` at the right; the whole line is one button named `console`, and the command is additionally named as a `Role::Label` node so a screen reader and the UAT harness can read it. |
| `src/ui/mod.rs` | `pub mod console_strip;` |
| `src/ui/tabs.rs` | `Tab::console_folded: bool` (per tab, never stored; `false` in `fresh_tab`, `true` in `open_key` and `open_index`) and `Tab::folds_console()` — folds only while the source is still `Key`/`Index`, so a free or table tab never folds whatever the flag says. |
| `src/ui/app/panels.rs` | `App::show_console(ui)` picks the panel: `Panel::top("console strip").resizable(false)` for a folded tab, `Panel::top("editor").resizable(true)` otherwise (separate salts, so the editor keeps the height the user dragged it to). `show_editor` draws the strip in place of the buffer after the tab strip and the editor bar; a click clears `console_folded`. |
| `src/ui/app.rs` | `impl eframe::App::ui` calls `self.show_console(ui)` instead of building the editor panel itself. |
| `src/ui/app/tests/console_strip.rs` (new) | 6 tests (see below). |
| `tests/uat/es.rs`, `tests/uat/redis.rs` | The key and index scenarios assert the strip (`HGETALL shop:customer:1` / `GET /shop-orders-2026/_search`) and that no editor is drawn; the filter scenario unfolds with `console` before reading the generated body in the editor. |

Tab strip, editor bar (Run/Cancel/override/Profile), filter bar, search box and result tabs are untouched — only the multiline buffer is replaced by the strip. Row heights (`tree_row_height` / `branch_row_height`) are untouched.

## Tests added

Each has the bug it catches in the comment line above it.

1. `a_key_tab_draws_one_strip_and_no_editor` — the console keeps its multiline editor.
2. `clicking_the_strip_unfolds_the_editor` — the strip is a label with no way back to the buffer.
3. `an_index_tab_names_its_request_and_keeps_its_search_bar` — the strip shows the body instead of the request line, or the request is only painted and not named; the filter bar disappears.
4. `a_table_tab_and_a_free_tab_keep_their_editor` — the fold reached every tab kind.
5. `typing_in_an_unfolded_index_tab_leaves_its_editor_open` — a tab whose console was typed over folds itself back over what the user wrote.
6. `a_long_command_is_cut_in_the_middle_of_the_strip` — a long command pushes `console` out of the window and hides the end of the key.

Verified non-vacuous by mutation: removing the label node fails (3); forcing `folds_console()` to `false` fails (1, 2, 6).

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes: 1815 lib tests (6 ignored), plus the integration suites, 0 failures.

Also run against the local test servers (they were up):

```
cargo test --test live --test live_redis --test live_es -- --ignored --test-threads=1
```
108 + 19 + 31 passed, 0 failed.

```
cargo test --test uat -- --ignored --test-threads=1
```
10 passed, 3 failed: `sql::browsing_a_table_shows_its_first_thousand_rows`,
`sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`. All three fail
identically on the base commit `caa48da` (they time out looking for the `demo_shop` node in the
connections tree) — pre-existing, not caused by this card. The Redis and Elasticsearch UAT
scenarios, which are the ones this card touches, pass.

The release-only sort perf test (`model::sort::tests::a_million_number_rows_sort_in_under_a_second`)
is `#[ignore]`d and never runs under `cargo test -q`; it was not touched.

## Left open

- Typing in an unfolded **key** tab does not turn it into a free console tab: `Tab::sync_table` only
  compares the editor against an `Index` request and a `Table` query, and a key tab holds no record
  of the command it was opened with. Index tabs do turn free, as the card describes. Left as today's
  behaviour ("as today" in the card); the fold never returns once unfolded either way.
- `TabSource::Topic` does not exist yet, so the strip covers `Key` and `Index` only; `folds_console()`
  is the one place a later Pulsar card adds it.
- The 3 pre-existing SQL UAT failures above.

## Commits (branch `kanban/Y-37`, not pushed)

- `c645412` Y-37: generated tabs draw their console as one line
- `8d53753` Y-37: tests for the folded console, and the UAT scenarios read their strip
- `e4ce894` Y-37: the strip names its command after drawing it

KANBAN-DONE Y-37
