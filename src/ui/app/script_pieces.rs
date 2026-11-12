//! A T-SQL script cut at its `USE` statements, so each piece can be judged on the database it runs in.

use crate::sql::batch::split_batches;
use crate::sql::lex::{Token, TokenKind, tokenize};

/// The pieces of `script` that run, each with the database it runs in: `context` until a `USE`
/// switches it, and the switch holds across `GO` batches. A `USE` statement itself is no piece. A
/// script that cannot be tokenised is one piece in `context`, for the gate to refuse.
pub(super) fn database_pieces(script: &str, context: &str) -> Vec<(String, String)> {
    let mut database = context.to_owned();
    let mut pieces = Vec::new();
    for batch in split_batches(script) {
        let Ok(tokens) = tokenize(&batch) else {
            return vec![(context.to_owned(), script.to_owned())];
        };
        let mut piece: Vec<&str> = Vec::new();
        let mut index = 0;
        while index < tokens.len() {
            if let Some(target) = use_target(&tokens, index) {
                flush(&mut pieces, &database, &mut piece);
                database = target;
                index += 2;
                if tokens
                    .get(index)
                    .is_some_and(|next| next.kind == TokenKind::Semicolon)
                {
                    index += 1;
                }
                continue;
            }
            piece.push(tokens[index].text);
            index += 1;
        }
        flush(&mut pieces, &database, &mut piece);
    }
    pieces
}

/// Moves the tokens gathered so far into `pieces` as one piece in `database`.
fn flush(pieces: &mut Vec<(String, String)>, database: &str, piece: &mut Vec<&str>) {
    if !piece.is_empty() {
        pieces.push((database.to_owned(), piece.join(" ")));
        piece.clear();
    }
}

/// The database a `USE <name>` statement at `index` switches to; `OPTION (USE HINT (…))` is no switch.
fn use_target(tokens: &[Token<'_>], index: usize) -> Option<String> {
    let token = tokens[index];
    if token.kind != TokenKind::Word || !token.text.eq_ignore_ascii_case("USE") {
        return None;
    }
    if index > 0 && tokens[index - 1].text == "(" {
        return None;
    }
    let name = tokens.get(index + 1)?;
    if tokens.get(index + 2).is_some_and(|after| after.text == "(") {
        return None;
    }
    match name.kind {
        TokenKind::Word => Some(name.text.to_owned()),
        TokenKind::QuotedIdent => Some(unquote(name.text)),
        _ => None,
    }
}

/// `[name]` or `"name"` without its quotes and with doubled closing quotes undone.
fn unquote(quoted: &str) -> String {
    let close = if quoted.starts_with('[') { ']' } else { '"' };
    let inner = &quoted[1..quoted.len() - 1];
    inner.replace(&format!("{close}{close}"), &close.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(script: &str) -> Vec<(String, String)> {
        database_pieces(script, "master")
    }

    fn piece(database: &str, sql: &str) -> (String, String) {
        (database.to_owned(), sql.to_owned())
    }

    // A script judged wholly on the database it started in confirms (or waves through) a write that
    // runs in the database a `USE` switched to.
    #[test]
    fn a_use_moves_the_statements_after_it_to_that_database() {
        assert_eq!(
            pieces("SELECT 1; USE [other]; DELETE FROM t"),
            [
                piece("master", "SELECT 1 ;"),
                piece("other", "DELETE FROM t")
            ]
        );
    }

    // `GO` splits batches but the session keeps its database; a reset per batch judges the write on master.
    #[test]
    fn the_database_of_a_use_holds_across_go() {
        assert_eq!(
            pieces("USE other\nGO\nDELETE FROM t"),
            [piece("other", "DELETE FROM t")]
        );
    }

    // Reading `OPTION (USE HINT (...))` as `USE HINT` judges the query on a database that does not exist.
    #[test]
    fn a_use_hint_is_no_database_switch() {
        assert_eq!(
            pieces("SELECT 1 OPTION (USE HINT ('X'))"),
            [piece("master", "SELECT 1 OPTION ( USE HINT ( 'X' ) )")]
        );
    }

    // A wrong target name judges the write on a database that does not exist, where the setting is
    // unset and the write runs unasked.
    #[test]
    fn a_quoted_target_loses_its_quotes_and_undoes_doubled_closers() {
        assert_eq!(pieces("USE [a]]b]; DELETE t")[0].0, "a]b");
        assert_eq!(pieces("USE \"a\"\"b\"; DELETE t")[0].0, "a\"b");
        assert_eq!(pieces("use [x]; DELETE t")[0].0, "x");
    }

    // `USE x;` leaves its semicolon behind as a piece of its own, which the gate refuses as empty.
    #[test]
    fn the_semicolon_of_a_use_belongs_to_no_piece() {
        assert_eq!(pieces("USE x; SELECT 1"), [piece("x", "SELECT 1")]);
        assert_eq!(pieces("USE x"), [], "a bare USE leaves nothing to judge");
    }

    // A script the lexer rejects must reach the gate whole, or the gate never sees what it refuses.
    #[test]
    fn a_script_that_cannot_be_tokenised_is_one_piece_in_the_starting_database() {
        assert_eq!(
            pieces("USE x; SELECT 'open"),
            [piece("master", "USE x; SELECT 'open")]
        );
    }
}
