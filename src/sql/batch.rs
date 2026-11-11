//! Splitting a SQL script into `GO`-separated batches.

use std::iter::Peekable;
use std::str::Chars;

/// Splits a script on lines whose only token is `GO` (case-insensitive, surrounding whitespace allowed).
/// `GO` inside '…' strings, [..] identifiers, -- line comments and /* */ block comments does not split.
/// A line `GO n` ends the batch like `GO` and repeats it `n` times (`GO 0` drops it); an `n` above
/// [`MAX_REPEAT`] is no count, so the line stays in the batch and the server refuses it.
/// Batches are trimmed; empty batches are dropped.
pub fn split_batches(script: &str) -> Vec<String> {
    Splitter::new(script).run()
}

/// The most a `GO n` line may repeat a batch.
const MAX_REPEAT: usize = 1000;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Normal,
    InString,
    InBracket,
    InBlockComment,
    InLineComment,
}

/// One pass over the script's chars, keeping the line being read, the batch being collected and the state.
struct Splitter<'a> {
    chars: Peekable<Chars<'a>>,
    batches: Vec<String>,
    batch: String,
    line: String,
    state: State,
    /// State at the start of `line`; only a line starting in `Normal` can be a batch separator.
    line_start: State,
}

impl<'a> Splitter<'a> {
    fn new(script: &'a str) -> Self {
        Splitter {
            chars: script.chars().peekable(),
            batches: Vec::new(),
            batch: String::new(),
            line: String::new(),
            state: State::Normal,
            line_start: State::Normal,
        }
    }

    fn run(mut self) -> Vec<String> {
        while let Some(ch) = self.chars.next() {
            match ch {
                '\n' => self.end_line(),
                '\r' if self.chars.peek() == Some(&'\n') => {
                    self.chars.next();
                    self.end_line();
                }
                _ => self.advance(ch),
            }
        }
        self.end_line();
        self.flush(1);
        self.batches
    }

    fn advance(&mut self, ch: char) {
        self.line.push(ch);
        self.state = match self.state {
            State::Normal => match ch {
                '\'' => State::InString,
                '[' => State::InBracket,
                '/' if self.eat('*') => State::InBlockComment,
                '-' if self.eat('-') => State::InLineComment,
                _ => State::Normal,
            },
            State::InString => match ch {
                '\'' if self.eat('\'') => State::InString,
                '\'' => State::Normal,
                _ => State::InString,
            },
            State::InBracket => match ch {
                ']' if self.eat(']') => State::InBracket,
                ']' => State::Normal,
                _ => State::InBracket,
            },
            State::InBlockComment => match ch {
                '*' if self.eat('/') => State::Normal,
                _ => State::InBlockComment,
            },
            State::InLineComment => State::InLineComment,
        };
    }

    /// Consumes `expected` when it directly follows, so a two-character sequence counts as one unit.
    fn eat(&mut self, expected: char) -> bool {
        if self.chars.peek() == Some(&expected) {
            self.chars.next();
            self.line.push(expected);
            true
        } else {
            false
        }
    }

    fn end_line(&mut self) {
        if let Some(times) = self.separator() {
            self.flush(times);
        } else {
            self.batch.push_str(&self.line);
            self.batch.push('\n');
        }
        self.line.clear();
        if self.state == State::InLineComment {
            self.state = State::Normal;
        }
        self.line_start = self.state;
    }

    /// How often the batch runs when `line` is a separator: 1 for `GO`, `n` for `GO n`.
    fn separator(&self) -> Option<usize> {
        if self.line_start != State::Normal {
            return None;
        }
        let mut words = self.line.split_whitespace();
        if !words.next()?.eq_ignore_ascii_case("go") {
            return None;
        }
        let Some(count) = words.next() else {
            return Some(1);
        };
        let times = count.parse::<usize>().ok().filter(|&n| n <= MAX_REPEAT)?;
        words.next().is_none().then_some(times)
    }

    fn flush(&mut self, times: usize) {
        let batch = self.batch.trim();
        if !batch.is_empty() {
            for _ in 0..times {
                self.batches.push(batch.to_owned());
            }
        }
        self.batch.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::split_batches;

    // A GO line ends the batch that came before it.
    #[test]
    fn go_line_splits_the_script() {
        assert_eq!(
            split_batches("SELECT 1\nGO\nSELECT 2"),
            ["SELECT 1", "SELECT 2"]
        );
    }

    // GO is matched in any case and with whitespace around it on its own line.
    #[test]
    fn go_line_is_case_insensitive_and_whitespace_tolerant() {
        let script = "SELECT 1\ngo\nSELECT 2\nGo\nSELECT 3\n  GO  \nSELECT 4";
        assert_eq!(
            split_batches(script),
            ["SELECT 1", "SELECT 2", "SELECT 3", "SELECT 4"]
        );
    }

    // `GO 3` was a syntax error on the server; the batch must run three times.
    #[test]
    fn go_with_a_count_repeats_the_batch() {
        assert_eq!(
            split_batches("SELECT 1\ngo 3\nSELECT 2"),
            ["SELECT 1", "SELECT 1", "SELECT 1", "SELECT 2"]
        );
        assert_eq!(split_batches("SELECT 1\nGO 0\nSELECT 2"), ["SELECT 2"]);
    }

    // a count no one means (`GO x`, a million) stays in the batch and gets the server's message.
    #[test]
    fn go_with_no_valid_count_is_no_separator() {
        assert_eq!(
            split_batches("SELECT 1\nGO x\nSELECT 2"),
            ["SELECT 1\nGO x\nSELECT 2"]
        );
        assert_eq!(
            split_batches("SELECT 1\nGO 1000000"),
            ["SELECT 1\nGO 1000000"]
        );
    }

    // GO only splits when it is the whole line, not part of a statement or identifier.
    #[test]
    fn go_inside_a_line_does_not_split() {
        let script = "GOTO x\nSELECT 1 GO\nGO\nSELECT 2";
        assert_eq!(split_batches(script), ["GOTO x\nSELECT 1 GO", "SELECT 2"]);
    }

    // A multi-line string literal keeps its GO lines, also across an escaped ''.
    #[test]
    fn go_in_a_multiline_string_does_not_split() {
        let script = "SELECT 'it''s\nGO\non several lines'\nGO\nSELECT 2";
        assert_eq!(
            split_batches(script),
            ["SELECT 'it''s\nGO\non several lines'", "SELECT 2"]
        );
    }

    // A multi-line block comment keeps its GO lines.
    #[test]
    fn go_in_a_block_comment_does_not_split() {
        let script = "SELECT 1 /* first\nGO\nsecond */\nGO\nSELECT 2";
        assert_eq!(
            split_batches(script),
            ["SELECT 1 /* first\nGO\nsecond */", "SELECT 2"]
        );
    }

    // A multi-line quoted identifier keeps its GO lines, also across an escaped ]].
    #[test]
    fn go_in_a_bracket_identifier_does_not_split() {
        let script = "SELECT [a]]\nGO\nb]\nGO\nSELECT 2";
        assert_eq!(split_batches(script), ["SELECT [a]]\nGO\nb]", "SELECT 2"]);
    }

    // A line comment hides its apostrophe and ends at its newline, so the GO line after it splits.
    #[test]
    fn go_after_a_line_comment_still_splits() {
        let script = "SELECT 1 -- don't start a string here\nGO\nSELECT 2";
        assert_eq!(
            split_batches(script),
            ["SELECT 1 -- don't start a string here", "SELECT 2"]
        );
    }

    // CRLF is one line ending: it splits like LF and leaves no CR between the lines of a batch.
    #[test]
    fn crlf_splits_like_lf_and_leaves_no_cr() {
        assert_eq!(
            split_batches("SELECT 1\r\nFROM t\r\nGO\r\nSELECT 2"),
            ["SELECT 1\nFROM t", "SELECT 2"]
        );
    }

    // A batch that is empty or whitespace-only is never emitted.
    #[test]
    fn blank_batches_are_dropped() {
        assert_eq!(split_batches("GO\nGO"), Vec::<String>::new());
        assert_eq!(split_batches("SELECT 1\nGO\nGO\n"), ["SELECT 1"]);
        assert_eq!(split_batches("SELECT 1\nGO"), ["SELECT 1"]);
        assert_eq!(split_batches("  \n \t \n"), Vec::<String>::new());
    }
}
