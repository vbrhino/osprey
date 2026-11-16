# Y-30 — implement report (round 2)

Round 1 is on the branch (`ce0e3fc`…`46a28d2`); this round is `e5e1230`, the review findings.

## code-guidelines

| finding | what I did |
|---|---|
| `day()` slices by byte index — reachable panic | `format.rs`: the ten day bytes are now checked as bytes (`all_digits(&bytes[..4])`, `bytes[4] == b'-'`, …) before any `&text[..]` slice, so every index used is a character boundary. Proven: reverting the check makes the new test panic with `end byte index 10 is not a char boundary; it is inside 'é'` on `2026-11-1é`. |
| `null.text()` called twice per NULL cell | `grid.rs`: `let null_text = view.formats.null.text();` next to `types`, used in the cell loop. |
| `NullDisplay::entry` duplicates `text` | `entry` is now `match self { Empty => "empty", _ => self.text() }`. |
| three copy-pasted submenu loops in `show_grid_preferences` | one free helper `choices<T: Copy + PartialEq>(ui, value, all, entry) -> bool` (draws every entry even after a click — `.any()` would stop the menu halfway) and three small methods `show_number_formats` / `show_date_formats` / `show_null_display`. Side effect worth knowing: each submenu now takes a fresh copy of `self.preferences`, so two choices made while the `Grid` menu stays open no longer overwrite each other — they used to share one stale copy. |
| `ColumnType::parse` allocates a lowercase `String` per column | `parse` matches with `eq_ignore_ascii_case` against `const` type-name arrays (`INTEGER_TYPES`, `DECIMAL_TYPES`, …); no allocation. `column_widths`/`show_grid` already skipped the whole per-column parse while `formats.is_canonical()`, so a file export never parses. |
| single-cell Ctrl+C allocates twice | `copy_shortcut` matches the `Cow`: the format's own `String` when it rebuilt the cell, one copy otherwise. |

## test-coverage

| gap | test |
|---|---|
| 1 `ensure_widths` / `width_formats` | `a_format_switch_resamples_the_widths_of_the_grid_on_screen` (app): samples, picks `1.234,56`, asserts `app.width_formats.numbers == Dot` and the number column's width grew. Mutation-checked: commenting out the `clear()` fails it (`[[57.41, 82.01]]` against `[[57.41, 82.01]]`). |
| 2 `column_widths` with a non-default format | `a_width_measures_the_formatted_text_and_the_text_drawn_for_null`: Dot gives the `bigint` column 9 characters where the arena holds 7 (default still 7), `∅` gives a NULL column 1, `empty` leaves the header's width. Mutation-checked: measuring the canonical text fails it. |
| 3 single-cell copy, row copy, `row_tsv` | `a_single_cell_copies_the_chosen_format_and_null_copies_an_empty_field` (all three NULL choices, picked cell of a `bigint` and of a `date`, NULL copies `""`) and `the_row_copy_uses_the_formats_and_row_tsv_follows_them` (Ctrl+Shift+C row = `row_tsv(.., formats)`). Mutation-checked: dropping `display` from the single-cell branch fails it. |
| 4 `empty` never drawn or copied | `the_chosen_null_text_is_drawn_and_empty_draws_nothing` (grid: `NULL` and `∅` drawn, `empty` draws neither) and the menu test now picks `empty` and asserts no `NULL`/`∅` text is drawn while `1.234.567` stays; the saved value is `NullDisplay::Empty`. |
| 5 formats independent | `a_number_format_leaves_dates_alone_and_a_date_format_leaves_numbers_alone`: Dot + Iso leaves a `date` ISO, leaves `time` and a text column alone, still groups a `decimal`; a date-only format borrows the text of a number column. |
| 6 grouping edges | extended the sign/short test: `123456`→`123.456`, `100000`→`100.000` (head 0), `123`, `1000`, `-0.5`→`-0,5`, `0.5`, `Comma` + `-1234`→`-1,234`, and `1234.` stays `1234.` — a point with nothing behind it no longer grows a trailing separator (fixed in `number`). |
| 7 malformed day text | `a_date_column_holding_anything_else_is_drawn_as_it_came`: `""`, `2026`, `2026-11`, `abc`, `2026-11-1é` drawn as they came; `0001-01-01`→`01/01/0001`. |
| 8 type mapping | `every_server_type_maps_to_the_kind_of_column_it_is`: one table over `int/Int/tinyint/smallint/bigint`, `numeric(10,2)`, `DECIMAL(18,4)`, `money`, `smallmoney`, `float`, `real`, `date`, `datetime`, `datetime2(7)`, `smalldatetime`, `datetimeoffset`, `time`, `long`, `unsigned_long`, `double`, `half_float`, `scaled_float(10)`, `date_nanos`, `bit`, `NVarChar`, `uniqueidentifier`, `""`. The duplicate `money` assert in the grouping test is gone. |
| 9 real DB text | the date test now uses exactly what `model::cell` writes: `2026-11-09`, `2026-11-09 13:45:00.123` (`datetime`), `2026-11-09 13:45` (`smalldatetime`), `2026-11-09 14:45:00.5000000 +01:00` (`datetimeoffset`, the string `datetimeoffset_prints_its_offset` asserts), `13:45:00.1234567` (`time`), plus the ES form `2026-11-16T14:03:00Z` → `16/11/2026T14:03:00Z`. |
| 10 guard with formats | `the_plain_copy_groups_a_negative_number_and_never_guards_a_number`: `copy_tsv` with Dot writes `-1.234` in the `int` column and `-1234` in the `nvarchar` one, no apostrophe. The guard-with-format combination itself is not reachable: `copy_tsv` writes with `ExportOptions::default()` (no guard) and `export_with` is the only caller that turns the guard on, always with the default format — testing it would mean testing the private `write_tsv`. The guard on canonical text stays covered by `formula_guard_prefixes_formula_cells_but_not_numbers`. |
| 11 unknown stored values | the settings round-trip now also writes `dates = 'mm/dd'` and `null = 'nil'` and asserts `cell_format() == CellFormat::default()`. |
| 12 perf numbers | below, and `.kanban/architecture.md` now carries the signatures Y-30 changed (`column_widths`, `row_tsv`, `GridView.formats`, `copy_tsv`) plus a `model/format.rs` block. |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
FMT OK, clippy clean under `-D warnings`, **1711 lib tests + all integration suites pass**, 0 failed
(8 tests added this round). The release-only sort bench was not touched.

Live SQL suite: not run — no query, no `sql/`, no `db/` change.

Release bench, `PERF_RUNS=150 cargo run --release --example perf_frames` (the grid scenarios draw the
default format, which is what AC6 asks about; the default path takes the `is_canonical()` branch):

| scenario | n | median | p95 | max | budget | |
|---|---|---|---|---|---|---|
| grid_wide_scroll | 100 000 × 200 | 1.95 ms | 2.06 | 2.42 | 8.0 | ok |
| grid_wide_hscroll | 100 000 × 200 | 1.64 ms | 1.88 | 2.03 | 8.0 | ok |
| grid_big_cells | 50 | 2.10 ms | 2.21 | 2.46 | 16.0 | ok |
| app_idle_1m | 1 000 000 | 0.21 ms | 0.22 | 0.25 | 16.0 | ok |

Same numbers as round 1 (1.9–2.1 ms), i.e. within noise of the pre-card grid — well inside 5%.

## Left open

1. **`Copy ▸ Tab-separated` (the whole set) stays canonical.** The card names the plain copy as
   "Ctrl+C TSV", and that is what applies the formats (block, single cell, row, `row_tsv`). The menu
   entry next to `Copy ▸ CSV / JSON / INSERT` goes through `copy_set` → `export`, so it writes the
   canonical text. If the owner wants the menu's TSV entry to read like the grid, it is one call
   (`copy_tsv` there instead of `export` for `Format::Tsv`) plus one test — say the word.
2. A NULL cell copies an empty field whatever the grid draws, and the cell viewer still shows the raw
   value (out of scope per the card).
3. Widths are re-sampled on a format switch; a column the user dragged keeps its dragged width, as
   before.

KANBAN-DONE Y-30
