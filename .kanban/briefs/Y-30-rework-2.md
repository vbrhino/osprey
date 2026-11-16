# Y-30 — Number, date and NULL format for the grid

You implement card Y-30 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-30-*.md`. Nothing else on the
board concerns you.

## Goal
Owner picked: number format, date format and NULL display, for the grid and for copying.

## Constraints
- The arena keeps the canonical text (`write_cell`, DB thread) unchanged: Copy as INSERT/IN-list/JSON/CSV and
  exports read it and must not change.
- Display transform only for VISIBLE cells of numeric (`int`s, `decimal`/`numeric`, `money`, `float`/`real`) and
  date/time columns: `CellFormat::display(text: &str, ty: ColumnType) -> Cow<str>` in `src/model/` (pure,
  unit-tested), `Cow::Borrowed` when the format is the default. NULL drawing is the grid's (it already knows NULL).
  Update architecture.md's Performance rule "The UI never formats a cell" to: "...except the display transform
  of visible cells when a non-default format is chosen".
- Plain TSV copy applies `display`; every other copy path does not.
- Settings in `Preferences` (Y-29), menu `Preferences` ▸ `Grid`.

## Boundaries
`src/model/` (new `format.rs`), `src/ui/grid.rs`, the TSV copy path, `src/store/settings.rs`, `src/ui/app/view.rs`, and tests.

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

### code-guidelines
# Y-30 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; no `#[allow]`; no `unwrap()` outside tests; new items carry one-line `///`.

## Findings

- src/model/format.rs `day` (~l.190-205) — `&text[..4]`, `&text[5..7]`, `&text[8..10]` slice by byte index after only a byte-length and ASCII-`-` check. Bytes 4 and 7 being `-` make 4..7 safe, but 10 is not guaranteed to be a char boundary: a `date`/`datetime` cell like `2026-11-1日…` (ES `date` fields carry arbitrary source strings) panics in the paint loop and in copy. Fix: `text.get(0..4)` / `get(5..7)` / `get(8..10)` (or check `bytes[..4]`, `bytes[5..7]`, `bytes[8..10]` with `is_ascii_digit`), and `text.get(10..)`. Add a one-line test with a multi-byte tail. A panic on server-supplied text in the UI thread is a real defect.
- src/ui/grid.rs NULL branch (`if !view.formats.null.text().is_empty() { ui.weak(view.formats.null.text()) }`) — calls `text()` twice per NULL cell; hoist once (`let null = view.formats.null.text();`). Hot path, trivial.
- src/model/format.rs `NullDisplay::entry` vs `text` — `"NULL"` / `"∅"` duplicated in two matches; `entry` could be `match self { Empty => "empty", _ => self.text() }`. Taste.
- src/ui/app/view.rs `show_grid_preferences` — three copy-pasted `for … radio_value … clicked → save_preferences; ui.close()` loops. A small generic helper (`fn choices<T: Copy + PartialEq>(ui, value: &mut T, all: &[T], entry: fn(T) -> &'static str) -> bool`) removes ~25 lines. Taste.
- src/ui/grid.rs `column_types` / src/model/export.rs `write_tsv` — `ColumnType::parse` allocates a lowercase `String` per column; `column_types` runs every frame while a non-default format is active. Cheap but avoidable: `eq_ignore_ascii_case` matches or cache the types per result. Not a defect (default path allocation-free, which the card requires); `write_tsv` also parses types for every file export where `formats` is the default — skip when `formats.is_canonical()`.
- src/ui/grid.rs `copy_shortcut` single-cell branch — `unmarked(..)` then `display(..).into_owned()`: allocates twice for a non-canonical format. Minor.

## Verdict

The one `day` slicing issue is a reachable panic; the rest is taste.





### test-coverage
# Y-30 review — test-coverage (r1)

Read the diff only; did not run cargo. Criteria 1-3 and the kittest redraw/∅ part of 5 are covered by tests that fail on a real break. Gaps:

1. `src/ui/app/view.rs:336` (`ensure_widths` + `width_formats` reset) — no test. Delete the `clear()` and every test still passes: grid texts are asserted, widths are not. Why it matters: after a format switch columns keep widths sampled for the old format, so `1.234.567` truncates or the column stays too wide. Needs an App-level test: sample, switch the format, assert `app.widths` changed.
2. `src/ui/grid.rs:130` `column_widths` with a non-default `CellFormat` — never tested. Every test passes `CellFormat::default()`. Untested: the formatted text sets the width (Dot grows `1234567` from 7 to 9 chars), and NULL width follows `formats.null.text()` (`∅` is 1 char, `Empty` is 0). The old test `null_counts_as_four_characters` only covers the default. A bug that measures canonical text or hardcodes 4 passes.
3. `src/ui/grid.rs` single-cell Ctrl+C fallback in `copy_shortcut` (the `else if let Some(current)` branch with `column_type(types, …)`) — no test. Same for the row copy (Ctrl+Shift+C row → `picked_tsv` with formats), `copy_menu`, and `row_tsv(.., non-default)`. Only the block-selection path is tested with formats. A single cell that skips the format, or a NULL cell that copies `∅` instead of an empty field, goes unnoticed. AC4 says "Ctrl+C TSV of a selection"; the single cell is the most common selection.
4. AC4 "NULL `empty` copies an empty field" — the test uses `NullDisplay::Symbol`. The `Empty` choice is never copied or drawn. Nothing asserts that `Empty` draws nothing in the grid (the `!text().is_empty()` branch at `grid.rs:~491`), and there is no menu test that picks `empty`. Add `Empty` to the copy test and to the menu test.
5. `src/model/format.rs` `display`/`number`, independence of the formats — untested. Dot numbers with `Iso` dates must leave a `date` column ISO (`day()` early return). A `Dot` format must leave `Time` and `Other` alone. Only the dates-only/Integer borrow is asserted.
6. `src/model/format.rs` `number()` grouping edge cases — the grouping loop has two paths. Tested: lengths 1, 2, 4, 7 (head 1). Untested: a whole part with `len % 3 == 0` (`"123456"`, `"100000"` → `100.000`, head = 0, where the `group_start > 0` guard matters), `"-0.5"`, `"0.5"`, `"1000"`. Likewise for `Comma` + negative, and `"1234."` (trailing point → falls back).
7. `src/model/format.rs` `day()` malformed input — untested. Nothing feeds a short, non-ISO or non-ASCII text through a Date/DateTime column (an ES `date` field may hold anything). `&text[8..10]` / `&text[..4]` slice by byte after only the ASCII checks at 4 and 7; a multi-byte char at byte 9 (`"2026-11-1é…"`) cuts mid-char → probable panic in the render path. Add `"2026-11"`, `"abc"`, `""`, `"2026-11-1é"`, `"0001-01-01"` cases and fix if it panics.
8. `src/model/format.rs` `a_server_type_keeps_its_kind_…` — misses most of the mapping: `money`, `smallmoney`, `numeric`, `datetimeoffset`, `time`, `smalldatetime`, `date`, `real`, ES types (`date_nanos`, `scaled_float`, `unsigned_long`). The first test's "and `money` groups like `decimal`" asserts `ColumnType::Decimal` again, a duplicate of its earlier assert that never touches `money`. Drop that assert; assert `parse("money")` etc. instead. A typo in the `datetimeoffset` arm currently passes.
9. AC2 "time-only and datetimeoffset keep time and offset" — the unit test uses a hand-written `"… +01:00"` string; nothing ties it to what the DB thread writes. Check the real offset text (`src/db`) and use it, or the test can pass while production text is not matched. No test uses `datetime`/`smalldatetime` text (no fractional part).
10. `src/model/export.rs` `write_tsv` formula guard — the comment says "the guard reads the canonical text" but no test checks a guarded text cell or a negative number in a numeric column with Dot (`-1234` must be `-1.234` with no `'` prefix). The guard-with-format path is untested.
11. `src/store/settings.rs` unknown-value fallback — only `numbers = 'euro'` is covered; `dates` and `null` bad values fall back untested (a wrong `.unwrap_or_default()` wiring on those two would not fail). Low.
12. AC6 perf — `perf_frames.rs` only got signature updates; no case draws a non-default format, and no bench numbers are recorded. The only automated guard is `the_default_format_returns_…Borrowed`, which covers `display`, not that `show_grid` stays on the `is_canonical` branch. Acceptable if the release bench was run and noted on the card; otherwise state the numbers.




