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
    /// Whether the provider may be told the name of the server.
    pub share_server: bool,
    /// Whether the provider may be given the text of the last error.
    pub share_error: bool,
}

/// The server name only when `share_server` and the last error only when `share_error`; rows only
/// when `include_rows`, at most 50 of them cut at 200 characters per cell; tables are the
/// catalog objects the SQL names, at most 30.
pub fn build(input: &ContextInput<'_>) -> AiContext {
    AiContext {
        database: input.database.map(|database| DbKey {
            server_name: if input.share_server {
                database.server_name.clone()
            } else {
                String::new()
            },
            database: database.database.clone(),
        }),
        environment: input.environment,
        read_only: input.read_only,
        sql: input.sql.to_owned(),
        selection: input
            .selection
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned),
        last_error: input
            .last_error
            .filter(|_| input.share_error)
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
        if self.database.is_some() || self.environment.is_some() || self.read_only {
            section(&mut out, "Database");
            if let Some(database) = &self.database {
                if !database.server_name.is_empty() {
                    let _ = writeln!(out, "- server: {}", database.server_name);
                }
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
    let _ = writeln!(out, "|{}|", vec!["---"; result.columns.len()].join("|"));
    for row in &result.rows {
        let _ = writeln!(
            out,
            "|{}|",
            row.iter()
                .map(|cell| format!(
                    " {} ",
                    cell.as_deref().map_or_else(|| "NULL".to_owned(), mark)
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
    use crate::conn::config::DbKey;
    use crate::db::catalog::{CatalogObject, Item, ObjectKind};
    use crate::model::result::{ColumnMeta, ResultSet};
    use crate::store::profiles::Environment;

    /// A table with one `id` column.
    fn object(schema: &str, name: &str) -> CatalogObject {
        described(schema, name, ObjectKind::Table, &[("id", "int")])
    }

    fn described(
        schema: &str,
        name: &str,
        kind: ObjectKind,
        columns: &[(&str, &str)],
    ) -> CatalogObject {
        CatalogObject {
            schema: schema.to_owned(),
            name: name.to_owned(),
            kind,
            columns: columns
                .iter()
                .map(|(name, detail)| Item {
                    name: (*name).to_owned(),
                    detail: (*detail).to_owned(),
                })
                .collect(),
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

    /// The rows of a fixture as one slice per row.
    fn slices_of<'a>(rows: &'a [Vec<Option<&'a str>>]) -> Vec<&'a [Option<&'a str>]> {
        rows.iter().map(Vec::as_slice).collect()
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
            share_server: true,
            share_error: true,
        }
    }

    /// The same result set, with its rows allowed.
    fn with_rows<'a>(input: &mut ContextInput<'a>, set: &'a ResultSet) {
        input.result = Some(set);
        input.include_rows = true;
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

    // T-SQL is written in any case: a case-sensitive name, `dbo` or dedup comparison drops or
    // duplicates objects from `## Schema`.
    #[test]
    fn names_match_whatever_case_they_are_written_in() {
        let catalog = [
            object("SALES", "Orders"),
            object("DBO", "orders"),
            object("sales", "CUSTOMERS"),
        ];
        let context = build(&input(
            "SELECT * FROM Orders JOIN CUSTOMERS ON 1 = 1 JOIN ORDERS ON 1 = 1",
            &catalog,
        ));
        assert_eq!(
            context.tables,
            vec![
                object("DBO", "orders"),
                object("SALES", "Orders"),
                object("sales", "CUSTOMERS"),
            ]
        );
    }

    // A qualified name is typed in whatever case the user likes: comparing the schema case-sensitively
    // finds no object at all and drops the table from `## Schema`.
    #[test]
    fn a_qualified_name_matches_a_schema_written_in_another_case() {
        let catalog = [object("SALES", "Orders"), object("dbo", "Orders")];
        let context = build(&input("SELECT * FROM Sales.Orders", &catalog));
        assert_eq!(context.tables, vec![object("SALES", "Orders")]);
    }

    // `[a]]b]` and `"dbo"` are one name each: a matcher that split on `.` without unquoting, or that
    // kept the doubled `]`, would find none of these objects.
    #[test]
    fn bracketed_and_quoted_names_match_their_object() {
        let catalog = [
            object("my schema", "odd name"),
            object("my", "other"),
            object("a]b", "c"),
            object("dbo", "orders"),
        ];
        let context = build(&input(
            "SELECT * FROM [my schema].[odd name] \
             JOIN my.other ON 1 = 1 \
             JOIN [a]]b].[c] ON 1 = 1 \
             JOIN \"dbo\".\"orders\" ON 1 = 1",
            &catalog,
        ));
        assert_eq!(
            context.tables,
            vec![
                object("my schema", "odd name"),
                object("my", "other"),
                object("a]b", "c"),
                object("dbo", "orders"),
            ]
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

    // A view or a procedure named in the SQL has to be described too, and a routine has no columns
    // to list.
    #[test]
    fn every_kind_of_object_is_described() {
        let catalog = [
            described(
                "dbo",
                "v_orders",
                ObjectKind::View,
                &[("id", "int"), ("note", "")],
            ),
            described("dbo", "p_orders", ObjectKind::Procedure, &[]),
            described(
                "sales",
                "f_total",
                ObjectKind::Function,
                &[("total", "money")],
            ),
        ];
        let text = build(&input(
            "SELECT dbo.v_orders.id, sales.f_total() FROM dbo.v_orders; EXEC p_orders",
            &catalog,
        ))
        .render();
        assert!(
            text.contains(
                "CREATE VIEW [dbo].[v_orders] ([id] int, [note])\n\
                 CREATE FUNCTION [sales].[f_total] ([total] money)\n\
                 CREATE PROCEDURE [dbo].[p_orders]\n"
            ),
            "{text}"
        );
    }

    // The tick decides: unticked, no row leaves the machine however full the result is.
    #[test]
    fn result_is_absent_when_rows_are_not_included() {
        let set = result(&["id"], &[&[Some("1")], &[Some("2")]]);
        let mut input = input("SELECT id FROM t", &[]);
        input.result = Some(&set);
        assert!(build(&input).result.is_none());
        input.include_rows = true;
        assert_eq!(build(&input).result.unwrap().row_count, 2);
    }

    // 60 rows of 250 accented characters each: 50 rows reach the context, the count stays 60, the
    // table says it is partial, and cutting at 200 bytes instead of characters would panic.
    #[test]
    fn rows_and_cells_are_cut_to_their_limits() {
        let long = "é".repeat(250);
        let rows: Vec<Vec<Option<&str>>> = (0..60).map(|_| vec![Some(long.as_str())]).collect();
        let set = result(&["text"], &slices_of(&rows));
        let mut input = input("SELECT text FROM t", &[]);
        with_rows(&mut input, &set);
        let context = build(&input);
        let summary = context.result.as_ref().unwrap();
        assert_eq!(summary.row_count, 60);
        assert_eq!(summary.rows.len(), 50);
        assert_eq!(
            summary.rows[0][0].as_deref().unwrap(),
            format!("{}…", "é".repeat(200))
        );
        assert!(context.render().contains("\n(50 of 60 rows)\n"));
    }

    // A cell of exactly 200 characters is whole; one character more is cut and marked.
    #[test]
    fn a_cell_is_cut_after_two_hundred_characters() {
        let whole = "a".repeat(200);
        let over = "b".repeat(201);
        let set = result(&["a", "b"], &[&[Some(whole.as_str()), Some(over.as_str())]]);
        let mut input = input("SELECT a, b FROM t", &[]);
        with_rows(&mut input, &set);
        let summary = build(&input).result.unwrap();
        assert_eq!(summary.rows[0][0].as_deref().unwrap(), whole);
        assert_eq!(
            summary.rows[0][1].as_deref().unwrap(),
            format!("{}…", "b".repeat(200))
        );
    }

    // A result that fits the limit must not be announced as partial: the model would doubt every
    // row it is shown.
    #[test]
    fn a_result_that_fits_says_nothing_about_its_rows() {
        let rows: Vec<Vec<Option<&str>>> = (0..50).map(|_| vec![Some("x")]).collect();
        let set = result(&["text"], &slices_of(&rows));
        let mut input = input("SELECT text FROM t", &[]);
        with_rows(&mut input, &set);
        let text = build(&input).render();
        assert!(!text.contains(" of "), "{text}");
    }

    // A NULL cell rendered as an empty string would read as a value the server never sent.
    #[test]
    fn null_cells_stay_null() {
        let set = result(&["a", "b"], &[&[None, Some("x")]]);
        let mut input = input("SELECT a, b FROM t", &[]);
        with_rows(&mut input, &set);
        assert_eq!(
            build(&input).result.unwrap().rows,
            vec![vec![None, Some("x".to_owned())]]
        );
    }

    // Nothing selected, no error, no result, an empty editor: an empty heading teaches the model to
    // expect content that is not there.
    #[test]
    fn render_omits_empty_sections() {
        let mut filled = input("SELECT 1", &[]);
        filled.selection = Some("  ");
        filled.last_error = Some("\n");
        assert_eq!(
            build(&filled).render(),
            "## Database\n- read-only: yes\n\n## SQL\n```sql\nSELECT 1\n```\n"
        );

        let mut empty = input("  \n", &[]);
        empty.read_only = false;
        empty.selection = Some("  ");
        assert_eq!(build(&empty).render(), "");
    }

    // Order, content, fences and the blank lines between sections, all at once: the provider caches
    // this text, so it has to be exactly this every time.
    #[test]
    fn render_of_a_whole_session() {
        let key = DbKey {
            server_name: "erp-tst".to_owned(),
            database: "AdventureWorks".to_owned(),
        };
        let catalog = [object("dbo", "orders")];
        let set = result(
            &["id", "name"],
            &[&[Some("1"), None], &[Some("2"), Some("a")]],
        );
        let mut input = input("SELECT id, name FROM orders", &catalog);
        input.database = Some(&key);
        input.environment = Some(Environment::Test);
        input.selection = Some("FROM orders");
        input.last_error = Some("Invalid column name 'name'.");
        with_rows(&mut input, &set);
        assert_eq!(
            build(&input).render(),
            r#"## Database
- server: erp-tst
- database: AdventureWorks
- environment: tst
- read-only: yes

## Schema
CREATE TABLE [dbo].[orders] ([id] int)

## SQL
```sql
SELECT id, name FROM orders
```

## Selection
```sql
FROM orders
```

## Last error
```
Invalid column name 'name'.
```

## Result
| id | name |
|---|---|
| 1 | NULL |
| 2 | a |
"#
        );
    }

    // Rows render as a Markdown table with the columns it names and NULL spelled out.
    #[test]
    fn result_rows_render_as_a_markdown_table() {
        let set = result(&["id", "name"], &[&[Some("1"), None]]);
        let mut input = input("SELECT id, name FROM t", &[]);
        with_rows(&mut input, &set);
        let text = build(&input).render();
        assert!(
            text.contains("## Result\n| id | name |\n|---|---|\n| 1 | NULL |\n"),
            "{text}"
        );
    }

    // A cell holding `|`, a line break or a Windows one would otherwise add a column or a row to
    // the table.
    #[test]
    fn render_escapes_pipes_and_line_breaks_in_cells() {
        let set = result(
            &["a", "b", "c", "d"],
            &[&[Some("x|y"), Some("p\nq"), Some("r\r\ns"), Some("t\ru")]],
        );
        let mut input = input("SELECT a, b, c, d FROM t", &[]);
        with_rows(&mut input, &set);
        let text = build(&input).render();
        assert!(text.contains("| x\\|y | p q | r s | t u |\n"), "{text}");
        assert_eq!(text.lines().filter(|line| line.starts_with('|')).count(), 3);
    }

    // `ContextInput` carries no host, user or password to begin with; the exact text is the proof
    // that nothing else reaches the provider either.
    #[test]
    fn render_holds_no_host_user_or_password() {
        let key = DbKey {
            server_name: "erp-tst".to_owned(),
            database: "AdventureWorks".to_owned(),
        };
        let mut input = input("SELECT 1", &[]);
        input.database = Some(&key);
        input.environment = Some(Environment::Test);
        input.read_only = false;
        assert_eq!(
            build(&input).render(),
            "## Database\n- server: erp-tst\n- database: AdventureWorks\n- environment: tst\n\
             - read-only: no\n\n## SQL\n```sql\nSELECT 1\n```\n"
        );
    }
}
