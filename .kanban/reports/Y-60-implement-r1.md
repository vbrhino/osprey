# Y-60 implement r1

Branch `kanban/Y-60`, head `44127c7`. Continuation of the work already committed at the
timeout; nothing was redone — the audit sites were checked against the code and all were
already covered, only rustfmt was outstanding.

## What is in it

- `src/ui/theme.rs` — `apply_style` sets `visuals.interact_cursor = Some(PointingHand)`;
  new `clickable(response)` (hand, added after the widget so it wins the label's I-beam)
  and `glyph(ui, icon, name)` (hover-only, no click, no hand); `icon_label` keeps the
  toggling caret and now asks for the hand. Unit tests for the style, the helper and the glyph.
- Sites from `~/Agent/ce/mssql-ui/audit-cursors.md`, each `theme::clickable(...)` plus
  `.selectable(false)` on a clickable tree row: `explorer.rs` (link/branch/object/recent/
  failed rows, database + favourites + recent + other/hidden headers, schema arrow),
  `conn_tree.rs` (breadcrumb, profile name, profile arrow; lock/plugs/kind now `glyph`),
  `key_tree.rs` (folder label, folder arrow, key label), `index_tree.rs`, `topic_tree.rs`,
  `history.rs`, `app/view.rs` (strip button, read-only chip → `glyph`), `console_strip.rs`,
  `health_widget.rs` (pill), `tabs.rs` (env pill, kind glyph), `key_view.rs` (stream-group
  pill), `topic_view.rs` (message row), `grid.rs` (`open` column via `clickable`),
  `filter_bar.rs` (funnel and magnifier → `glyph`).
- Grid cells and row numbers keep the arrow; the column edge keeps `ResizeColumn`; carets
  that toggle stay `icon_label`. No layout or colour change; row heights untouched.
- `src/ui/app/tests/cursors.rs` (new, 4 kittests) — hand over the object row, the database
  arrow and the health pill; no `Text` cursor on a tree row and hand on a Redis key;
  hand on the grid header, `Default` on a cell, `ResizeColumn` on the edge; `Default` on
  both decorative locks.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes: clippy clean, 2047 unit tests + all non-ignored integration tests pass, 0 failed.
The release-only sort perf test is among the ignored ones and was not touched.

Live suite (servers were up, run once for the UI-facing change):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live --test uat -- --ignored --test-threads=1
```
passes: live 110, uat 15, 0 failed — existing UAT tests unedited.

## Open

Nothing. Menu items now also show the hand (global `interact_cursor`), which the
architecture section accepts as a VS Code-like side effect.

KANBAN-DONE Y-60
