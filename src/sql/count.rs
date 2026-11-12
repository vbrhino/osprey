//! The query that counts the rows a single `SELECT` returns.

use super::lex::{Token, TokenKind, tokenize};

/// Words that start another statement when they follow a `SELECT` without a `;`.
const STATEMENT_WORDS: [&str; 16] = [
    "INSERT", "UPDATE", "DELETE", "MERGE", "EXEC", "EXECUTE", "DECLARE", "SET", "IF", "WHILE",
    "BEGIN", "DROP", "CREATE", "ALTER", "TRUNCATE", "USE",
];

/// `SELECT COUNT_BIG(*) FROM (<sql without its ORDER BY>) AS q` when `sql` is one plain `SELECT`
/// (set operators allowed); None for several statements, `EXEC`, `SELECT … INTO`, a CTE, a
/// `FOR XML/JSON`, `OFFSET` or `OPTION` clause, a variable, or text the lexer cannot read.
pub fn count_query(sql: &str) -> Option<String> {
    let tokens = tokenize(sql).ok()?;
    let body = trim_semicolons(&tokens);
    if !is_word(body.first()?, "SELECT") || !is_one_select(body) {
        return None;
    }
    let kept = match order_by_at(body) {
        Some(at) => &body[..at],
        None => body,
    };
    let (first, last) = (kept.first()?, kept.last()?);
    let from = first.start_in(sql);
    let to = last.start_in(sql) + last.text.len();
    Some(format!(
        "SELECT COUNT_BIG(*) FROM ({}) AS q",
        &sql[from..to]
    ))
}

/// `tokens` without the semicolons that end the statement.
fn trim_semicolons<'a, 'b>(tokens: &'b [Token<'a>]) -> &'b [Token<'a>] {
    let end = tokens
        .iter()
        .rposition(|token| token.kind != TokenKind::Semicolon)
        .map_or(0, |at| at + 1);
    &tokens[..end]
}

/// Whether `body` is one statement that a derived table can wrap.
fn is_one_select(body: &[Token<'_>]) -> bool {
    let mut depth = 0usize;
    let mut previous: Option<&Token<'_>> = None;
    for (at, token) in body.iter().enumerate() {
        match token.kind {
            TokenKind::Semicolon => return false,
            TokenKind::Variable if !token.text.starts_with("@@") => return false,
            TokenKind::Punct if token.text == "(" => depth += 1,
            TokenKind::Punct if token.text == ")" => depth = depth.saturating_sub(1),
            TokenKind::Word if depth == 0 && at > 0 && !joins_select(token, previous) => {
                return false;
            }
            _ => {}
        }
        previous = Some(token);
    }
    true
}

/// Whether the top-level word `token`, which follows `previous`, is allowed in a single `SELECT`.
fn joins_select(token: &Token<'_>, previous: Option<&Token<'_>>) -> bool {
    let word = token.text.to_ascii_uppercase();
    if word == "SELECT" {
        return previous.is_some_and(|before| {
            ["UNION", "ALL", "INTERSECT", "EXCEPT"]
                .iter()
                .any(|set_word| is_word(before, set_word))
        });
    }
    !(STATEMENT_WORDS.contains(&word.as_str())
        || matches!(word.as_str(), "INTO" | "FOR" | "OFFSET" | "OPTION"))
}

/// The index of the top-level `ORDER` of `ORDER BY`, if the select has one.
fn order_by_at(body: &[Token<'_>]) -> Option<usize> {
    let mut depth = 0usize;
    for (at, token) in body.iter().enumerate() {
        match token.kind {
            TokenKind::Punct if token.text == "(" => depth += 1,
            TokenKind::Punct if token.text == ")" => depth = depth.saturating_sub(1),
            TokenKind::Word
                if depth == 0
                    && is_word(token, "ORDER")
                    && body.get(at + 1).is_some_and(|next| is_word(next, "BY")) =>
            {
                return Some(at);
            }
            _ => {}
        }
    }
    None
}

/// Whether `token` is the keyword `word`, whatever its case.
fn is_word(token: &Token<'_>, word: &str) -> bool {
    token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    // an ORDER BY left in a derived table is a server error; the TOP beside it must stay, or the
    // count would be of the whole table.
    #[test]
    fn drops_the_order_by_and_keeps_top() {
        assert_eq!(
            count_query("select top 5 id from t where x = 1 order by id desc;").as_deref(),
            Some("SELECT COUNT_BIG(*) FROM (select top 5 id from t where x = 1) AS q")
        );
    }

    // cutting at the first ORDER BY anywhere would break `OVER (ORDER BY …)` in the select list.
    #[test]
    fn keeps_an_order_by_inside_over() {
        assert_eq!(
            count_query("SELECT ROW_NUMBER() OVER (ORDER BY id) AS n FROM t ORDER BY n").as_deref(),
            Some(
                "SELECT COUNT_BIG(*) FROM (SELECT ROW_NUMBER() OVER (ORDER BY id) AS n FROM t) AS q"
            )
        );
    }

    // a `;`, `ORDER BY` or `SELECT` inside a literal or comment is not a statement boundary.
    #[test]
    fn text_in_strings_and_comments_is_not_syntax() {
        assert!(count_query("SELECT 'a; order by x', /* ; into */ b FROM t -- ; x").is_some());
    }

    // a UNION is one statement; a trailing ORDER BY belongs to all of it.
    #[test]
    fn counts_a_union_without_its_order_by() {
        assert_eq!(
            count_query("SELECT a FROM t UNION ALL SELECT a FROM u ORDER BY a").as_deref(),
            Some("SELECT COUNT_BIG(*) FROM (SELECT a FROM t UNION ALL SELECT a FROM u) AS q")
        );
    }

    // counting what is not one plain SELECT would run side effects twice or fail on the server.
    #[test]
    fn refuses_what_is_not_one_select() {
        for sql in [
            "SELECT 1; SELECT 2",
            "SELECT 1 SELECT 2",
            "SELECT 1 UPDATE t SET a = 1",
            "EXEC sp_who",
            "SELECT a INTO #copy FROM t",
            "WITH c AS (SELECT 1 AS a) SELECT a FROM c",
            "SELECT a FROM t WHERE id = @id",
            "SELECT a FROM t FOR XML PATH",
            "SELECT a FROM t ORDER BY a OFFSET 5 ROWS",
            "SELECT 'open",
            "",
        ] {
            assert_eq!(count_query(sql), None, "{sql}");
        }
    }

    // `WITH (NOLOCK)` is a table hint, not a CTE.
    #[test]
    fn a_table_hint_is_no_cte() {
        assert!(count_query("SELECT a FROM t WITH (NOLOCK)").is_some());
    }
}
