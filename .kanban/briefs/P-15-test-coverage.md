# Review brief P-15 — facet: test-coverage

You review ONE facet of card P-15. You do not fix anything; you do not commit.

## The card
## Story

As a user typing SQL, I want table, column and keyword suggestions from the real catalog, so that I write correct names without looking them up.

## Scope

- `src/ui/complete.rs`: `Candidate`, `complete`, `identifier_at`, tests

## Out of scope

- the popup (P-16)

## Acceptance criteria

- [ ] after `FROM`, `JOIN`, `UPDATE`, `INTO` (also after `,` in a FROM list): tables and views, `schema.name` inserted as `[schema].[name]` unless the schema is `dbo` (then `[name]`)
- [ ] after `x.` where `x` is an alias (`FROM t x`, `FROM t AS x`) or a table name in the statement: the columns of that table, in column order
- [ ] elsewhere: columns of the tables in the statement's FROM/JOIN, then tables, then T-SQL keywords
- [ ] the word before the cursor filters: case-insensitive prefix matches first, then substring; the returned range is that word, so accepting replaces it
- [ ] inside a string or comment: no candidates
- [ ] `identifier_at` returns `(Some("s"), "t")` for `[s].[t]` and `s.t`, `(None, "t")` for `t`, with the cursor anywhere in it
- [ ] 1 000 objects × 20 columns: `complete` runs in < 2 ms (release; test with a timing assert behind `#[ignore]`)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-15 review — test-coverage, round 1

Reviewed `src/ui/complete.rs` at HEAD e944677. fmt, clippy and `cargo test --lib ui::complete` pass: 9 passed, 1 ignored. I ran the probes below in a scratch copy, not in the worktree.

## Findings

1. `src/ui/complete.rs:827` (`after_a_dot_…`) and `:255` (`references`): **defect, no test.** Every alias test has exactly one table in FROM.
   - `SELECT * FROM orders o, sales.lines l WHERE l.` returns the "elsewhere" list (orders columns, tables, keywords), not `line_id`. `references` only starts a reference after FROM/JOIN/UPDATE/INTO, so a table after a FROM-list `,` is never registered. Its alias does not resolve, and its columns are missing from the "elsewhere" list too.
   - This breaks AC 2 (`FROM t x`) and AC 3 (columns of the tables in FROM) for comma lists.
   - Since no test has two tables, a `named` that returned every table in the statement would also pass.
   - Needed: a test with two tables (`FROM orders o JOIN sales.lines l … l.` → `["line_id"]`, and the same with `,`), plus an "elsewhere" test showing the columns of both tables.
2. `src/ui/complete.rs:476` (`word_before`) and `:36–43`: **defect, no test.** `SELECT * FROM [sal` and `SELECT * FROM [` return no candidates.
   - The search word includes the `[`, so no name matches.
   - `UnterminatedIdent` also clears the tokens, so the FROM trigger is lost.
   - AC 4 (the word before the cursor filters, and accepting replaces it) has no test for a word that starts with `[` or `"`, even though `word_before` handles that case on purpose.
   - Needed: `FROM [sal` → `[sales].[lines]`, `[sales].[recent]`, with the range covering `[sal`.
3. `src/ui/complete.rs:778`: the comment above the test says "a `,` inside a column list is not a FROM list", but the test types `INSERT INTO orders (` and has no comma.
   - If the `depth == 0` check in `in_table_list` (`:333`) were removed, `INSERT INTO orders (recorded, ` and `WHERE x IN (1, ` would offer tables, and no test would fail.
   - `SELECT a, ` (a comma with no FROM before it) is also untested.
   - Needed: assert that tables are not first after those three inputs.
4. `src/ui/complete.rs:873` (`inside_a_string_or_comment…`): there is no test that completion resumes after a line comment ends.
   - Removing the newline check in `in_line_comment` (`:465`) would make `-- c\nSELECT * FROM ` return nothing, and every test would still pass.
   - Needed: a `-- c\nSELECT * FROM ` case that expects tables.
5. `src/ui/complete.rs:814` (`the_word_before…`): the range is checked with `&sql[range]` on ASCII-only text and with the cursor at the end of the text.
   - A range in bytes instead of chars would pass, though the doc promises chars.
   - So would a range that ignores text after the cursor.
   - Both work today (I probed them), but no test would catch a regression.
   - Needed: one case with non-ASCII text before the cursor (e.g. `N'café'`) and one with the cursor mid-text.
6. `src/ui/complete.rs:897` (`identifier_at_splits…`): `[a]]b].[c]` with the cursor at 2 returns `(None, "a]")` instead of `(Some("a]b"), "c")`.
   - `open_before` (`:519`) treats the `]]` escape as a closing bracket.
   - The AC says "cursor anywhere in it". The doc comments promise that doubled closers are folded, but no test covers them.
   - `identifier_at` inside a comment is also untested; only the string case is.
7. `src/ui/complete.rs:929` (performance test): it times `SELECT * FROM ` with an empty filter. That path never reads a column and never runs the substring scan.
   - The AC's "× 20 columns" load is not exercised.
   - A slow column path or substring path would not show up. Today they take about 35–80 µs in release.
   - Needed: also time an "elsewhere" case with a substring filter and several FROM tables, e.g. `… FROM table_1 a, table_2 b WHERE umn_1`, and a `c.` case.
8. Minor, `:765` and `:827`: every test uses uppercase keywords and an alias in the same case as its use. A case-sensitive comparison in `is_table_word` or `Reference::names` would pass. One lowercase `from` case and one `O` … `o.` case would cover both.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
