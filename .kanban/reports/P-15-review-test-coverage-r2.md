# P-15 review — test-coverage, round 2

Re-review at HEAD 56212a7 (delta e944677..HEAD, `src/ui/complete.rs` only). fmt, clippy `-D warnings` pass; `cargo test --lib ui::complete`: 16 passed, 1 ignored; ignored perf test passes in release.

Mutation probes in a scratch copy (not the worktree); each broke exactly one test:
- `depth == 0` dropped in `scan_tables` → `a_comma_outside_a_from_list_does_not_switch_to_tables` fails
- newline check dropped in `in_line_comment` → `completion_resumes_after_a_line_comment` fails
- `]]` escape step reverted in `open_before` → `identifier_at_folds_an_escaped_closer` fails
- `schema.name` label match dropped in `object_class` → `a_word_opening_with_a_bracket_still_filters` fails
- case-sensitive alias compare → `keywords_and_aliases_are_matched_without_case` fails

## Round-1 findings

1. Comma-joined FROM table: fixed. `a_comma_joined_table_is_a_reference_too` covers JOIN and `,` with two tables (`l.` → `["line_id"]` only, so a `named` that returns every table fails) and the "elsewhere" list with columns of both tables.
2. Word opening with `[`/`"`: fixed. `[sal`, `[`, `"sal`, `[ord`, with the range covering the quote. The new `scanned` fallback and `object_class` are covered by the same test.
3. Comma outside a FROM list: fixed. All three inputs asserted, plus `recorded` first for the column list.
4. Resumed line comment: fixed.
5. Char range and cursor mid-text: fixed (`N'café'` before the cursor, text after it).
6. Escaped closer and comment: fixed. Every cursor position in `[a]]b].[c]` is checked, plus line and block comment cases. Covers the `quoted_before` → `quoted_after` change too.
7. Perf load: fixed. Times the "elsewhere" case with substring filter and two tables, and a `c.` case.
8. Case: fixed (lowercase `from`, alias `L` used as `l.`).

No new defects in the delta for this facet.

VERDICT: accept
KANBAN-DONE P-15
