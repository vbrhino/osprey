//! One Redis command line into arguments, split the way redis-cli splits it.

/// How an argument is opened: `"` reads escapes, `'` keeps everything literal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quote {
    Double,
    Single,
}

/// One redis-cli line into arguments: whitespace splits, "…" (with \" \\ \n \t \xHH escapes) and '…' quote.
pub fn parse_line(line: &str) -> Result<Vec<String>, String> {
    let input = line.as_bytes();
    let mut args = Vec::new();
    let mut at = 0;
    while at < input.len() {
        while at < input.len() && is_blank(input[at]) {
            at += 1;
        }
        if at == input.len() {
            break;
        }
        args.push(read_arg(input, &mut at)?);
    }
    Ok(args)
}

/// A line whose first non-blank byte is `#`: comment text in a script, no command.
pub(crate) fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// An argument as `parse_line` reads it back: bare when safe, else double-quoted with escapes.
pub fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && arg.bytes().all(is_bare_byte) {
        return arg.to_owned();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    for ch in arg.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{7}' => out.push_str("\\a"),
            c if c < ' ' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The argument that starts at `at`, advancing `at` past the byte that ended it.
fn read_arg(input: &[u8], at: &mut usize) -> Result<String, String> {
    let mut arg = Vec::new();
    let mut quote = None;
    while let Some(&ch) = input.get(*at) {
        match quote {
            None => {
                if is_blank(ch) {
                    break;
                }
                match ch {
                    b'"' => quote = Some(Quote::Double),
                    b'\'' => quote = Some(Quote::Single),
                    _ => arg.push(ch),
                }
                *at += 1;
            }
            Some(Quote::Double) => match ch {
                b'"' => {
                    *at += 1;
                    expect_end_of_arg(input, *at)?;
                    return text(arg);
                }
                b'\\' => match hex_escape(input, *at + 1) {
                    Some((byte, used)) => {
                        arg.push(byte);
                        *at += used;
                    }
                    None => {
                        arg.push(escape_of(input.get(*at + 1).copied()));
                        *at += 2;
                    }
                },
                _ => {
                    arg.push(ch);
                    *at += 1;
                }
            },
            Some(Quote::Single) => match ch {
                b'\'' => {
                    *at += 1;
                    expect_end_of_arg(input, *at)?;
                    return text(arg);
                }
                b'\\' if input.get(*at + 1) == Some(&b'\'') => {
                    arg.push(b'\'');
                    *at += 2;
                }
                _ => {
                    arg.push(ch);
                    *at += 1;
                }
            },
        }
    }
    if quote.is_some() {
        return Err("unterminated quote".to_owned());
    }
    text(arg)
}

/// A closing quote must end the argument: redis-cli refuses `a"b` too, and reading it as one word
/// would send something else than what was typed.
fn expect_end_of_arg(input: &[u8], at: usize) -> Result<(), String> {
    if input.get(at).is_none_or(|&b| is_blank(b)) {
        Ok(())
    } else {
        Err("missing space after a closing quote".to_owned())
    }
}

/// The byte a `\xHH` escape starting at the backslash `at` stands for, with the bytes it takes.
fn hex_escape(input: &[u8], at: usize) -> Option<(u8, usize)> {
    if input.get(at) != Some(&b'x') {
        return None;
    }
    let high = input.get(at + 1).copied().and_then(hex_digit)?;
    let low = input.get(at + 2).copied().and_then(hex_digit)?;
    Some((high * 16 + low, 4))
}

/// The value of a hexadecimal digit.
fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// The byte a `\` introduces in a double-quoted argument; any other character stands for itself.
fn escape_of(ch: Option<u8>) -> u8 {
    match ch {
        Some(b'n') => b'\n',
        Some(b'r') => b'\r',
        Some(b't') => b'\t',
        Some(b'b') => 0x08,
        Some(b'a') => 0x07,
        Some(other) => other,
        None => b'\\',
    }
}

/// The bytes of an argument as text; a `\xHH` pair that is not UTF-8 cannot become an argument.
fn text(arg: Vec<u8>) -> Result<String, String> {
    String::from_utf8(arg).map_err(|_| "argument is not valid UTF-8".to_owned())
}

/// A byte that separates arguments.
fn is_blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// A byte an argument may consist of without needing quotes.
fn is_bare_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'.' | b'-')
}

#[cfg(test)]
mod tests {
    use super::{parse_line, quote_arg};

    // Whitespace is one separator: splitting on every space instead of every run pushes empty arguments.
    #[test]
    fn whitespace_runs_split_once_and_a_blank_line_has_no_arguments() {
        assert_eq!(parse_line("GET user:1").unwrap(), ["GET", "user:1"]);
        assert_eq!(parse_line("  SET\ta\r\n  b  ").unwrap(), ["SET", "a", "b"]);
        assert_eq!(parse_line("").unwrap(), Vec::<String>::new());
        assert_eq!(parse_line(" \t\n").unwrap(), Vec::<String>::new());
    }

    // A double-quoted argument keeps its spaces and reads \" \\ \n \t, an escaped quote not ending it.
    #[test]
    fn double_quotes_keep_spaces_and_read_escapes() {
        assert_eq!(
            parse_line(r#"SET "greeting hello" "a\tb\nc\\d\"e""#).unwrap(),
            ["SET", "greeting hello", "a\tb\nc\\d\"e"]
        );
        assert_eq!(parse_line(r#"SET "a\"""#).unwrap(), ["SET", "a\""]);
    }

    // \xHH is one byte, so a pair spells a non-ASCII character, a non-hex \x is literal, and a byte
    // that is not UTF-8 is refused instead of a replacement character.
    #[test]
    fn hex_escapes_are_bytes() {
        assert_eq!(parse_line(r#"SET "caf\xc3\xa9""#).unwrap(), ["SET", "café"]);
        assert_eq!(parse_line(r#"SET "a\xzz""#).unwrap(), ["SET", "axzz"]);
        assert!(parse_line(r#"SET "\xff""#).is_err());
    }

    // A single-quoted argument is literal: escapes and double quotes inside it mean nothing, only \' counts.
    #[test]
    fn single_quotes_keep_everything_literal_except_an_escaped_apostrophe() {
        assert_eq!(
            parse_line(r#"ECHO 'a\nb "c" \x41'"#).unwrap(),
            ["ECHO", r#"a\nb "c" \x41"#]
        );
        assert_eq!(parse_line(r"SET 'it\'s'").unwrap(), ["SET", "it's"]);
    }

    // A quote in the middle of a word continues that word: opening a new argument there splits a key.
    #[test]
    fn a_quote_mid_token_continues_the_same_argument() {
        assert_eq!(
            parse_line(r#"SET user:"name with space""#).unwrap(),
            ["SET", "user:name with space"]
        );
    }

    // An empty quoted argument is still an argument: dropping empty tokens shifts every later one.
    #[test]
    fn an_empty_quoted_argument_stays_an_argument() {
        assert_eq!(parse_line(r#"SET "" x"#).unwrap(), ["SET", "", "x"]);
        assert_eq!(parse_line("SET '' x").unwrap(), ["SET", "", "x"]);
    }

    // A quote that never closes is refused: half a key sent to the server writes the wrong thing.
    #[test]
    fn an_unterminated_quote_is_an_error() {
        assert!(parse_line(r#"SET "a"#).is_err());
        assert!(parse_line("SET 'a").is_err());
        assert!(parse_line(r#"SET "a\"#).is_err());
    }

    // Text glued to a closing quote is refused: reading it as one argument would change the key.
    #[test]
    fn text_glued_to_a_closing_quote_is_an_error() {
        assert!(parse_line(r#"GET "a"b"#).is_err());
        assert!(parse_line("GET 'a'b").is_err());
        assert!(parse_line(r#"GET "a"'b'"#).is_err());
    }

    // Only [A-Za-z0-9:_.-] stays bare: a space, quote or backslash left bare splits or breaks the line.
    #[test]
    fn quote_arg_quotes_everything_that_is_not_bare() {
        for arg in ["GET", "user:1", "a.b-c_9"] {
            assert_eq!(quote_arg(arg), arg);
        }
        for arg in ["", "a b", "a\"b", "a\\b", "café", "a\nb"] {
            let quoted = quote_arg(arg);
            assert!(quoted.starts_with('"') && quoted.ends_with('"'), "{quoted}");
        }
    }

    // An escape pair read differently by parse_line sends another key than the one the UI quoted.
    #[test]
    fn quote_arg_round_trips_through_parse_line() {
        for arg in [
            "",
            " ",
            "  ",
            "a b",
            "quote \" and ' both",
            "back\\slash",
            "new\nline\ttab\rcr",
            "café ☕",
            "\u{0}x",
            r"\x41",
            "'",
            "\"",
            "\\",
            "a\"\"b",
            "'\\''",
        ] {
            assert_eq!(parse_line(&quote_arg(arg)).unwrap(), [arg]);
        }
    }
}
