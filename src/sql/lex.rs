//! T-SQL tokens outside comments and whitespace, borrowed from the input.

use std::iter::Peekable;
use std::str::CharIndices;

/// The kind of a token; whitespace and comments never reach the token stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    /// Unquoted name or keyword: `SELECT`, `dbo`, `#tmp`, `sp_help`.
    Word,
    /// `[bracketed]` or `"double quoted"` name, quotes included.
    QuotedIdent,
    /// `@name` or `@@name`, leading `@` included.
    Variable,
    /// `'literal'`, quotes included, `N'…'` including its prefix.
    String,
    /// Numeric literal, `0x…` included.
    Number,
    /// `;`, the only statement separator T-SQL has.
    Semicolon,
    /// Any other single character.
    Punct,
}

/// A token together with the exact slice of the input it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token<'a> {
    /// What the token is.
    pub kind: TokenKind,
    /// The input slice, quotes included for strings and quoted identifiers.
    pub text: &'a str,
}

/// A construct that starts and never ends, so the script cannot be judged safely.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LexError {
    /// `'…` without its closing quote.
    #[error("unterminated string")]
    UnterminatedString,
    /// `[…` or `"…` without its closing quote.
    #[error("unterminated quoted identifier")]
    UnterminatedIdent,
    /// `/* …` without its `*/`.
    #[error("unterminated block comment")]
    UnterminatedComment,
}

/// Splits `sql` into tokens: whitespace separates them, comments are skipped, and every token borrows
/// its text from `sql`.
pub fn tokenize(sql: &str) -> Result<Vec<Token<'_>>, LexError> {
    let mut chars = sql.char_indices().peekable();
    let mut tokens = Vec::new();
    while let Some((start, ch)) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if let Some((kind, end)) = scan(&mut chars, start, ch)? {
            tokens.push(Token {
                kind,
                text: &sql[start..end],
            });
        }
    }
    Ok(tokens)
}

/// Scans the token that starts at `start` with the already consumed `ch`, returning its kind and the
/// byte index just after it, or `None` when `ch` opened a comment.
fn scan(
    chars: &mut Peekable<CharIndices<'_>>,
    start: usize,
    ch: char,
) -> Result<Option<(TokenKind, usize)>, LexError> {
    let after = start + ch.len_utf8();
    match ch {
        '\'' => Ok(Some((
            TokenKind::String,
            scan_quoted(chars, '\'', LexError::UnterminatedString)?,
        ))),
        '"' => Ok(Some((
            TokenKind::QuotedIdent,
            scan_quoted(chars, '"', LexError::UnterminatedIdent)?,
        ))),
        '[' => Ok(Some((
            TokenKind::QuotedIdent,
            scan_quoted(chars, ']', LexError::UnterminatedIdent)?,
        ))),
        '@' => Ok(Some((
            TokenKind::Variable,
            eat_while(chars, is_word_continue, after),
        ))),
        ';' => Ok(Some((TokenKind::Semicolon, after))),
        '/' if eat(chars, '*') => {
            skip_block_comment(chars)?;
            Ok(None)
        }
        '-' if eat(chars, '-') => {
            skip_line_comment(chars);
            Ok(None)
        }
        'N' | 'n' if eat(chars, '\'') => Ok(Some((
            TokenKind::String,
            scan_quoted(chars, '\'', LexError::UnterminatedString)?,
        ))),
        c if c.is_ascii_digit()
            || (c == '.' && chars.peek().is_some_and(|&(_, d)| d.is_ascii_digit())) =>
        {
            Ok(Some((TokenKind::Number, scan_number(chars, after, c))))
        }
        c if is_word_start(c) => Ok(Some((
            TokenKind::Word,
            eat_while(chars, is_word_continue, after),
        ))),
        _ => Ok(Some((TokenKind::Punct, after))),
    }
}

/// Consumes a quoted run whose opening quote is already consumed and whose closing quote is `close`,
/// where a doubled `close` counts as one character inside; returns the index after the closing quote.
fn scan_quoted(
    chars: &mut Peekable<CharIndices<'_>>,
    close: char,
    unterminated: LexError,
) -> Result<usize, LexError> {
    while let Some((index, ch)) = chars.next() {
        if ch == close && !eat(chars, close) {
            return Ok(index + ch.len_utf8());
        }
    }
    Err(unterminated)
}

/// The byte index just after a numeric literal that started with `first` and reaches `end` so far.
/// A number ends at anything that is not a digit, `.`, an exponent, or the hex part of `0x…`, so it
/// can never run into a word that follows it.
fn scan_number(chars: &mut Peekable<CharIndices<'_>>, mut end: usize, first: char) -> usize {
    if first == '0' && chars.peek().is_some_and(|&(_, c)| c == 'x' || c == 'X') {
        end = bump(chars, end);
        return eat_while(chars, |c| c.is_ascii_hexdigit(), end);
    }
    end = eat_while(chars, |c| c.is_ascii_digit() || c == '.', end);
    if chars.peek().is_some_and(|&(_, c)| c == 'e' || c == 'E') {
        end = bump(chars, end);
        if chars.peek().is_some_and(|&(_, c)| c == '+' || c == '-') {
            end = bump(chars, end);
        }
        end = eat_while(chars, |c| c.is_ascii_digit() || c == '.', end);
    }
    end
}

/// Consumes the rest of a `--` comment, stopping before the newline that ends it.
fn skip_line_comment(chars: &mut Peekable<CharIndices<'_>>) {
    while chars.peek().is_some_and(|&(_, c)| c != '\n') {
        chars.next();
    }
}

/// Consumes a block comment whose `/*` is already consumed, descending into nested ones.
fn skip_block_comment(chars: &mut Peekable<CharIndices<'_>>) -> Result<(), LexError> {
    let mut open = 1;
    while let Some((_, ch)) = chars.next() {
        match ch {
            '/' if eat(chars, '*') => open += 1,
            '*' if eat(chars, '/') => open -= 1,
            _ => {}
        }
        if open == 0 {
            return Ok(());
        }
    }
    Err(LexError::UnterminatedComment)
}

/// Consumes the next character when it is `expected`.
fn eat(chars: &mut Peekable<CharIndices<'_>>, expected: char) -> bool {
    if chars.peek().is_some_and(|&(_, c)| c == expected) {
        chars.next();
        true
    } else {
        false
    }
}

/// Consumes the next character, returning the byte index just after it, or `end` at the end of input.
fn bump(chars: &mut Peekable<CharIndices<'_>>, end: usize) -> usize {
    match chars.next() {
        Some((index, ch)) => index + ch.len_utf8(),
        None => end,
    }
}

/// Consumes characters while `accept` holds, returning the byte index just after the last one.
fn eat_while(
    chars: &mut Peekable<CharIndices<'_>>,
    accept: impl Fn(char) -> bool,
    mut end: usize,
) -> usize {
    while let Some(&(index, ch)) = chars.peek() {
        if !accept(ch) {
            break;
        }
        chars.next();
        end = index + ch.len_utf8();
    }
    end
}

/// First character of a word: a Unicode letter, `_` or `#`.
fn is_word_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || ch == '#'
}

/// Character after the first in a word or variable: a Unicode alphanumeric or `_ # $ @`.
fn is_word_continue(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '#' | '$' | '@')
}

#[cfg(test)]
mod tests {
    use super::{LexError, Token, TokenKind, tokenize};

    fn scanned(sql: &str) -> Vec<(TokenKind, &str)> {
        tokenize(sql)
            .unwrap()
            .iter()
            .map(|t| (t.kind, t.text))
            .collect()
    }

    // A -- comment hides the rest of its line and ends at its newline, quotes and all.
    #[test]
    fn line_comment_hides_the_keyword_on_its_line() {
        assert_eq!(
            scanned("SELECT 1 -- don't DELETE t\nFROM t"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::Number, "1"),
                (TokenKind::Word, "FROM"),
                (TokenKind::Word, "t"),
            ]
        );
    }

    // A nested block comment closes at the outer */ only, so its inner */ ends nothing.
    #[test]
    fn block_comments_nest() {
        assert_eq!(
            scanned("/* a /* DELETE */ b */ SELECT 1"),
            [(TokenKind::Word, "SELECT"), (TokenKind::Number, "1"),]
        );
    }

    // A doubled apostrophe stays inside the string instead of ending it.
    #[test]
    fn doubled_apostrophe_stays_inside_a_string() {
        assert_eq!(
            scanned("SELECT 'it''s -- here'"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::String, "'it''s -- here'"),
            ]
        );
    }

    // An N directly before a quote belongs to the string, an N anywhere else is a word.
    #[test]
    fn n_prefix_is_part_of_the_string() {
        assert_eq!(
            scanned("SELECT N'x' AS n"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::String, "N'x'"),
                (TokenKind::Word, "AS"),
                (TokenKind::Word, "n"),
            ]
        );
    }

    // A doubled closing quote or bracket stays inside the identifier instead of ending it.
    #[test]
    fn doubled_closing_quote_stays_inside_a_quoted_identifier() {
        assert_eq!(
            scanned("SELECT [a]]b], \"a\"\"b\""),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::QuotedIdent, "[a]]b]"),
                (TokenKind::Punct, ","),
                (TokenKind::QuotedIdent, "\"a\"\"b\""),
            ]
        );
    }

    // @@x is one variable, not a variable glued to another one.
    #[test]
    fn variables_are_one_token() {
        assert_eq!(
            scanned("@x @@ROWCOUNT"),
            [
                (TokenKind::Variable, "@x"),
                (TokenKind::Variable, "@@ROWCOUNT"),
            ]
        );
    }

    // # starts a word and $ continues one, so tempdb names and dotted names stay whole.
    #[test]
    fn hash_and_dollar_names_are_words() {
        assert_eq!(
            scanned("#tmp ##g dbo sp_help a$b"),
            [
                (TokenKind::Word, "#tmp"),
                (TokenKind::Word, "##g"),
                (TokenKind::Word, "dbo"),
                (TokenKind::Word, "sp_help"),
                (TokenKind::Word, "a$b"),
            ]
        );
    }

    // A number stops before the word that follows it, also after an exponent and a hex prefix.
    #[test]
    fn numbers_stop_before_the_next_word() {
        assert_eq!(
            scanned("42 3.14 1e5 0x1F SELECT"),
            [
                (TokenKind::Number, "42"),
                (TokenKind::Number, "3.14"),
                (TokenKind::Number, "1e5"),
                (TokenKind::Number, "0x1F"),
                (TokenKind::Word, "SELECT"),
            ]
        );
    }

    // ; is the separator the gate splits statements on; every other symbol is one Punct char.
    #[test]
    fn semicolon_is_its_own_kind_and_other_symbols_are_single_chars() {
        assert_eq!(
            scanned(";+-*/<>=!&|^~%.$"),
            [
                (TokenKind::Semicolon, ";"),
                (TokenKind::Punct, "+"),
                (TokenKind::Punct, "-"),
                (TokenKind::Punct, "*"),
                (TokenKind::Punct, "/"),
                (TokenKind::Punct, "<"),
                (TokenKind::Punct, ">"),
                (TokenKind::Punct, "="),
                (TokenKind::Punct, "!"),
                (TokenKind::Punct, "&"),
                (TokenKind::Punct, "|"),
                (TokenKind::Punct, "^"),
                (TokenKind::Punct, "~"),
                (TokenKind::Punct, "%"),
                (TokenKind::Punct, "."),
                (TokenKind::Punct, "$"),
            ]
        );
    }

    // A construct that never ends is an error, never a token running to the end of the input.
    #[test]
    fn unterminated_constructs_are_errors() {
        assert_eq!(tokenize("SELECT 'abc"), Err(LexError::UnterminatedString));
        assert_eq!(tokenize("SELECT [abc"), Err(LexError::UnterminatedIdent));
        assert_eq!(tokenize("SELECT \"abc"), Err(LexError::UnterminatedIdent));
        assert_eq!(
            tokenize("SELECT /* abc"),
            Err(LexError::UnterminatedComment)
        );
    }

    // Words are scanned by char, so a non-ASCII name is one token and not one per byte.
    #[test]
    fn words_and_variables_take_unicode_letters() {
        assert_eq!(
            scanned("SELECT [Ünïcode] FROM cödé_1 WHERE @é = 1"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::QuotedIdent, "[Ünïcode]"),
                (TokenKind::Word, "FROM"),
                (TokenKind::Word, "cödé_1"),
                (TokenKind::Word, "WHERE"),
                (TokenKind::Variable, "@é"),
                (TokenKind::Punct, "="),
                (TokenKind::Number, "1"),
            ]
        );
    }

    // Every token text is the input slice it came from, so the gate reads what the server reads.
    #[test]
    fn token_text_is_the_input_slice() {
        let sql = "SELECT\tn.a\r\nFROM\t\tt;";
        let tokens = tokenize(sql).unwrap();
        assert_eq!(
            tokens,
            [
                Token {
                    kind: TokenKind::Word,
                    text: "SELECT"
                },
                Token {
                    kind: TokenKind::Word,
                    text: "n"
                },
                Token {
                    kind: TokenKind::Punct,
                    text: "."
                },
                Token {
                    kind: TokenKind::Word,
                    text: "a"
                },
                Token {
                    kind: TokenKind::Word,
                    text: "FROM"
                },
                Token {
                    kind: TokenKind::Word,
                    text: "t"
                },
                Token {
                    kind: TokenKind::Semicolon,
                    text: ";"
                },
            ]
        );
    }
}
