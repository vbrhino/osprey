//! What the app tells the AI about the current session.

use std::fmt::Write as _;

use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, ObjectKind, quote_ident};
use crate::model::result::{ColumnMeta, ResultSet};
use crate::sql::lex::{Token, TokenKind, tokenize};
use crate::store::profiles::Environment;

/// Catalog objects the context holds at most.
const MAX_TABLES: usize = 30;

/// Result rows the context holds at most.
const MAX_ROWS: usize = 50;

/// Characters of one result cell the context holds at most.
const MAX_CELL_CHARS: usize = 200;

/// Words that only name an object when they are quoted, so one of them standing bare in the SQL is
/// grammar rather than a table: the T-SQL reserved words.
const RESERVED: &[&str] = &[
    "ADD",
    "ALL",
    "ALTER",
    "AND",
    "ANY",
    "AS",
    "ASC",
    "AT",
    "AUTHORIZATION",
    "BACKUP",
    "BEGIN",
    "BETWEEN",
    "BREAK",
    "BROWSE",
    "BULK",
    "BY",
    "CASCADE",
    "CASE",
    "CHECK",
    "CHECKPOINT",
    "CLOSE",
    "CLUSTERED",
    "COALESCE",
    "COLLATE",
    "COLUMN",
    "COMMIT",
    "COMPUTE",
    "CONSTRAINT",
    "CONTAINS",
    "CONTAINSTABLE",
    "CONTINUE",
    "CONVERT",
    "CREATE",
    "CROSS",
    "CURRENT",
    "CURRENT_DATE",
    "CURRENT_TIME",
    "CURRENT_TIMESTAMP",
    "CURRENT_USER",
    "CURSOR",
    "DATABASE",
    "DBCC",
    "DEALLOCATE",
    "DECLARE",
    "DEFAULT",
    "DELETE",
    "DENY",
    "DESC",
    "DISK",
    "DISTINCT",
    "DISTRIBUTED",
    "DOUBLE",
    "DROP",
    "DUMP",
    "ELSE",
    "END",
    "ERRLVL",
    "ESCAPE",
    "EXCEPT",
    "EXEC",
    "EXECUTE",
    "EXISTS",
    "EXIT",
    "EXTERNAL",
    "FETCH",
    "FILE",
    "FILLFACTOR",
    "FOR",
    "FOREIGN",
    "FREETEXT",
    "FREETEXTTABLE",
    "FROM",
    "FULL",
    "FUNCTION",
    "GOTO",
    "GRANT",
    "GROUP",
    "HAVING",
    "HOLDLOCK",
    "IDENTITY",
    "IDENTITY_INSERT",
    "IDENTITYCOL",
    "IF",
    "IN",
    "INNER",
    "INSERT",
    "INTERSECT",
    "INTO",
    "IS",
    "JOIN",
    "KEY",
    "KILL",
    "LEFT",
    "LIKE",
    "LINENO",
    "LOAD",
    "MERGE",
    "NATIONAL",
    "NOCHECK",
    "NONCLUSTERED",
    "NOT",
    "NULL",
    "NULLIF",
    "OF",
    "OFF",
    "OFFSETS",
    "ON",
    "OPEN",
    "OPENDATASOURCE",
    "OPENQUERY",
    "OPENROWSET",
    "OPENXML",
    "OPTION",
    "OR",
    "ORDER",
    "OUTER",
    "OVER",
    "PERCENT",
    "PLAN",
    "PRECISION",
    "PRIMARY",
    "PRINT",
    "PROC",
    "PROCEDURE",
    "PUBLIC",
    "RAISERROR",
    "READ",
    "READTEXT",
    "RECONFIGURE",
    "REFERENCES",
    "REPLICATION",
    "RESTORE",
    "RESTRICT",
    "RETURN",
    "REVERT",
    "REVOKE",
    "RIGHT",
    "ROLLBACK",
    "ROWCOUNT",
    "ROWGUIDCOL",
    "RULE",
    "SAVE",
    "SCHEMA",
    "SECURITYAUDIT",
    "SELECT",
    "SEMANTICKEYPHRASETABLE",
    "SEMANTICSIMILARITYDETAILSTABLE",
    "SEMANTICSIMILARITYTABLE",
    "SESSION_USER",
    "SET",
    "SETUSER",
    "SHUTDOWN",
    "SOME",
    "STATISTICS",
    "SYSTEM_USER",
    "TABLE",
    "TABLESAMPLE",
    "TEXTSIZE",
    "THEN",
    "TO",
    "TOP",
    "TRAN",
    "TRANSACTION",
    "TRIGGER",
    "TRUNCATE",
    "TRY_CONVERT",
    "TSEQUAL",
    "UNION",
    "UNIQUE",
    "UNPIVOT",
    "UPDATE",
    "UPDATETEXT",
    "USE",
    "USER",
    "VALUES",
    "VARYING",
    "VIEW",
    "WAITFOR",
    "WHEN",
    "WHERE",
    "WHILE",
    "WITH",
    "WRITETEXT",
];

/// Everything one AI request is told about the session.
#[derive(Clone, Debug, PartialEq)]
pub struct AiContext {
    /// Server and database the session is on.
    pub database: Option<DbKey>,
    /// Environment the profile of this connection is marked with.
    pub environment: Option<Environment>,
    /// Whether the read-only gate holds this connection.
    pub read_only: bool,
    /// The SQL in the editor.
    pub sql: String,
    /// The part of it the user selected.
    pub selection: Option<String>,
    /// The last error the server reported.
    pub last_error: Option<String>,
    /// The objects the SQL names, with their columns.
    pub tables: Vec<CatalogObject>,
    /// The last result set, only when the user allowed rows for this request.
    pub result: Option<ResultSummary>,
}

/// A result set shrunk to what may leave the machine.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultSummary {
    /// Columns of the result set.
    pub columns: Vec<ColumnMeta>,
    /// Rows the result set has, also when `rows` holds fewer.
    pub row_count: usize,
    /// The first rows, at most 50 of them, each cell cut at 200 characters.
    pub rows: Vec<Vec<Option<String>>>,
}

/// The app state a context is built from; a context holds copies of all of it.
pub struct ContextInput<'a> {
    /// Server and database the session is on.
    pub database: Option<&'a DbKey>,
    /// Environment the profile of this connection is marked with.
    pub environment: Option<Environment>,
    /// Whether the read-only gate holds this connection.
    pub read_only: bool,
    /// The SQL in the editor.
    pub sql: &'a str,
    /// The part of it the user selected.
    pub selection: Option<&'a str>,
    /// The last error the server reported.
    pub last_error: Option<&'a str>,
    /// The completion catalog of the current database.
    pub catalog: &'a [CatalogObject],
    /// The last result set.
    pub result: Option<&'a ResultSet>,
    /// Whether the user allowed result rows for this request.
    pub include_rows: bool,
}

/// Rows only when `include_rows`, at most 50 of them cut at 200 characters per cell; tables are the
/// catalog objects the SQL names, at most 30.
pub fn build(input: &ContextInput<'_>) -> AiContext {
    AiContext {
        database: input.database.cloned(),
        environment: input.environment,
        read_only: input.read_only,
        sql: input.sql.to_owned(),
        selection: input
            .selection
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned),
        last_error: input
            .last_error
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned),
        tables: named_tables(input.sql, input.catalog),
        result: input.result.filter(|_| input.include_rows).map(summarize),
    }
}

impl AiContext {
    /// The context as Markdown, in a fixed order with the schema before the parts that change per
    /// request; empty sections are left out.
    pub fn render(&self) -> String {
        let mut out = String::new();
        if self.database.is_some() || self.environment.is_some() {
            section(&mut out, "Database");
            if let Some(database) = &self.database {
                let _ = writeln!(out, "- server: {}", database.server_name);
                let _ = writeln!(out, "- database: {}", database.database);
            }
            if let Some(environment) = self.environment {
                let _ = writeln!(out, "- environment: {}", environment.label());
            }
            let _ = writeln!(
                out,
                "- read-only: {}",
                if self.read_only { "yes" } else { "no" }
            );
        }
        if !self.tables.is_empty() {
            section(&mut out, "Schema");
            for table in &self.tables {
                let _ = writeln!(out, "{}", schema_line(table));
            }
        }
        if !self.sql.trim().is_empty() {
            section(&mut out, "SQL");
            fenced(&mut out, "sql", &self.sql);
        }
        if let Some(selection) = &self.selection {
            section(&mut out, "Selection");
            fenced(&mut out, "sql", selection);
        }
        if let Some(error) = &self.last_error {
            section(&mut out, "Last error");
            fenced(&mut out, "", error);
        }
        if let Some(result) = &self.result {
            section(&mut out, "Result");
            out.push_str(&result_mark(result));
        }
        out
    }
}

/// One identifier of the SQL, and whether the SQL wrote it quoted.
#[derive(Clone)]
struct Name {
    text: String,
    quoted: bool,
}

/// An object the SQL names: with a schema when the SQL writes one.
struct Reference {
    schema: Option<Name>,
    name: Name,
}

/// The catalog objects of `catalog` that `sql` names, in order of first appearance, each once, at most
/// `MAX_TABLES`. A script that does not tokenize names nothing, as the read-only gate refuses it.
fn named_tables(sql: &str, catalog: &[CatalogObject]) -> Vec<CatalogObject> {
    let mut tables: Vec<CatalogObject> = Vec::new();
    for reference in references(sql) {
        if !reference.name.quoted && is_reserved(&reference.name.text) {
            continue;
        }
        for object in matching(&reference, catalog) {
            if tables.iter().any(|held| {
                held.schema.eq_ignore_ascii_case(&object.schema)
                    && held.name.eq_ignore_ascii_case(&object.name)
            }) {
                continue;
            }
            tables.push(object.clone());
            if tables.len() == MAX_TABLES {
                return tables;
            }
        }
    }
    tables
}

/// The names `sql` gives: `[s].[t]` and `s.t` as one name with a schema, a lone `t` without one, and
/// every pair of a longer chain so a qualified column still names the table it reads.
fn references(sql: &str) -> Vec<Reference> {
    let Ok(tokens) = tokenize(sql) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let mut chain: Vec<Name> = Vec::new();
    let mut after_dot = false;
    for token in &tokens {
        match token.kind {
            TokenKind::Word | TokenKind::QuotedIdent => {
                if !chain.is_empty() && !after_dot {
                    close_chain(&mut chain, &mut names);
                }
                chain.push(read(token));
                after_dot = false;
            }
            TokenKind::Punct if token.text == "." => after_dot = true,
            _ => {
                close_chain(&mut chain, &mut names);
                after_dot = false;
            }
        }
    }
    close_chain(&mut chain, &mut names);
    names
}

/// Turns the identifiers read so far into names and forgets them.
fn close_chain(chain: &mut Vec<Name>, names: &mut Vec<Reference>) {
    if chain.len() > 1 {
        for pair in chain.windows(2) {
            names.push(Reference {
                schema: Some(pair[0].clone()),
                name: pair[1].clone(),
            });
        }
    } else if let Some(name) = chain.first() {
        names.push(Reference {
            schema: None,
            name: name.clone(),
        });
    }
    chain.clear();
}

/// The identifier a token names, `[bracketed]` and `"double quoted"` without their quotes.
fn read(token: &Token<'_>) -> Name {
    if token.kind != TokenKind::QuotedIdent {
        return Name {
            text: token.text.to_owned(),
            quoted: false,
        };
    }
    let inner = &token.text[1..token.text.len() - 1];
    let text = if token.text.starts_with('[') {
        inner.replace("]]", "]")
    } else {
        inner.replace("\"\"", "\"")
    };
    Name { text, quoted: true }
}

/// The catalog objects `reference` names: one schema when it gives one, otherwise every schema with
/// `dbo` first.
fn matching<'a>(reference: &Reference, catalog: &'a [CatalogObject]) -> Vec<&'a CatalogObject> {
    let mut found: Vec<&CatalogObject> = catalog
        .iter()
        .filter(|object| object.name.eq_ignore_ascii_case(&reference.name.text))
        .filter(|object| {
            reference
                .schema
                .as_ref()
                .is_none_or(|schema| object.schema.eq_ignore_ascii_case(&schema.text))
        })
        .collect();
    found.sort_by_key(|object| !object.schema.eq_ignore_ascii_case("dbo"));
    found
}

/// Whether `word` is a reserved word, which only names an object when it is quoted.
fn is_reserved(word: &str) -> bool {
    RESERVED
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(word))
}

/// The result set shrunk to its columns, its row count and its first `MAX_ROWS` rows.
fn summarize(result: &ResultSet) -> ResultSummary {
    let rows = (0..result.row_count().min(MAX_ROWS))
        .map(|row| {
            (0..result.columns().len())
                .map(|column| result.cell(row, column).map(cut))
                .collect()
        })
        .collect();
    ResultSummary {
        columns: result.columns().to_vec(),
        row_count: result.row_count(),
        rows,
    }
}

/// Cell text cut at `MAX_CELL_CHARS` characters, an ellipsis marking the cut.
fn cut(cell: &str) -> String {
    let Some((end, _)) = cell.char_indices().nth(MAX_CELL_CHARS) else {
        return cell.to_owned();
    };
    format!("{}…", &cell[..end])
}

/// Starts a section, separated from the one before it.
fn section(out: &mut String, title: &str) {
    if !out.is_empty() {
        out.push('\n');
    }
    let _ = writeln!(out, "## {title}");
}

/// `text` as a fenced block, `language` empty for text that is not SQL.
fn fenced(out: &mut String, language: &str, text: &str) {
    let _ = writeln!(out, "```{language}");
    let _ = writeln!(out, "{}", text.trim());
    let _ = writeln!(out, "```");
}

/// One catalog object as the line that describes it: `CREATE TABLE [dbo].[t] ([id] int, …)`.
fn schema_line(table: &CatalogObject) -> String {
    let head = format!(
        "CREATE {} {}.{}",
        kind_word(table.kind),
        quote_ident(&table.schema),
        quote_ident(&table.name)
    );
    if table.columns.is_empty() {
        return head;
    }
    let columns = table
        .columns
        .iter()
        .map(|column| {
            if column.detail.is_empty() {
                quote_ident(&column.name)
            } else {
                format!("{} {}", quote_ident(&column.name), column.detail)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{head} ({columns})")
}

/// The T-SQL word naming this kind of object.
fn kind_word(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Table => "TABLE",
        ObjectKind::View => "VIEW",
        ObjectKind::Procedure => "PROCEDURE",
        ObjectKind::Function => "FUNCTION",
    }
}

/// The summary as a Markdown table, saying so when rows were left out.
fn result_mark(result: &ResultSummary) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "|{}|",
        result
            .columns
            .iter()
            .map(|column| format!(" {} ", mark(&column.name)))
            .collect::<Vec<_>>()
            .join("|")
    );
    let _ = writeln!(
        out,
        "|{}|",
        "|---".repeat(result.columns.len()).trim_start_matches('|')
    );
    for row in &result.rows {
        let _ = writeln!(
            out,
            "|{}|",
            row.iter()
                .map(|cell| format!(
                    " {} ",
                    cell.as_deref()
                        .map(mark)
                        .unwrap_or_else(|| "NULL".to_owned())
                ))
                .collect::<Vec<_>>()
                .join("|")
        );
    }
    if result.row_count > result.rows.len() {
        let _ = writeln!(
            out,
            "\n({} of {} rows)",
            result.rows.len(),
            result.row_count
        );
    }
    out
}

/// Text as one Markdown table cell: no `|`, no line break of its own.
fn mark(text: &str) -> String {
    text.replace('|', "\\|")
        .replace("\r\n", " ")
        .replace(['\n', '\r'], " ")
}

#[cfg(test)]
mod tests {
    use super::{ContextInput, build};
    use crate::conn::config::{ConnConfig, DbKey};
    use crate::db::catalog::{CatalogObject, Item, ObjectKind};
    use crate::model::result::{ColumnMeta, ResultSet};
    use crate::store::profiles::Environment;

    fn object(schema: &str, name: &str) -> CatalogObject {
        CatalogObject {
            schema: schema.to_owned(),
            name: name.to_owned(),
            kind: ObjectKind::Table,
            columns: vec![Item {
                name: "id".to_owned(),
                detail: "int".to_owned(),
            }],
        }
    }

    fn result(columns: &[&str], rows: &[&[Option<&str>]]) -> ResultSet {
        let mut set = ResultSet::new(
            columns
                .iter()
                .map(|name| ColumnMeta {
                    name: (*name).to_owned(),
                    type_name: "int".to_owned(),
                })
                .collect(),
        );
        for row in rows {
            for cell in row.iter() {
                set.push_cell(|arena| match cell {
                    Some(text) => {
                        arena.push_str(text);
                        true
                    }
                    None => false,
                })
                .unwrap();
            }
        }
        set
    }

    fn input<'a>(sql: &'a str, catalog: &'a [CatalogObject]) -> ContextInput<'a> {
        ContextInput {
            database: None,
            environment: None,
            read_only: true,
            sql,
            selection: None,
            last_error: None,
            catalog,
            result: None,
            include_rows: false,
        }
    }

    // A bare table name lives in an unknown schema: matching only `dbo` would drop it, matching in
    // catalog order would hand the AI the wrong one of two.
    #[test]
    fn bare_name_matches_every_schema_with_dbo_first() {
        let catalog = [
            object("sales", "orders"),
            object("dbo", "orders"),
            object("sales", "customers"),
        ];
        let context = build(&input(
            "SELECT * FROM orders JOIN customers ON 1 = 1",
            &catalog,
        ));
        assert_eq!(
            context.tables,
            vec![
                object("dbo", "orders"),
                object("sales", "orders"),
                object("sales", "customers"),
            ]
        );
    }

    // `[my schema].[odd name]` and `my.other` name one object each: a matcher that split on `.`
    // without unquoting would find neither.
    #[test]
    fn bracketed_and_dotted_names_match_their_object() {
        let catalog = [
            object("my schema", "odd name"),
            object("my", "other"),
            object("dbo", "orders"),
        ];
        let context = build(&input(
            "SELECT * FROM [my schema].[odd name] JOIN my.other ON 1 = 1",
            &catalog,
        ));
        assert_eq!(
            context.tables,
            vec![object("my schema", "odd name"), object("my", "other")]
        );
    }

    // Only the last two parts of a chain would read `dbo.orders.id` as table `id` and miss `orders`.
    #[test]
    fn qualified_column_reference_names_its_table() {
        let catalog = [object("dbo", "orders"), object("dbo", "id")];
        let context = build(&input("SELECT dbo.orders.id FROM dbo.orders", &catalog));
        assert_eq!(context.tables, vec![object("dbo", "orders")]);
    }

    // A name in a comment or a string is not a reference: the AI would be told about a table the SQL
    // never touches.
    #[test]
    fn names_in_comments_and_strings_are_not_tables() {
        let catalog = [object("dbo", "orders")];
        let context = build(&input(
            "-- orders\n/* orders */\nSELECT 'orders' AS o, N'[dbo].[orders]' AS q",
            &catalog,
        ));
        assert!(context.tables.is_empty());
    }

    // A half-typed script does not tokenize: like the read-only gate it fails closed rather than
    // guessing a schema from a broken token stream.
    #[test]
    fn a_script_that_does_not_tokenize_names_no_tables() {
        let catalog = [object("dbo", "orders")];
        let context = build(&input("SELECT * FROM orders WHERE a = 'oops", &catalog));
        assert!(context.tables.is_empty());
    }

    // A table really named `order` is only reachable quoted; bare, `ORDER` is grammar and naming it
    // would fill the context with an unrelated table.
    #[test]
    fn reserved_words_are_tables_only_when_quoted() {
        let catalog = [object("dbo", "order"), object("dbo", "orders")];
        let context = build(&input("SELECT id FROM orders ORDER BY id", &catalog));
        assert_eq!(context.tables, vec![object("dbo", "orders")]);
        let context = build(&input("SELECT * FROM [order]", &catalog));
        assert_eq!(context.tables, vec![object("dbo", "order")]);
    }

    // The same table named twice would otherwise be described twice, and a script over the limit has
    // to stop at 30 objects.
    #[test]
    fn tables_are_deduplicated_and_capped() {
        let catalog = [object("dbo", "t0"), object("sales", "t0")];
        let context = build(&input("SELECT * FROM t0 JOIN t0 ON 1 = 1", &catalog));
        assert_eq!(
            context.tables,
            vec![object("dbo", "t0"), object("sales", "t0")]
        );

        let catalog: Vec<CatalogObject> =
            (0..40).map(|n| object("dbo", &format!("t{n}"))).collect();
        let sql = catalog
            .iter()
            .map(|table| format!("SELECT * FROM {}", table.name))
            .collect::<Vec<_>>()
            .join(" UNION ALL ");
        assert_eq!(build(&input(&sql, &catalog)).tables.len(), 30);
    }

    // The tick decides: unticked, no row leaves the machine however full the result is.
    #[test]
    fn result_is_absent_when_rows_are_not_included() {
        let set = result(&["id"], &[&[Some("1")], &[Some("2")]]);
        let mut input = input("SELECT id FROM t", &[]);
        input.result = Some(&set);
        let context = build(&input);
        assert!(context.result.is_none());
        input.include_rows = true;
        assert_eq!(build(&input).result.unwrap().row_count, 2);
    }

    // 60 rows of 250 characters each: 50 rows reach the context, the count stays 60, and cutting at
    // 200 bytes instead of characters would panic inside the accented text.
    #[test]
    fn rows_and_cells_are_cut_to_their_limits() {
        let long = "é".repeat(250);
        let rows: Vec<Vec<Option<&str>>> = (0..60).map(|_| vec![Some(long.as_str())]).collect();
        let rows: Vec<&[Option<&str>]> = rows.iter().map(Vec::as_slice).collect();
        let set = result(&["text"], &rows);
        let mut input = input("SELECT text FROM t", &[]);
        input.result = Some(&set);
        input.include_rows = true;
        let summary = build(&input).result.unwrap();
        assert_eq!(summary.row_count, 60);
        assert_eq!(summary.rows.len(), 50);
        assert_eq!(
            summary.rows[0][0].as_deref().unwrap(),
            format!("{}…", "é".repeat(200))
        );
    }

    // A NULL cell rendered as an empty string would read as a value the server never sent.
    #[test]
    fn null_cells_stay_null() {
        let set = result(&["a", "b"], &[&[None, Some("x")]]);
        let mut input = input("SELECT a, b FROM t", &[]);
        input.result = Some(&set);
        input.include_rows = true;
        assert_eq!(
            build(&input).result.unwrap().rows,
            vec![vec![None, Some("x".to_owned())]]
        );
    }

    // Nothing selected, no error, no result: an empty heading teaches the model to expect content
    // that is not there.
    #[test]
    fn render_omits_empty_sections() {
        assert_eq!(
            build(&input("SELECT 1", &[])).render(),
            "## SQL\n```sql\nSELECT 1\n```\n"
        );
    }

    // The schema has to come before the parts that change per request so a provider can cache it, and
    // the same context has to render the same text twice.
    #[test]
    fn render_keeps_section_order_stable() {
        let key = DbKey {
            server_name: "erp-tst".to_owned(),
            database: "AdventureWorks".to_owned(),
        };
        let catalog = [object("dbo", "orders")];
        let set = result(&["id"], &[&[Some("1")]]);
        let mut input = input("SELECT id FROM orders", &catalog);
        input.database = Some(&key);
        input.environment = Some(Environment::Test);
        input.selection = Some("FROM orders");
        input.last_error = Some("Invalid column name 'id'.");
        input.result = Some(&set);
        input.include_rows = true;
        let context = build(&input);
        let text = context.render();
        assert_eq!(text, context.render());
        let mut after = 0;
        for heading in [
            "## Database",
            "## Schema",
            "## SQL",
            "## Selection",
            "## Last error",
            "## Result",
        ] {
            let at = text[after..]
                .find(heading)
                .unwrap_or_else(|| panic!("{heading} missing"));
            after += at + heading.len();
        }
        assert!(text.contains("CREATE TABLE [dbo].[orders] ([id] int)"));
    }

    // Rows render as a Markdown table, NULL spelled out, and the rows left out are named.
    #[test]
    fn result_rows_render_as_a_markdown_table() {
        let set = result(
            &["id", "name"],
            &[&[Some("1"), None], &[Some("2"), Some("a")]],
        );
        let mut input = input("SELECT id, name FROM t", &[]);
        input.result = Some(&set);
        input.include_rows = true;
        let text = build(&input).render();
        assert!(
            text.contains("| id | name |\n|---|---|\n| 1 | NULL |\n| 2 | a |\n"),
            "{text}"
        );
    }

    // A cell holding `|` or a line break would otherwise add a column or a row to the table.
    #[test]
    fn render_escapes_pipes_and_line_breaks_in_cells() {
        let set = result(&["a", "b"], &[&[Some("x|y"), Some("p\nq")]]);
        let mut input = input("SELECT a, b FROM t", &[]);
        input.result = Some(&set);
        input.include_rows = true;
        let text = build(&input).render();
        assert!(text.contains("| x\\|y | p q |\n"), "{text}");
        assert_eq!(text.lines().filter(|line| line.starts_with('|')).count(), 3);
    }

    // The app builds this from a full ConnConfig: what reaches the provider is the database key the
    // server reports, never the host, login or password.
    #[test]
    fn render_holds_no_host_user_or_password() {
        let config = ConnConfig {
            host: "db.internal.example.test".to_owned(),
            port: 1433,
            database: Some("AdventureWorks".to_owned()),
            user: "sa".to_owned(),
            password: "secret".to_owned(),
            ..ConnConfig::default()
        };
        let key = DbKey {
            server_name: "erp-tst".to_owned(),
            database: "AdventureWorks".to_owned(),
        };
        let mut input = input("SELECT 1", &[]);
        input.database = Some(&key);
        input.environment = Some(Environment::Test);
        input.read_only = false;
        let text = build(&input).render();
        assert_eq!(
            text,
            "## Database\n- server: erp-tst\n- database: AdventureWorks\n- environment: tst\n\
             - read-only: no\n\n## SQL\n```sql\nSELECT 1\n```\n"
        );
        for secret in [&config.host, &config.user, &config.password] {
            assert!(
                !text.contains(secret.as_str()),
                "{secret} reached the prompt"
            );
        }
    }
}
