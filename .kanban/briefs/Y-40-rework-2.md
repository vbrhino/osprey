# Y-40 — One value view: JSON tree, dates from epoch, hex, text

You implement card Y-40 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-40-*.md`. Nothing else on the
board concerns you.

## Goal
RX2 plus the value pane of R:A: a shared value view that ES (Y-45) and Pulsar (Y-35) reuse.

## Constraints
- `serde_json` (pinned) for parsing; the tree is drawn with `egui::CollapsingHeader` ids salted by path; arrays over 1 000 items draw the first 1 000 and a count.
- Dates in the local time zone with `chrono`, format `YYYY-MM-DD HH:MM:SS`.

- Live Redis: `REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!'`
  (`tests/live_redis.rs`, `--ignored`). Fixture keys `shop:*` from `examples/seed_fixtures.rs`.

## Boundaries
New `src/ui/value_view.rs`, `src/ui/app/view.rs`, `src/ui/grid.rs` (display of a cell only), `src/store/settings.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Y-40 review — architecture (r1)

fmt, clippy, tests: clean.

- src/ui/grid.rs:162-170, 497-510 — `shown_text` runs `compact_json` and `moment_text` on every visible cell every frame. A multi-line JSON cell is fully parsed and re-serialised per frame (cell text can be up to 1 MiB); every in-range numeric cell parses an i64 and allocates a formatted date per frame. The old `is_canonical` fast path (no Cow, no work) is gone, so all cells pay now. Breaks the card ("formatting runs once ... never per frame") and the architecture Performance rules ("UI never formats a cell", "no per-cell heap allocation on the hot path"). Fix: classify in the DB-thread/arena step, or cache per (result set, row, col) / per column once per result set; restore the canonical fast path for plain cells.
- src/ui/value_view.rs:131-139 — `cached` stores every ever-selected cell's `Value` (a copy of up to 1 MiB plus the parsed tree) in egui temp data under a per-cell id; nothing evicts. Browsing cells grows memory without bound. Fix: keep only the last-shown entry (single slot per pane, keyed by cell id), which also matches the "once per selected cell" intent.
- src/ui/value_view.rs:236-251 — `show_json` caps arrays at `MAX_ARRAY_ITEMS` but not objects; an object with 100k keys under 1 MiB lays out all of them each frame with a `format!` per key. Same cap (or row virtualisation) needed.
- src/ui/value_view.rs:73-92 — `Kind::Hex` is unreachable from the only caller: grid cells are `&str`, so `from_utf8` never fails there. Public hex path is exercised only by tests until Y-45/Y-35; acceptable, but the pane never shows binary for Redis as the story says.




### code-guidelines
# Y-40 review — code-guidelines r1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow]` added.

## Findings

- src/ui/grid.rs:~495 (show_grid cell arm) — the `is_canonical()` fast path is removed; every visible cell now runs `shown_text` → `compact_json` and `moment_text` each frame, and a multi-line JSON cell is fully `serde_json`-parsed and re-serialised every frame per visible cell. Card says formatting runs once per selected cell, never per frame; this is the hot path. Cache by cell id (as `value_view::cached`) or keep the canonical shortcut.
- src/ui/grid.rs:~636 `draw_cell_text` — `shown.to_owned()` / `format!` for `on_hover_text` is built eagerly for every cell every frame (old code borrowed `shown`). Use `on_hover_text` with a borrowed `&str` when no moment, or `on_hover_ui` so the allocation happens only on hover.
- src/ui/grid.rs:~497 — comment "no cell is rebuilt and no `Cow` stands between the arena and the label" is now false (`shown_text` returns `Cow`, may build a `String`). Rewrite to current truth.
- src/ui/value_view.rs:`Entry::holds` — memcmp of up to 1 MiB source against kept bytes on every frame, plus `cut` recomputed; cheap but is per-frame work on the 1 MiB case the perf criterion targets. Compare only on `source.len()` plus a cheap hash/ptr, or drop the byte compare.
- src/ui/value_view.rs:`show_json`/`line` — per frame per visible node: `key.clone()`/`format!` path, `number.to_string()`, `moment_text` (chrono Local format) for every number leaf. Only objects' children are uncapped (arrays capped at MAX_ARRAY_ITEMS); a 1 MiB object with 50k fields lays out 50k lines when open. Cap object fields too, or draw rows lazily.
- src/ui/value_view.rs:`Value::of` — `let mut json/moment = None` assigned from an `if let … else if let` chain; a `match` returning `(kind, json, moment)` removes the mutables (brief: match over if-let chains).




### test-coverage
# Y-40 review — test-coverage, round 1

fmt, clippy `-D warnings` and `cargo test -q` are green (1857 passed). Findings below are gaps, not failures.

## Findings

1. src/ui/value_view.rs (`a_cell_shown_over_ten_frames_is_read_once`) — the document is built over 1 MiB, so `Value::of` cuts it, the cut is no document, and the kind is `Text`. The perf criterion asks for "a selected 1 MiB JSON value", and the test never exercises the cached `Arc<serde_json::Value>` tree. A regression that re-parses JSON per frame (or caches only text) passes. Use a JSON value just under `MAX_VALUE_BYTES`, assert `Kind::Json`, and add a parse counter or a pointer check on `json`.
2. src/ui/app/tests/value_pane.rs (`the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves`) — vacuous for its second half. The store is seeded with 500, nothing is dragged, and the test reads back 500. A pane that writes the store every frame, or never writes on a drag, passes. Name promises "saves only when it moves" but neither a changed width being persisted nor an unchanged width staying unwritten is tested. Drag the resize handle (or drive `remember_value_width`) and assert the stored width changes once, and not during `primary_down`.
3. src/ui/value_view.rs (`cut`, via `Value::of`) — no test with a multi-byte character straddling byte 1 MiB. If the back-off breaks, a valid UTF-8 text value is classified `Hex` instead of `Text`. Add a value of 3-byte chars whose boundary falls mid-character and assert `Kind::Text` with `bytes().len() <= MAX_VALUE_BYTES`.
4. src/ui/value_view.rs (`cached` / `Entry::holds`) — no test that the same cell id with different bytes yields a new value. A result re-read in place (same row/col, new text) would show a stale pane if `holds` broke. Call `cached` twice with the same id and different sources and assert different values; also assert the same bytes yield `Arc::ptr_eq`.
5. src/ui/app/view.rs (`COPY` button) — the `Copy` button from the scope is untested. Click it in the kittest harness and assert the clipboard output holds `Antwerpen`.
6. src/ui/app/tests/value_pane.rs — no test for the "no cell picked" state, and none that a non-key tab (SQL/table) has no pane. A pane showing on every tab, or a stale value after the pick clears, goes unnoticed.
7. src/ui/value_view.rs (`document`) — no test that a non-document is `Text`: `[oops`, `{` or a bare quoted string (`"x"`), and that leading whitespace before `{` still parses. Also missing: empty `{}` / `[]` leaves and nested groups. These are the plausible classification bugs.
8. src/ui/value_view.rs (`moment_text`) — range edges are untested: `999_999_999`, `1_000_000_000`, `3_999_999_999`, `4_000_000_000`, and the millis equivalents. Negative numbers and numbers with spaces are untested. The 1e9..4e9 / 1e12..4e12 bounds are a requirement; off-by-one goes unnoticed.
9. src/ui/value_view.rs (`hex_line`) — only a single 3-byte line is tested. A second line (offset `00000010`), a printable byte in the ASCII column, and the padding of a short last line are untested; the hex column alignment can break unnoticed.
10. src/ui/grid.rs — `column_widths` is tested for the epoch suffix but not for a compacted JSON cell (width must come from the one-line form). A seconds-epoch cell and a JSON cell with a long second line are also untested in the grid. Low priority.
11. src/store/settings.rs (`the_value_pane_width_is_stored...`) — the zero/negative/NaN fallback (`filter`) and the `set_value_pane_width` clamp to 1.0 are untested. Low priority.

Criteria map: JSON/date (covered), hex `00 ff 10` (covered), 3 MiB cut (covered, also asserts note), kittest `city` → `text · 9 B` (covered), perf (weak, see 1).




