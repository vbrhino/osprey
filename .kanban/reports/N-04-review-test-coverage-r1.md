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
KANBAN-DONE N-04
