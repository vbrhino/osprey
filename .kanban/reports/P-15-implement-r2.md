# P-15 implement — round 2 (rework: test-coverage findings)

Branch `kanban/P-15`, only `src/ui/complete.rs` touched. Started from the committed code at `e944677`;
no test deleted or renamed, targeted edits only.

## Commits

| commit | what |
| --- | --- |
| `d71f185` | fix 1: a table after a `,` of a FROM list is a reference too |
| `e5f745d` | fix 2: a word opening with `[` / `"` filters on the name behind the quote |
| `56212a7` | fixes 3–8 + tests; scratch probe removed |

## Code changes (`src/ui/complete.rs`)

- **1 — comma-joined tables were never registered.** `references` + `in_table_list` merged into one
  walker `scan_tables(tokens) -> (Vec<Reference>, bool)`: it tracks the open FROM list and the
  parenthesis depth, so a name after a `,` at the depth of that list becomes a `Reference` (with its
  alias), and the second return value tells `trigger` whether the statement ends in an open FROM list
  (`trigger` now takes `table_list: bool`; `in_table_list` is gone).
  `SELECT * FROM orders o, sales.lines l WHERE l.` → `line_id`; the "elsewhere" list now carries the
  columns of both tables.
- **2 — a word opening with `[` or `"`.** The filter needle drops the opening quote
  (`strip_prefix(['[', '"'])`), while the returned range still covers `[sal` so accepting replaces it.
  New `scanned(text, &word)`: an `UnterminatedIdent` at the cursor is the word being completed, so the
  tokens before it are re-scanned and the `FROM` trigger survives. `objects_in` now filters through
  `object_class`, which also matches the `schema.name` the popup shows — `FROM [sal` →
  `[sales].[lines]`, `[sales].[recent]`.
- **6 — escaped closers.** `quoted_after` steps over both halves of a doubled closer instead of
  re-reading the second half as a candidate closer; `open_before` does the same scanning back;
  `quoted_before` returns the run from the opener it found (`quoted_after(text, at)`) so a cursor
  between the two halves of an escape still lands in the run.
  `identifier_at("[a]]b].[c]", c)` → `(Some("a]b"), "c")` for every cursor 0..=10 (was `(None, "a]")`
  at 2, `(None, "b")` at 4).

Findings 3, 4, 5, 7, 8 were behaviour-correct but untested: tests only, no code change.

## Tests added (7) / extended (2)

| finding | test |
| --- | --- |
| 1 | `a_comma_joined_table_is_a_reference_too` — `l.` after JOIN and after `,` → `["line_id"]`; elsewhere list starts with the columns of both tables |
| 2 | `a_word_opening_with_a_bracket_still_filters` — `[sal`, `[`, `"sal`, `[ord`, range = the whole word incl. the quote |
| 3 | `a_comma_outside_a_from_list_does_not_switch_to_tables` — `INSERT INTO orders (recorded, `, `WHERE x IN (1, `, `SELECT a, ` keep the columns/tables/keywords list |
| 4 | `completion_resumes_after_a_line_comment` — `-- ord\nSELECT * FROM ` → tables |
| 5 | `the_range_counts_chars_and_ends_at_the_cursor` — `N'café'` before the cursor, text after it; range asserted as `cursor-3..cursor` in chars |
| 6 | `identifier_at_folds_an_escaped_closer` (all cursors) + comment cases added to `identifier_at_splits_schema_and_name` (line and block comment → `None`) |
| 7 | perf test now times three cases: `SELECT * FROM `, `… FROM table_1 a, table_2 b WHERE umn_1` (columns + substring) and `… FROM table_1 c WHERE c.` |
| 8 | `keywords_and_aliases_are_matched_without_case` — lowercase `from`, alias `L` used as `l.` |

Each fix was mutation-checked: reverting it (comma branch, depth check, quote strip, ident fallback,
newline check, char range, escaped-closer handling, the two case-insensitive comparisons, the label
filter, `named` ignoring its qualifier) fails at least one test — all ten mutations caught.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; `cargo test -q` → 306 passed, 0 failed, 4 ignored (+ 22 ignored live tests,
2 integration). Ignored perf test in release:
`cargo test --release --lib ui::complete -- --ignored` → 1 passed; measured best of 20 runs:
`SELECT * FROM ` 13.1 µs, substring case 14.4 µs, `c.` case 13.9 µs (bar 2 ms).

## Left open

- Nothing on the card's acceptance criteria. The object filter now also matches the `schema.name`
  label (needed for `FROM [sal`); P-16 shows those labels, so the filter and the popup agree.
- Scratch files (`examples/probe_p15.rs`, `mutate.py`) were used to probe and mutation-test; both are
  out of the tree now. `examples/probe_p15.rs` was briefly committed in `d71f185` and deleted in
  `56212a7` — the final tree has no scratch file.

KANBAN-DONE P-15
