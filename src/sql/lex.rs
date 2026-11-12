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

impl Token<'_> {
    /// The byte index in `source` where the token starts; `source` is the text it was tokenized from.
    pub fn start_in(&self, source: &str) -> usize {
        self.text.as_ptr() as usize - source.as_ptr() as usize
    }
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
    if ch == '/' && eat(chars, '*') {
        skip_block_comment(chars)?;
        return Ok(None);
    }
    if ch == '-' && eat(chars, '-') {
        skip_line_comment(chars);
        return Ok(None);
    }
    let (kind, end) = match ch {
        '\'' => (
            TokenKind::String,
            scan_quoted(chars, '\'', LexError::UnterminatedString)?,
        ),
        '"' => (
            TokenKind::QuotedIdent,
            scan_quoted(chars, '"', LexError::UnterminatedIdent)?,
        ),
        '[' => (
            TokenKind::QuotedIdent,
            scan_quoted(chars, ']', LexError::UnterminatedIdent)?,
        ),
        '@' => (
            TokenKind::Variable,
            eat_while(chars, is_word_continue, after),
        ),
        ';' => (TokenKind::Semicolon, after),
        'N' | 'n' if eat(chars, '\'') => (
            TokenKind::String,
            scan_quoted(chars, '\'', LexError::UnterminatedString)?,
        ),
        c if c.is_ascii_digit()
            || (c == '.' && chars.peek().is_some_and(|&(_, d)| d.is_ascii_digit())) =>
        {
            (TokenKind::Number, scan_number(chars, after, c))
        }
        c if is_word_start(c) => (TokenKind::Word, eat_while(chars, is_word_continue, after)),
        _ => (TokenKind::Punct, after),
    };
    Ok(Some((kind, end)))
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
/// A number ends at anything that is not a digit, `.`, an exponent or the hex part of `0x…`, so it
/// never runs into an adjacent word.
fn scan_number(chars: &mut Peekable<CharIndices<'_>>, mut end: usize, first: char) -> usize {
    if first == '0'
        && let Some(hex) = eat_if(chars, |c| c == 'x' || c == 'X')
    {
        return eat_while(chars, |c| c.is_ascii_hexdigit(), hex);
    }
    end = eat_while(chars, |c| c.is_ascii_digit() || c == '.', end);
    if let Some(after_e) = eat_if(chars, |c| c == 'e' || c == 'E') {
        end = after_e;
        if let Some(after_sign) = eat_if(chars, |c| c == '+' || c == '-') {
            end = after_sign;
        }
        end = eat_while(chars, |c| c.is_ascii_digit() || c == '.', end);
    }
    end
}

/// Consumes the rest of a `--` comment, stopping at a line break or at the end of the input. A lone
/// `\r` ends it too: what follows a `\r` reaches the gate instead of hiding in the comment.
fn skip_line_comment(chars: &mut Peekable<CharIndices<'_>>) {
    while chars.peek().is_some_and(|&(_, c)| c != '\n' && c != '\r') {
        chars.next();
    }
}

/// Consumes a block comment whose `/*` is already consumed, descending into nested ones. Inside it,
/// only `/*` and `*/` mean anything.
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
    eat_if(chars, |c| c == expected).is_some()
}

/// Consumes the next character when `accept` holds, returning the byte index just after it.
fn eat_if(chars: &mut Peekable<CharIndices<'_>>, accept: impl Fn(char) -> bool) -> Option<usize> {
    let (index, ch) = *chars.peek()?;
    if !accept(ch) {
        return None;
    }
    chars.next();
    Some(index + ch.len_utf8())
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

    // A -- comment hides the rest of its line, quotes and all, to its newline or to the end of input.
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
        assert_eq!(
            scanned("SELECT 1 -- DELETE t"),
            [(TokenKind::Word, "SELECT"), (TokenKind::Number, "1")]
        );
    }

    // A lone \r ends a line comment, so a keyword after it reaches the gate instead of hiding.
    #[test]
    fn a_line_comment_ends_at_a_lone_carriage_return() {
        assert_eq!(
            scanned("SELECT 1 --x\rDELETE FROM t"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::Number, "1"),
                (TokenKind::Word, "DELETE"),
                (TokenKind::Word, "FROM"),
                (TokenKind::Word, "t"),
            ]
        );
    }

    // A /* inside a line comment does not open a block comment that swallows the following lines.
    #[test]
    fn a_line_comment_hides_a_block_comment_opener() {
        assert_eq!(
            scanned("SELECT 1 -- /* not nested\nDELETE FROM t"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::Number, "1"),
                (TokenKind::Word, "DELETE"),
                (TokenKind::Word, "FROM"),
                (TokenKind::Word, "t"),
            ]
        );
    }

    // A nested block comment closes at the outer */ only, and an outer one left open is an error.
    #[test]
    fn block_comments_nest() {
        assert_eq!(
            scanned("/* a /* DELETE */ b */ SELECT 1"),
            [(TokenKind::Word, "SELECT"), (TokenKind::Number, "1"),]
        );
        assert_eq!(
            tokenize("/* a /* b */ SELECT 1"),
            Err(LexError::UnterminatedComment)
        );
    }

    // Inside a block comment the openers of a string and of a line comment mean nothing.
    #[test]
    fn a_block_comment_hides_a_string_and_a_line_comment_opener() {
        assert_eq!(
            scanned("SELECT /* don't -- */ 1"),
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

    // An N directly before a quote belongs to the string in either case, an N anywhere else is a word.
    #[test]
    fn n_prefix_is_part_of_the_string() {
        assert_eq!(
            scanned("SELECT N'x' AS n, n'y'"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::String, "N'x'"),
                (TokenKind::Word, "AS"),
                (TokenKind::Word, "n"),
                (TokenKind::Punct, ","),
                (TokenKind::String, "n'y'"),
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

    // # starts a word and $ continues one, so tempdb names and object names stay whole.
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

    // A number ends before the next word even when no space separates them.
    #[test]
    fn numbers_stop_before_the_next_word() {
        assert_eq!(
            scanned("42SELECT 3.14AS 1e5x 0x1Fg"),
            [
                (TokenKind::Number, "42"),
                (TokenKind::Word, "SELECT"),
                (TokenKind::Number, "3.14"),
                (TokenKind::Word, "AS"),
                (TokenKind::Number, "1e5"),
                (TokenKind::Word, "x"),
                (TokenKind::Number, "0x1F"),
                (TokenKind::Word, "g"),
            ]
        );
    }

    // A number may start with a dot and carry a signed exponent.
    #[test]
    fn numbers_take_a_leading_dot_and_a_signed_exponent() {
        assert_eq!(
            scanned(".5 1e-5 1.5E+3"),
            [
                (TokenKind::Number, ".5"),
                (TokenKind::Number, "1e-5"),
                (TokenKind::Number, "1.5E+3"),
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

    // A quoted run that ends in a doubled closer never closed, and is an error, not a token.
    #[test]
    fn unterminated_constructs_are_errors() {
        assert_eq!(tokenize("SELECT 'abc"), Err(LexError::UnterminatedString));
        assert_eq!(tokenize("SELECT 'abc''"), Err(LexError::UnterminatedString));
        assert_eq!(tokenize("SELECT [abc"), Err(LexError::UnterminatedIdent));
        assert_eq!(tokenize("SELECT [a]]"), Err(LexError::UnterminatedIdent));
        assert_eq!(tokenize("SELECT \"abc"), Err(LexError::UnterminatedIdent));
        assert_eq!(
            tokenize("SELECT /* abc"),
            Err(LexError::UnterminatedComment)
        );
    }

    // Words are scanned by char, so a name starting with a non-ASCII letter or holding a non-ASCII
    // digit stays one token.
    #[test]
    fn words_and_variables_take_unicode_letters() {
        assert_eq!(
            scanned("SELECT été, x٣ FROM cödé_1 WHERE @é = 1"),
            [
                (TokenKind::Word, "SELECT"),
                (TokenKind::Word, "été"),
                (TokenKind::Punct, ","),
                (TokenKind::Word, "x٣"),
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
                    text: "SELECT",
                },
                Token {
                    kind: TokenKind::Word,
                    text: "n",
                },
                Token {
                    kind: TokenKind::Punct,
                    text: ".",
                },
                Token {
                    kind: TokenKind::Word,
                    text: "a",
                },
                Token {
                    kind: TokenKind::Word,
                    text: "FROM",
                },
                Token {
                    kind: TokenKind::Word,
                    text: "t",
                },
                Token {
                    kind: TokenKind::Semicolon,
                    text: ";",
                },
            ]
        );
    }
}
