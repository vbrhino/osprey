//! Query parameters: finding the `?`, `:name` and undeclared `@name` of a script, filling them with
//! quoted literals, and turning a Hibernate or p6spy bind log into one runnable statement.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::lex::{Token, TokenKind, tokenize};

/// A parameter in the script: its text span and the key the user's value is filed under.
struct Placeholder {
    span: Range<usize>,
    key: String,
}

/// Words that start a new statement, so the list of a `DECLARE` or the arguments of an `EXEC` ended.
const STATEMENT_WORDS: &[&str] = &[
    "SELECT", "SET", "INSERT", "UPDATE", "DELETE", "IF", "WHILE", "PRINT", "WITH", "DECLARE",
    "EXEC", "EXECUTE", "BEGIN", "END", "RETURN", "MERGE", "CREATE", "ALTER", "DROP", "USE", "GO",
];

/// Whether `word` starts a new statement.
fn is_statement_word(word: &str) -> bool {
    STATEMENT_WORDS
        .iter()
        .any(|statement| statement.eq_ignore_ascii_case(word))
}

/// The parameters of `sql` in order of first appearance, each once: `?1`, `?2`, … for the bare `?`
/// marks, `:name`, and the lower-cased `@name` of every variable the script does not declare. Marks
/// inside strings, comments and quoted names are not parameters.
pub fn parameters(sql: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    placeholders(sql)
        .into_iter()
        .filter(|found| seen.insert(found.key.clone()))
        .map(|found| found.key)
        .collect()
}

/// `sql` with every parameter replaced by the literal of the value filed under its key in `values`;
/// a parameter without a value stays as it is. A value is quoted text, except `NULL` and ISO dates
/// and timestamps, which keep their type.
pub fn bind(sql: &str, values: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut at = 0;
    for found in placeholders(sql) {
        let Some(value) = values.get(&found.key) else {
            continue;
        };
        out.push_str(&sql[at..found.span.start]);
        out.push_str(&literal(value));
        at = found.span.end;
    }
    out.push_str(&sql[at..]);
    out
}

/// The runnable statement behind a pasted Hibernate bind log (`binding parameter [1] as [VARCHAR] -
/// [x]`, or the `(1:VARCHAR) <- [x]` form of Hibernate 6) or p6spy line: the SQL with each `?` replaced
/// by the bind of its position, typed by the JDBC type the log names. A p6spy line already holds the
/// statement with its values.
pub fn paste_binds(log: &str) -> Result<String, String> {
    let mut sql = String::new();
    let mut binds: HashMap<usize, String> = HashMap::new();
    for line in log.lines() {
        if let Some((index, bind)) = parse_bind(line) {
            binds.entry(index).or_insert(bind);
        } else if !binds.is_empty() {
            continue;
        } else if let Some(effective) = p6spy_statement(line) {
            return Ok(effective);
        } else if let Some(start) = line.find("org.hibernate.SQL") {
            sql = after_logger(&line[start + "org.hibernate.SQL".len()..]).to_owned();
        } else if let Some(rest) = line.trim_start().strip_prefix("Hibernate:") {
            sql = rest.trim().to_owned();
        } else if !line.trim().is_empty() {
            if !sql.is_empty() {
                sql.push('\n');
            }
            sql.push_str(line.trim_end());
        }
    }
    let sql = sql.trim().to_owned();
    if sql.is_empty() {
        return Err("no SQL found in the pasted text".to_owned());
    }
    let marks: Vec<Placeholder> = placeholders(&sql)
        .into_iter()
        .filter(|found| found.key.starts_with('?'))
        .collect();
    if marks.len() > binds.len() {
        return Err(format!(
            "{} parameters but {} binds in the pasted text",
            marks.len(),
            binds.len()
        ));
    }
    let mut out = String::with_capacity(sql.len());
    let mut at = 0;
    for (position, found) in marks.iter().enumerate() {
        out.push_str(&sql[at..found.span.start]);
        let bind = binds
            .get(&(position + 1))
            .ok_or_else(|| format!("no bind for parameter {}", position + 1))?;
        out.push_str(bind);
        at = found.span.end;
    }
    out.push_str(&sql[at..]);
    Ok(out)
}

/// Every parameter of `sql` in source order; none when the script does not lex.
fn placeholders(sql: &str) -> Vec<Placeholder> {
    let Ok(tokens) = tokenize(sql) else {
        return Vec::new();
    };
    let declared = declared_variables(&tokens);
    let offset = |token: &Token<'_>| token.start_in(sql);
    let mut found = Vec::new();
    let mut marks = 0;
    let mut arguments = false;
    for (i, token) in tokens.iter().enumerate() {
        let start = offset(token);
        let end = start + token.text.len();
        let next = tokens.get(i + 1).filter(|next| offset(next) == end);
        match (token.kind, token.text) {
            (TokenKind::Word, word) => arguments = starts_arguments(word, arguments),
            (TokenKind::Semicolon, _) => arguments = false,
            (TokenKind::Punct, "?") => {
                let ordinal = next.filter(|next| is_ordinal(next));
                let key = match ordinal {
                    Some(number) => format!("?{}", number.text),
                    None => {
                        marks += 1;
                        format!("?{marks}")
                    }
                };
                let end = ordinal.map_or(end, |number| offset(number) + number.text.len());
                found.push(Placeholder {
                    span: start..end,
                    key,
                });
            }
            (TokenKind::Punct, ":") => {
                let glued_before = sql[..start]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c == ':' || c.is_alphanumeric() || c == '_');
                if let Some(name) = next.filter(|next| next.kind == TokenKind::Word)
                    && !glued_before
                {
                    found.push(Placeholder {
                        span: start..offset(name) + name.text.len(),
                        key: format!(":{}", name.text),
                    });
                }
            }
            (TokenKind::Variable, name) if name.len() > 1 && !name.starts_with("@@") => {
                let key = name.to_ascii_lowercase();
                let argument_name = arguments
                    && tokens
                        .get(i + 1)
                        .is_some_and(|next| next.kind == TokenKind::Punct && next.text == "=");
                if !declared.contains(&key) && !argument_name {
                    found.push(Placeholder {
                        span: start..end,
                        key,
                    });
                }
            }
            _ => {}
        }
    }
    found
}

/// Whether the `EXEC` arguments (where `@name =` names an argument) go on after `word`.
fn starts_arguments(word: &str, was: bool) -> bool {
    if word.eq_ignore_ascii_case("EXEC") || word.eq_ignore_ascii_case("EXECUTE") {
        return true;
    }
    was && !is_statement_word(word)
}

/// Whether `token` is the digits of a JPA ordinal parameter such as the `1` of `?1`.
fn is_ordinal(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Number && token.text.bytes().all(|b| b.is_ascii_digit())
}

/// The lower-cased variables the script declares: after `DECLARE`, in its comma list, and in the head of
/// a procedure or function up to its `AS`.
fn declared_variables(tokens: &[Token<'_>]) -> HashSet<String> {
    let mut declared = HashSet::new();
    let mut in_declare = false;
    let mut in_head = false;
    for (i, token) in tokens.iter().enumerate() {
        let previous = i.checked_sub(1).map(|p| &tokens[p]);
        match token.kind {
            TokenKind::Semicolon => in_declare = false,
            TokenKind::Word if token.text.eq_ignore_ascii_case("DECLARE") => in_declare = true,
            TokenKind::Word if token.text.eq_ignore_ascii_case("AS") => in_head = false,
            TokenKind::Word
                if ["PROC", "PROCEDURE", "FUNCTION"]
                    .iter()
                    .any(|word| token.text.eq_ignore_ascii_case(word))
                    && previous.is_some_and(|p| {
                        p.text.eq_ignore_ascii_case("CREATE")
                            || p.text.eq_ignore_ascii_case("ALTER")
                    }) =>
            {
                in_head = true;
            }
            TokenKind::Word if is_statement_word(token.text) => in_declare = false,
            TokenKind::Variable => {
                let listed = previous.is_some_and(|p| {
                    p.text.eq_ignore_ascii_case("DECLARE") || (in_declare && p.text == ",")
                });
                if listed || in_head {
                    declared.insert(token.text.to_ascii_lowercase());
                }
            }
            _ => {}
        }
    }
    declared
}

/// The literal a prompted value is sent as: `NULL`, a typed ISO date or timestamp, else quoted text.
fn literal(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.eq_ignore_ascii_case("NULL") {
        return "NULL".to_owned();
    }
    if is_date(trimmed) {
        return format!("CAST('{trimmed}' AS date)");
    }
    if let Some(stamp) = iso_timestamp(trimmed) {
        return format!("CAST('{stamp}' AS datetime2)");
    }
    quote(value, !value.is_ascii())
}

/// `text` as a string literal, `N`-prefixed when `unicode`, quotes doubled.
fn quote(text: &str, unicode: bool) -> String {
    let prefix = if unicode { "N" } else { "" };
    format!("{prefix}'{}'", text.replace('\'', "''"))
}

/// Whether `text` is `yyyy-mm-dd` with a month and day in range.
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let digits = |range: Range<usize>| -> Option<u32> { text.get(range)?.parse().ok() };
    let all_digits = bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    let month = digits(5..7).filter(|month| (1..=12).contains(month));
    let year = digits(0..4);
    let (Some(month), Some(year)) = (month, year) else {
        return false;
    };
    let longest = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    all_digits && digits(8..10).is_some_and(|day| (1..=longest).contains(&day))
}

/// `yyyy-mm-dd[ T]hh:mm:ss[.fraction]` as the unambiguous `yyyy-mm-ddThh:mm:ss[.fraction]`.
fn iso_timestamp(text: &str) -> Option<String> {
    let (date, time) = text.split_once([' ', 'T'])?;
    if !is_date(date) {
        return None;
    }
    let (clock, fraction) = match time.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (time, None),
    };
    let parts: Vec<&str> = clock.split(':').collect();
    let in_range = |part: &str, max: u32| {
        part.len() == 2 && part.parse::<u32>().is_ok_and(|value| value <= max)
    };
    let valid = parts.len() == 3
        && in_range(parts[0], 23)
        && in_range(parts[1], 59)
        && in_range(parts[2], 59)
        && fraction
            .is_none_or(|f| (1..=7).contains(&f.len()) && f.bytes().all(|b| b.is_ascii_digit()));
    valid.then(|| match fraction {
        Some(fraction) => format!("{date}T{clock}.{fraction}"),
        None => format!("{date}T{clock}"),
    })
}

/// The SQL after the logger name of a Spring Boot log line: past the `:` that ends the prefix.
fn after_logger(rest: &str) -> &str {
    rest.trim_start().strip_prefix(':').unwrap_or(rest).trim()
}

/// The effective statement of a p6spy log line (`time|elapsed|category|connection|now|prepared|
/// effective`).
fn p6spy_statement(line: &str) -> Option<String> {
    let fields: Vec<&str> = line.splitn(7, '|').collect();
    if fields.len() < 7 || fields[2].trim() != "statement" {
        return None;
    }
    let effective = fields[6].trim();
    let prepared = fields[5].trim();
    let sql = if effective.is_empty() {
        prepared
    } else {
        effective
    };
    (!sql.is_empty()).then(|| sql.to_owned())
}

/// The position and literal of a Hibernate bind line, in either of its two shapes.
fn parse_bind(line: &str) -> Option<(usize, String)> {
    let rest = &line[line.find("binding parameter")? + "binding parameter".len()..];
    let rest = rest.trim_start();
    let (index, jdbc, value) = if let Some(rest) = rest.strip_prefix('[') {
        let (index, rest) = rest.split_once(']')?;
        let rest = rest
            .trim_start()
            .strip_prefix("as")?
            .trim_start()
            .strip_prefix('[')?;
        let (jdbc, rest) = rest.split_once(']')?;
        (index, jdbc, rest.trim_start().strip_prefix('-')?)
    } else {
        let rest = rest.strip_prefix('(')?;
        let (head, rest) = rest.split_once(')')?;
        let (index, jdbc) = head.split_once(':')?;
        (index, jdbc, rest.trim_start().strip_prefix("<-")?)
    };
    let value = value.trim();
    let value = value.strip_prefix('[')?;
    let value = &value[..value.rfind(']')?];
    Some((index.trim().parse().ok()?, typed(jdbc.trim(), value)))
}

/// The literal of a logged bind of JDBC type `jdbc`.
fn typed(jdbc: &str, value: &str) -> String {
    if value.eq_ignore_ascii_case("null") || value.eq_ignore_ascii_case("<null>") {
        return "NULL".to_owned();
    }
    let jdbc = jdbc.to_ascii_uppercase();
    match jdbc.as_str() {
        "INTEGER" | "BIGINT" | "SMALLINT" | "TINYINT" | "DECIMAL" | "NUMERIC" | "DOUBLE"
        | "FLOAT" | "REAL"
            if value.parse::<f64>().is_ok() && !value.contains(char::is_alphabetic) =>
        {
            value.to_owned()
        }
        "BOOLEAN" | "BIT" if value.eq_ignore_ascii_case("true") => "1".to_owned(),
        "BOOLEAN" | "BIT" if value.eq_ignore_ascii_case("false") => "0".to_owned(),
        "VARCHAR" | "CHAR" | "LONGVARCHAR" | "CLOB" => quote(value, !value.is_ascii()),
        "NVARCHAR" | "NCHAR" | "LONGNVARCHAR" | "NCLOB" => quote(value, true),
        _ => literal(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    // a `?` or `:x` in a string, comment or quoted name asked for a value that does not exist.
    #[test]
    fn marks_inside_strings_comments_and_quoted_names_are_not_parameters() {
        let sql = "SELECT 'why?', 'a :b', \"c?\", [d:e] -- ? :f\n/* ? @g */ FROM t WHERE x = ?";
        assert_eq!(parameters(sql), vec!["?1"]);
    }

    // a cast (`::`), a time (`10:30`) and a system variable took a prompt of their own.
    #[test]
    fn casts_times_and_system_variables_are_not_parameters() {
        let sql = "SELECT a::int, b FROM t WHERE c = '10:30' AND d = @@ROWCOUNT AND e = :id";
        assert_eq!(parameters(sql), vec![":id"]);
    }

    // a declared variable, an EXEC argument name and a procedure head parameter asked the user
    // for a value the script already supplies.
    #[test]
    fn declared_variables_and_argument_names_are_not_parameters() {
        let sql = "DECLARE @a int = @b, @c int; EXEC sp_x @arg = @d; SELECT @a, @C, @e";
        assert_eq!(parameters(sql), vec!["@b", "@d", "@e"]);
        let head = "CREATE PROCEDURE p @id int AS SELECT @id, @other";
        assert_eq!(parameters(head), vec!["@other"]);
    }

    // the same named parameter twice prompted twice, and a value for one was not used for the other.
    #[test]
    fn a_repeated_name_is_one_parameter_filled_everywhere() {
        let sql = "SELECT 1 WHERE a = :x OR b = :x OR c = @Y OR d = @y OR e = ?1 OR f = ?1";
        assert_eq!(parameters(sql), vec![":x", "@y", "?1"]);
        let bound = bind(sql, &values(&[(":x", "1"), ("@y", "2"), ("?1", "3")]));
        assert_eq!(
            bound,
            "SELECT 1 WHERE a = '1' OR b = '1' OR c = '2' OR d = '2' OR e = '3' OR f = '3'"
        );
    }

    // a quote in a value ended the literal early (injection and a syntax error); NULL and dates
    // went out as text and compared wrong.
    #[test]
    fn values_are_quoted_and_null_and_dates_are_typed() {
        let sql = "SELECT ?, ?, ?, ?, ?, ?";
        let bound = bind(
            sql,
            &values(&[
                ("?1", "O'Brien"),
                ("?2", "null"),
                ("?3", "2026-11-12"),
                ("?4", "2026-11-12 10:30:00.5"),
                ("?5", "2026-13-45"),
                ("?6", "é"),
            ]),
        );
        assert_eq!(
            bound,
            "SELECT 'O''Brien', NULL, CAST('2026-11-12' AS date), \
             CAST('2026-11-12T10:30:00.5' AS datetime2), '2026-13-45', N'é'"
        );
    }

    // the run gate judges the final text: a value carrying a statement stays inside its literal.
    #[test]
    fn a_value_with_a_statement_stays_one_literal() {
        let bound = bind("SELECT ?", &values(&[("?1", "x'; DROP TABLE t; --")]));
        assert_eq!(bound, "SELECT 'x''; DROP TABLE t; --'");
    }

    // a Hibernate snippet with three binds is one statement with its values in the right places.
    #[test]
    fn a_hibernate_log_with_three_binds_becomes_one_statement() {
        let log = "2026-11-12 10:00:00.123 DEBUG 1 --- [main] org.hibernate.SQL : select o.id from orders o\n\
                   where o.name = ? and o.qty > ? and o.created < ?\n\
                   2026-11-12 10:00:00.124 TRACE 1 --- [main] org.hibernate.orm.jdbc.bind : binding parameter [1] as [VARCHAR] - [x]\n\
                   binding parameter [2] as [INTEGER] - [5]\n\
                   binding parameter [3] as [TIMESTAMP] - [2026-11-12 10:30:00.0]\n";
        assert_eq!(
            paste_binds(log).unwrap(),
            "select o.id from orders o\nwhere o.name = 'x' and o.qty > 5 and o.created < CAST('2026-11-12T10:30:00.0' AS datetime2)"
        );
    }

    // Hibernate 6 logs another bind shape, with `<null>` for a null; both must read.
    #[test]
    fn hibernate_six_binds_and_nulls_are_read() {
        let log = "Hibernate: select * from t where a = ? and b = ?\n\
                   binding parameter (1:VARCHAR) <- [null]\n\
                   binding parameter (2:BOOLEAN) <- [true]";
        assert_eq!(
            paste_binds(log).unwrap(),
            "select * from t where a = NULL and b = 1"
        );
    }

    // a `?` in a string literal of the logged SQL took a bind meant for the next mark.
    #[test]
    fn a_question_mark_in_a_logged_string_takes_no_bind() {
        let log = "select '?' as q from t where a = ?\nbinding parameter [1] as [VARCHAR] - [v]";
        assert_eq!(
            paste_binds(log).unwrap(),
            "select '?' as q from t where a = 'v'"
        );
    }

    // fewer binds than marks would have run with a bare `?`, which the server rejects late.
    #[test]
    fn missing_binds_and_missing_sql_are_refused() {
        let short = "select 1 where a = ? and b = ?\nbinding parameter [1] as [INTEGER] - [1]";
        assert!(
            paste_binds(short)
                .unwrap_err()
                .contains("2 parameters but 1 binds")
        );
        assert!(paste_binds("  \n").is_err());
    }

    // 2026-02-31 passed as a date and the server rejected the cast; time and fraction ranges
    // and the T separator must hold the same line.
    #[test]
    fn impossible_dates_and_clocks_stay_text() {
        let bound = bind(
            "SELECT ?, ?, ?, ?, ?",
            &values(&[
                ("?1", "2026-02-31"),
                ("?2", "2024-02-29"),
                ("?3", "2026-11-12T10:30:00"),
                ("?4", "2026-11-12 25:00:00"),
                ("?5", "2026-11-12 10:30:00.12345678"),
            ]),
        );
        assert_eq!(
            bound,
            "SELECT '2026-02-31', CAST('2024-02-29' AS date), \
             CAST('2026-11-12T10:30:00' AS datetime2), '2026-11-12 25:00:00', \
             '2026-11-12 10:30:00.12345678'"
        );
    }

    // binds numbered [2] and [3] for two marks indexed a missing key and panicked the UI thread.
    #[test]
    fn binds_that_do_not_cover_the_positions_are_refused_not_panicked() {
        let log = "select 1 where a = ? and b = ?\n\
                   binding parameter [2] as [INTEGER] - [1]\n\
                   binding parameter [3] as [INTEGER] - [2]";
        assert!(paste_binds(log).unwrap_err().contains("parameter 1"));
    }

    // out of order binds, a `]` in a value, false and an unlisted type each mis-typed a literal.
    #[test]
    fn bind_order_brackets_booleans_and_types_are_kept() {
        let log = "select ? , ?, ?, ?, ?\n\
                   binding parameter [2] as [VARCHAR] - [a]b]]\n\
                   binding parameter [1] as [BOOLEAN] - [false]\n\
                   binding parameter [3] as [NVARCHAR] - [x]\n\
                   binding parameter [4] as [INTEGER] - [abc]\n\
                   binding parameter [5] as [DATE] - [2026-11-12]";
        assert_eq!(
            paste_binds(log).unwrap(),
            "select 0 , 'a]b]', N'x', 'abc', CAST('2026-11-12' AS date)"
        );
    }

    // a p6spy line carries the statement with values already in it.
    #[test]
    fn a_p6spy_line_gives_its_effective_statement() {
        let log = "1731405600000|3|statement|connection 1|2026-11-12 10:00:00|select * from t where a = ?|select * from t where a = 'x'";
        assert_eq!(paste_binds(log).unwrap(), "select * from t where a = 'x'");
    }
}
