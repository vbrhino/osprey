# P-15 — Completion engine from the catalog

You implement card P-15 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-15-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/complete.rs` as in `.kanban/architecture.md`.

## Constraints
- Tokenize with `crate::sql::lex::tokenize` on the text up to the cursor (strings/comments come from the
  lexer: an unterminated string at the cursor means "inside a string").
- The statement = tokens since the last `;` or batch start; aliases from `FROM/JOIN <name> [AS] <alias>`.
- Keywords: a `const` slice of ~60 common T-SQL keywords.

## Boundaries
Only `src/ui/complete.rs`.

## Acceptance criteria
- [ ] after `FROM`, `JOIN`, `UPDATE`, `INTO` (also after `,` in a FROM list): tables and views, `schema.name` inserted as `[schema].[name]` unless the schema is `dbo` (then `[name]`)
- [ ] after `x.` where `x` is an alias (`FROM t x`, `FROM t AS x`) or a table name in the statement: the columns of that table, in column order
- [ ] elsewhere: columns of the tables in the statement's FROM/JOIN, then tables, then T-SQL keywords
- [ ] the word before the cursor filters: case-insensitive prefix matches first, then substring; the returned range is that word, so accepting replaces it
- [ ] inside a string or comment: no candidates
- [ ] `identifier_at` returns `(Some("s"), "t")` for `[s].[t]` and `s.t`, `(None, "t")` for `t`, with the cursor anywhere in it
- [ ] 1 000 objects × 20 columns: `complete` runs in < 2 ms (release; test with a timing assert behind `#[ignore]`)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.

## Rework (overseer, 2026-11-10): your code is on branch `kanban/P-15`

Rounds 2 and 3 timed out. A partial rewrite that deleted the test module was discarded; start from the committed code.

Overseer: the code-guidelines round-1 findings (allocation and style nits) are overruled; the card has its
performance test and that is the bar. Fix only the test-coverage findings below.

How to work: small targeted edits to `src/ui/complete.rs`. Never rewrite the file, never delete or rename an
existing test. Commit after each fixed finding so a timeout keeps the progress.

### test-coverage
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





## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# P-15 review — code-guidelines (r2)

Re-review of the r1 findings against HEAD 56212a7 (`src/ui/complete.rs`). Later commits only added behaviour/tests; none of the r1 findings was addressed.

## Must fix (still open)

- `src/ui/complete.rs:221` + `:54` — `trigger` still calls `named(..)` just for `.is_empty()`, then `complete` calls it again: two catalog scans + a throwaway `Vec` per keystroke. Return the objects in `Trigger::Columns` or use `any`.
- `src/ui/complete.rs:196-204` — `statement` still takes the `Vec` by value and returns `tokens[since..].to_vec()`: a second allocation + copy. Take `&[Token]` and return the sub-slice (or `drain(..since)`).
- `src/ui/complete.rs:497`, `:559`, `:582` — the backward `while let Some(ch) = text[..start].chars().next_back()` word scan is still written three times (`word_before`, `part_before`, `word_around`; `open_before` at `:540` is a fourth variant). Extract one `word_start(text, index)`.

## Should fix (still open)

- `src/ui/complete.rs:229` — `Trigger::Objects(Some(object.schema.clone()))` clones an owned `String`; hold `Option<&'a str>`.
- `src/ui/complete.rs:515-522` — `unquote` always allocates (`to_string`, `format!`, `replace`); return `Cow<'_, str>`.
- `src/ui/complete.rs:36` — `scanned` still tokenizes before/independent of the comment path only partly: the comment check now precedes it (`:33`), so that part is fixed; the rest of `should fix` below stands.
- `src/ui/complete.rs:215-236` — `if last.kind == Punct && last.text == "."` chains and `*tokens.get(tokens.len().checked_sub(2)?)?` still not a `match` / slice pattern.
- `src/ui/complete.rs:160` — `Match::candidate(&self)` still called only on consumed values (`:76`); take `self`.

## Fixed

- Comment early return before `tokenize` (r1 `:32-35`): now `in_line_comment` is checked at `:33` before `scanned`.




