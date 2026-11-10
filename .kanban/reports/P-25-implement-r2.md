# P-25 implement r2

## Changed

`src/ai/context.rs` only (+212 / −93, commit `ed082b4`).

**Code**
- `render` — `## Database` is now also written when only `read_only` is known (architecture review's
  cheap fix): the read-only state no longer disappears when neither `DbKey` nor environment is set.
- `result_mark` — `map_or_else` instead of `map(..).unwrap_or_else(..)`, separator built with
  `vec!["---"; n].join("|")` (code-guidelines minors).

**Tests** — 15 → 19, one per review finding:
- case-insensitivity: `names_match_whatever_case_they_are_written_in` — `FROM Orders JOIN Sales.Orders
  JOIN CUSTOMERS JOIN ORDERS` against a `SALES`/`DBO`/lower-case catalog; pins name match, schema
  match, dbo-first sort and no duplicate.
- truncation note: `rows_and_cells_are_cut_to_their_limits` now renders the 60-row summary and asserts
  `\n(50 of 60 rows)\n`; new `a_result_that_fits_says_nothing_about_its_rows` asserts a 50-row result
  carries no such line.
- section order: `render_keeps_section_order_stable` replaced by `render_of_a_whole_session`, an exact
  golden of the six-section render (order, content, fences, blank-line separators at once).
- `schema_line` branches: new `every_kind_of_object_is_described` — VIEW, FUNCTION, PROCEDURE, a
  column-less routine (no `()`), a column with empty `detail`.
- privacy test: dropped the `ConnConfig` fixture and the `!contains` loop that could not fail; the
  comment now says the input type is the guard and the exact render is the proof.
- blank inputs: `render_omits_empty_sections` extended with `selection: Some("  ")`,
  `last_error: Some("\n")`, and a whitespace-only `sql` (renders `""`).
- cut boundary: new `a_cell_is_cut_after_two_hundred_characters` — 200 chars stay intact, 201 get `…`.
- minors: `[a]]b].[c]` and `"dbo"."orders"` in `bracketed_and_quoted_names_match_their_object`
  (doubled `]`, doubled `"`, double-quoted idents); `\r\n` and lone `\r` in the escape test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; `356 passed; 0 failed; 3 ignored` (lib, 19 in `ai::context`),
`2 passed` integration, `43 ignored` live tests. `cargo fmt --check` clean. Not pushed.

## Mutation check (each new test made to fail, then reverted)

name match `==` → case test fails · dbo sort removed → 2 fail · VIEW→"TABLE" · parens for a
column-less routine · empty `detail` branch · blank `selection` filter removed · cut at 199 ·
truncation note removed · row cap removed · `include_rows` ignored · dotted chain broken ·
`]]` unquote removed · line-break folding removed · `## Database` condition back to
db/env-only · blank line between sections removed · selection fenced as text · blank `sql` renders a
section.

## Left open

- The dedup comparison (`eq_ignore_ascii_case` on schema+name) is the one mutation no fixture kills:
  it compares two catalog rows against each other, and `catalog_query` never returns one object under
  two spellings. Matching stays case-insensitive end to end (default SQL Server collation); no test
  added for it.
- Architecture's non-blocking note: the 185-line `RESERVED` table belongs in `sql/` (e.g.
  `sql::lex::is_reserved`) once P-15 lands, shared with the completion engine. Outside this card's
  one-file boundary.
- Code-guidelines' `close_chain` clones: left as is, harmless at SQL sizes.

KANBAN-DONE P-25
