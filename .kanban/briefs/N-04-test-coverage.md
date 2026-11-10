# Review brief N-04 — facet: test-coverage

You review ONE facet of card N-04. You do not fix anything; you do not commit.

## The card
## Story

As the read-only gate, I want a T-SQL token stream without comments, where strings and quoted identifiers are single tokens, so that a keyword inside a string or a comment can neither hide nor fake a statement.

## Scope

- `src/sql/lex.rs`: `TokenKind`, `Token`, `LexError`, `tokenize`, tests

## Out of scope

- any rule about what is allowed (N-05)
- `GO` handling (batches are split before)
- changes to `batch.rs`

## Acceptance criteria

- [ ] `--` comments run to the end of the line; `/* */` comments nest (`/* a /* b */ c */` is one comment); neither yields a token
- [ ] `'it''s'` and `N'x'` are one `String` token each (text includes the quotes and the `N`)
- [ ] `[a]]b]` and `"a""b"` are one `QuotedIdent` token each
- [ ] `@x` and `@@ROWCOUNT` are `Variable`; `#tmp`, `##g`, `dbo`, `sp_help`, `SELECT` are `Word`
- [ ] `42`, `3.14`, `1e5`, `0x1F` are `Number`; `;` is `Semicolon`; every other non-space char is a one-char `Punct`
- [ ] an unterminated string, quoted identifier or block comment is an error, not a token
- [ ] word characters are Unicode alphanumerics plus `_ # $ @` (after the first char)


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

# N-04 review — test-coverage, round 1

Method: read `git diff build...HEAD` (only `src/sql/lex.rs`), ran `cargo test -q lex` (12 pass), then made one-line mutations on a scratch copy of `lex.rs`. A mutation that leaves all 12 tests green is a gap. Sanity check: removing the `@` arm fails 2 tests.

## Findings

- `src/sql/lex.rs:322-334` `numbers_stop_before_the_next_word`: the test name and the doc at `:134-135` say a number "can never run into a word that follows it", but every number in the input is followed by a space. **Survives:** decimal scan `is_ascii_digit() || '.'` → `is_alphanumeric() || '.'`; hex scan `is_ascii_hexdigit` → `is_alphanumeric`. For the gate this means `1DELETE` or `0x1Fdrop` could become one `Number` and hide a keyword. Add adjacent cases, e.g. `1e5x`, `0x1Fg`, `42SELECT`, `3.14AS`. Each should split into `Number` + `Word`.
- `src/sql/lex.rs:245-252` comment coverage: no test puts another construct's opener inside a comment. **Survives:** handling `--` inside a block comment (`/* -- */ SELECT` would then swallow the `*/` and hide `SELECT`), and treating `'` as opening a string inside a block comment (`/* don't */ SELECT 1` would hide `SELECT` or give `UnterminatedString`). The reverse case, `/*` inside a `--` comment (`-- /*\nSELECT 1`), is also untested. These are exactly the "keyword inside a comment hides or fakes a statement" cases from the story. Add one test for each direction.
- `src/sql/lex.rs:374-390` `words_and_variables_take_unicode_letters`: AC7 asks for Unicode word characters, but every bare word in the test starts with an ASCII letter (`cödé_1`). `[Ünïcode]` is a `QuotedIdent`, so it never touches the word rules. **Survives:** `is_word_start` → `is_ascii_alphabetic`, which splits `éa` into `Punct é` + `Word a`. **Survives:** `is_word_continue` alphanumeric → alphabetic plus ASCII digits only, so non-ASCII digits break off. Add a word that starts with a non-ASCII letter (e.g. `été`) and one that contains a non-ASCII digit (e.g. `x٣`).
- `src/sql/lex.rs:362-372` `unterminated_constructs_are_errors`: two AC6 edges are untested. (1) A quoted run that ends in a doubled closer: `'abc''` and `[a]]` must be errors, not a closed token. (2) An outer block comment that never closes: `/* a /* b */ SELECT 1` must be `UnterminatedComment`; today a counter bug in the closing direction would be caught only indirectly. Both mark the line between "safe to judge" and "token runs to EOF" for the gate.
- `src/sql/lex.rs:101` and `:105-106`: there are code paths with no test at all. **Survives:** dropping the lowercase `n'x'` prefix; dropping the leading-dot number branch (`.5`); dropping exponent-sign handling (`1e-5`, `1.5E+3`). Each needs one assertion, or the branch should be removed if it is not wanted.
- `src/sql/lex.rs:231-243`: there is no `--` comment that runs to end of input without a newline (`SELECT 1 -- x`). That is the most common form at the end of a pasted script. One assertion is enough.

## Not findings

The existing 12 tests each catch a distinct plausible bug. `token_text_is_the_input_slice` duplicates the text checks, but it is the only test with `\t` and `\r\n` whitespace.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
