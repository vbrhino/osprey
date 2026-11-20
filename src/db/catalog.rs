//! The catalog queries: the children of a node in the object tree, the source of one object, and the
//! completion catalog of a whole database.

use crate::sql::script_as::{
    ScriptColumn, ScriptForeignKey, ScriptKey, ScriptParameter, ScriptSubject,
};
use crate::sql::slow::{IndexLeads, TableFacts};
use tiberius::{Client, Row, ToSql};
use tokio::net::TcpStream;
use tokio_util::compat::Compat;

pub use crate::engine::event::Item;

/// The kind of object a branch of the object tree lists, in the order the tree lists its branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectKind {
    /// Tables the user created.
    Table,
    /// Views.
    View,
    /// Procedures, in T-SQL and CLR.
    Procedure,
    /// Scalar, inline and table-valued functions, in T-SQL and CLR.
    Function,
}

/// A point in the object tree whose children one query lists.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    /// The root: the databases this login can open.
    Databases,
    /// Every object of one database, in one answer: [`DbObject`], not [`Item`].
    Contents {
        /// Database whose objects are listed.
        database: String,
    },
    /// The schemas of one database that hold objects. A client that reads one level at a time; the
    /// tree lists a whole database with [`Node::Contents`].
    Schemas {
        /// Database as the server names it.
        database: String,
    },
    /// The objects of one kind in one schema. A client that reads one level at a time; the tree
    /// lists a whole database with [`Node::Contents`].
    Objects {
        /// Database the schema lives in.
        database: String,
        /// Schema whose objects are listed.
        schema: String,
        /// Which kind of object to list.
        kind: ObjectKind,
    },
    /// The columns of one object.
    Columns {
        /// Database the object lives in.
        database: String,
        /// Schema the object lives in.
        schema: String,
        /// Object whose columns are listed.
        object: String,
    },
}

/// One object of a database as the tree lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbObject {
    /// Schema the object belongs to.
    pub schema: String,
    /// Name of the object as the server names it.
    pub name: String,
    /// Which kind of object this is.
    pub kind: ObjectKind,
    /// Rows of a table as the server's partition metadata counts them; `None` for an object that
    /// holds no rows of its own, and for a count the server withholds.
    pub rows: Option<u64>,
}

/// One object of a database with its columns: what completion, quick search and go-to-definition read.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogObject {
    /// Schema the object belongs to.
    pub schema: String,
    /// Name of the object as the server names it.
    pub name: String,
    /// Which kind of object this is.
    pub kind: ObjectKind,
    /// Columns in declared order; empty for an object that has none.
    pub columns: Vec<Item>,
}

/// Every kind: a schema is worth showing once it holds an object of any of them. A new `ObjectKind`
/// variant belongs here too, or the schema filter hides schemas holding only that kind.
const KINDS: [ObjectKind; 4] = [
    ObjectKind::Table,
    ObjectKind::View,
    ObjectKind::Procedure,
    ObjectKind::Function,
];

/// The detail of a column: its type with length or precision, then its nullability.
const COLUMN_DETAIL: &str = "CAST(t.name \
    + CASE \
        WHEN t.name IN ('char', 'varchar', 'binary', 'varbinary') THEN \
            CASE WHEN c.max_length = -1 THEN '(max)' \
                 ELSE '(' + CAST(c.max_length AS varchar(11)) + ')' END \
        WHEN t.name IN ('nchar', 'nvarchar') THEN \
            CASE WHEN c.max_length = -1 THEN '(max)' \
                 ELSE '(' + CAST(c.max_length / 2 AS varchar(11)) + ')' END \
        WHEN t.name IN ('decimal', 'numeric') THEN \
            '(' + CAST(c.precision AS varchar(11)) + ',' + CAST(c.scale AS varchar(11)) + ')' \
        ELSE '' \
    END \
    + CASE WHEN c.is_nullable = 1 THEN ' null' ELSE ' not null' END \
    AS nvarchar(max))";

impl ObjectKind {
    /// The `sys.objects` type codes this kind covers.
    fn type_codes(self) -> &'static [&'static str] {
        match self {
            Self::Table => &["U"],
            Self::View => &["V"],
            Self::Procedure => &["P", "PC"],
            Self::Function => &["FN", "IF", "TF", "FS", "FT"],
        }
    }
}

/// The type codes of `kinds` as a SQL `IN (…)` list; the codes come from this file, never from a user.
fn type_codes_in(kinds: &[ObjectKind]) -> String {
    kinds
        .iter()
        .flat_map(|kind| kind.type_codes())
        .map(|code| format!("'{code}'"))
        .collect::<Vec<String>>()
        .join(", ")
}

/// `[name]` with every `]` doubled.
pub fn quote_ident(name: &str) -> String {
    format!("[{}]", name.replace(']', "]]"))
}

/// `[schema].[object]`, the way this app names an object in a parameter and in a message.
fn qualified(schema: &str, object: &str) -> String {
    format!("{}.{}", quote_ident(schema), quote_ident(object))
}

/// The query listing the children of `node`, and its parameters (`@P1`, `@P2`, … in order). The
/// children of a [`Node::Contents`] are [`DbObject`]s rather than [`Item`]s, read from the
/// statement [`contents_query`] builds for it.
pub fn children_query(node: &Node) -> (String, Vec<String>) {
    match node {
        Node::Databases => (
            "SELECT name, state_desc AS detail \
             FROM sys.databases \
             WHERE HAS_DBACCESS(name) = 1 \
             ORDER BY name"
                .to_owned(),
            Vec::new(),
        ),
        Node::Contents { database } => (contents_query(database), Vec::new()),
        Node::Schemas { database } => {
            let db = quote_ident(database);
            let codes = type_codes_in(&KINDS);
            (
                format!(
                    "SELECT s.name, CAST(N'' AS nvarchar(max)) AS detail \
                     FROM {db}.sys.schemas s \
                     WHERE EXISTS (SELECT 1 FROM {db}.sys.objects o \
                                   WHERE o.schema_id = s.schema_id \
                                     AND o.type IN ({codes})) \
                     ORDER BY s.name"
                ),
                Vec::new(),
            )
        }
        Node::Objects {
            database,
            schema,
            kind,
        } => {
            let db = quote_ident(database);
            let codes = type_codes_in(&[*kind]);
            (
                format!(
                    "SELECT o.name, CAST(N'' AS nvarchar(max)) AS detail \
                     FROM {db}.sys.objects o \
                     JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
                     WHERE s.name = @P1 AND o.type IN ({codes}) \
                     ORDER BY o.name"
                ),
                vec![schema.clone()],
            )
        }
        Node::Columns {
            database,
            schema,
            object,
        } => {
            let db = quote_ident(database);
            (
                format!(
                    "SELECT c.name, {COLUMN_DETAIL} AS detail \
                     FROM {db}.sys.columns c \
                     JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
                     WHERE c.object_id = OBJECT_ID(@P1) \
                     ORDER BY c.column_id"
                ),
                vec![format!("{db}.{}", qualified(schema, object))],
            )
        }
    }
}

/// The one statement listing every object of `database` the tree shows, with its schema, its
/// `sys.objects` type code and its row count. The count comes from `sys.partitions` metadata in the
/// same statement — a `LEFT JOIN`, so an object without partitions of its own (a view, a procedure)
/// has no count — and never from the partition statistics, which ask for more than the right to see
/// the object.
fn contents_query(database: &str) -> String {
    let db = quote_ident(database);
    let codes = type_codes_in(&KINDS);
    format!(
        "SELECT s.name, o.name, o.type, pc.counted \
         FROM {db}.sys.objects o \
         JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
         LEFT JOIN (SELECT object_id, SUM(rows) AS counted \
                    FROM {db}.sys.partitions WHERE index_id < 2 GROUP BY object_id) pc \
              ON pc.object_id = o.object_id \
         WHERE o.type IN ({codes}) \
         ORDER BY s.name, o.name"
    )
}

/// The source of one object: the text the server kept in `sys.sql_modules` of the named database for
/// a view, procedure or function, and a `CREATE TABLE` of its columns and primary key for a table;
/// one row, no row for an unknown name.
pub fn definition_query(database: &str, schema: &str, object: &str) -> (String, Vec<String>) {
    let db = quote_ident(database);
    let codes = type_codes_in(&KINDS);
    (
        format!(
            "SELECT CASE WHEN o.type = 'U' THEN \
                N'CREATE TABLE ' + QUOTENAME(s.name) + N'.' + QUOTENAME(o.name) + N' (' \
                + cols.lines \
                + CASE WHEN pk.line IS NULL THEN N'' ELSE CHAR(10) + pk.line END \
                + CHAR(10) + N');' \
                ELSE src.definition END AS definition \
             FROM {db}.sys.objects o \
             JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
             CROSS APPLY (SELECT STRING_AGG(CHAR(10) + QUOTENAME(c.name) + N' ' \
                          + UPPER({COLUMN_DETAIL}), N'') \
                          WITHIN GROUP (ORDER BY c.column_id) AS lines \
                          FROM {db}.sys.columns c \
                          JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
                          WHERE c.object_id = o.object_id) cols \
             OUTER APPLY (SELECT N'CONSTRAINT ' + QUOTENAME(i.name) + N' PRIMARY KEY (' \
                          + STRING_AGG(CAST(QUOTENAME(c.name) AS nvarchar(max)), N', ') \
                            WITHIN GROUP (ORDER BY ic.key_ordinal) + N')' AS line \
                          FROM {db}.sys.indexes i \
                          JOIN {db}.sys.index_columns ic ON ic.object_id = i.object_id \
                               AND ic.index_id = i.index_id \
                          JOIN {db}.sys.columns c ON c.object_id = ic.object_id \
                               AND c.column_id = ic.column_id \
                          WHERE i.object_id = o.object_id AND i.is_primary_key = 1 \
                          GROUP BY i.name) pk \
             OUTER APPLY (SELECT m.definition \
                          FROM {db}.sys.sql_modules m \
                          WHERE m.object_id = o.object_id) src \
             WHERE o.object_id = OBJECT_ID(@P1) AND o.type IN ({codes})"
        ),
        vec![format!("{db}.{}", qualified(schema, object))],
    )
}

/// One row per (object, column) of `database` (schema, object, `sys.objects` type code, column and
/// column detail) for every kind the explorer lists; an object without columns has one row with a
/// NULL column.
pub fn catalog_query(database: &str) -> String {
    let db = quote_ident(database);
    let codes = type_codes_in(&KINDS);
    format!(
        "SELECT s.name, o.name, o.type, c.name, \
         CASE WHEN c.column_id IS NULL THEN CAST(NULL AS nvarchar(max)) ELSE {COLUMN_DETAIL} END \
         FROM {db}.sys.objects o \
         JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
         LEFT JOIN {db}.sys.columns c ON c.object_id = o.object_id \
         LEFT JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
         WHERE o.type IN ({codes}) \
         ORDER BY s.name, o.name, c.column_id"
    )
}

/// Where a search term was found in an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchIn {
    /// The name of the object.
    Name,
    /// The name of one of its columns.
    Column,
    /// The text of its definition in `sys.sql_modules`.
    Source,
}

/// One place a search term was found: an object of a database and where in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    /// Database the object lives in.
    pub database: String,
    /// Schema the object lives in.
    pub schema: String,
    /// Name of the object.
    pub object: String,
    /// Which kind of object it is.
    pub kind: ObjectKind,
    /// Where the term was found.
    pub matched: MatchIn,
    /// The matching column for [`MatchIn::Column`]; empty otherwise.
    pub column: String,
}

/// `term` as a `LIKE` pattern matching it anywhere, with `\` as the escape character.
fn like_pattern(term: &str) -> String {
    let mut pattern = String::with_capacity(term.len() + 2);
    pattern.push('%');
    for letter in term.chars() {
        if matches!(letter, '%' | '_' | '[' | '\\') {
            pattern.push('\\');
        }
        pattern.push(letter);
    }
    pattern.push('%');
    pattern
}

/// One row per place `term` occurs in `database`: object name, column name and definition text of
/// every kind the explorer lists (schema, object, `sys.objects` type code, where, column), and its
/// parameter (`@P1`, the `LIKE` pattern).
pub fn search_query(database: &str, term: &str) -> (String, Vec<String>) {
    let db = quote_ident(database);
    let codes = type_codes_in(&KINDS);
    (
        format!(
            "SELECT s.name, o.name, o.type, N'name', CAST(NULL AS nvarchar(max)) \
             FROM {db}.sys.objects o \
             JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
             WHERE o.type IN ({codes}) AND o.name LIKE @P1 ESCAPE N'\\' \
             UNION ALL \
             SELECT s.name, o.name, o.type, N'column', c.name \
             FROM {db}.sys.objects o \
             JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
             JOIN {db}.sys.columns c ON c.object_id = o.object_id \
             WHERE o.type IN ({codes}) AND c.name LIKE @P1 ESCAPE N'\\' \
             UNION ALL \
             SELECT s.name, o.name, o.type, N'source', CAST(NULL AS nvarchar(max)) \
             FROM {db}.sys.objects o \
             JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
             JOIN {db}.sys.sql_modules m ON m.object_id = o.object_id \
             WHERE o.type IN ({codes}) AND m.definition LIKE @P1 ESCAPE N'\\' \
             ORDER BY 1, 2, 4, 5"
        ),
        vec![like_pattern(term)],
    )
}

/// Every place `term` occurs in `database` on `client`, ordered by schema and object.
pub async fn search(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    term: &str,
) -> Result<Vec<SearchHit>, String> {
    let (sql, names) = search_query(database, term);
    let rows = first_result(client, &sql, &names).await?;

    rows.iter()
        .map(|row| {
            let code = required(row, 2)?.trim();
            let matched = match required(row, 3)? {
                "name" => MatchIn::Name,
                "column" => MatchIn::Column,
                _ => MatchIn::Source,
            };
            Ok(SearchHit {
                database: database.to_owned(),
                schema: required(row, 0)?.to_owned(),
                object: required(row, 1)?.to_owned(),
                kind: kind_for_code(code).ok_or_else(|| format!("unknown object type: {code}"))?,
                matched,
                column: text(row, 4)?,
            })
        })
        .collect()
}

/// Runs the query of `node` on `client` and collects one [`Item`] per row (columns: name, detail);
/// a failure of the driver or the server becomes its message. [`Node::Contents`] is the exception:
/// its four columns are read by [`contents`], which keeps schema, kind and row count.
pub async fn children(
    client: &mut Client<Compat<TcpStream>>,
    node: &Node,
) -> Result<Vec<Item>, String> {
    let (sql, names) = children_query(node);
    let rows = first_result(client, &sql, &names).await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(Item {
            name: text(row, 0)?,
            detail: text(row, 1)?,
        });
    }
    Ok(items)
}

/// Every object of `database` on `client` with its kind and row count, in the order the server
/// listed them.
pub async fn contents(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
) -> Result<Vec<DbObject>, String> {
    let rows = first_result(client, &contents_query(database), &[]).await?;

    rows.iter()
        .map(|row| {
            let code = required(row, 2)?.trim();
            Ok(DbObject {
                schema: required(row, 0)?.to_owned(),
                name: required(row, 1)?.to_owned(),
                kind: kind_for_code(code).ok_or_else(|| format!("unknown object type: {code}"))?,
                rows: row_count(row, 3)?,
            })
        })
        .collect()
}

/// Column `column` of `row` as a row count: SQL NULL as `None`, a value that is not a whole number
/// of rows as a message instead of a guessed count.
fn row_count(row: &Row, column: usize) -> Result<Option<u64>, String> {
    let counted = row
        .try_get::<i64, _>(column)
        .map_err(|error| error.to_string())?;
    counted
        .map(u64::try_from)
        .transpose()
        .map_err(|error| error.to_string())
}

/// The source of one object on `client`; `not found` when the server has no such object, `no
/// definition` when it withholds the source.
pub async fn definition(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    schema: &str,
    object: &str,
) -> Result<String, String> {
    let (sql, names) = definition_query(database, schema, object);
    let rows = first_result(client, &sql, &names).await?;
    let answer = rows.first().map(|row| text_at(row, 0)).transpose()?;

    definition_text(answer, schema, object)
}

/// What the definition query answered for `[schema].[object]`: the source, no source because the
/// server withholds it (`Some(None)`), or no row at all because there is no such object (`None`).
fn definition_text(
    answer: Option<Option<&str>>,
    schema: &str,
    object: &str,
) -> Result<String, String> {
    let name = qualified(schema, object);

    match answer {
        Some(Some(source)) => Ok(source.to_owned()),
        Some(None) => Err(format!("no definition: {name}")),
        None => Err(format!("not found: {name}")),
    }
}

/// One row of the catalog query as the fold reads it: schema, object, `sys.objects` type code (fixed
/// width, so a one-letter code comes space-padded) and, where the object has one, a column with its
/// detail.
struct CatalogRow<'a> {
    schema: &'a str,
    name: &'a str,
    code: &'a str,
    column: Option<Item>,
}

/// Every object of `database` on `client` with its columns, in the order the catalog query returns
/// them.
pub async fn catalog(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
) -> Result<Vec<CatalogObject>, String> {
    let sql = catalog_query(database);
    let rows = first_result(client, &sql, &[]).await?;

    fold_catalog(rows.iter().map(|row| {
        let column = match text_opt(row, 3)? {
            Some(name) => Some(Item {
                name,
                detail: text(row, 4)?,
            }),
            None => None,
        };
        Ok(CatalogRow {
            schema: required(row, 0)?,
            name: required(row, 1)?,
            code: required(row, 2)?,
            column,
        })
    }))
}

/// One [`CatalogObject`] per object, folding the rows of one object onto each other and keeping the
/// order the query returned; a type code this app does not list is a message, not a guessed kind.
fn fold_catalog<'a>(
    rows: impl IntoIterator<Item = Result<CatalogRow<'a>, String>>,
) -> Result<Vec<CatalogObject>, String> {
    let mut objects: Vec<CatalogObject> = Vec::new();

    for row in rows {
        let CatalogRow {
            schema,
            name,
            code,
            column,
        } = row?;
        let code = code.trim();
        let kind = kind_for_code(code).ok_or_else(|| format!("unknown object type: {code}"))?;

        match objects.last_mut() {
            Some(last) if last.schema == schema && last.name == name && last.kind == kind => {
                if let Some(column) = column {
                    last.columns.push(column);
                }
            }
            _ => objects.push(CatalogObject {
                schema: schema.to_owned(),
                name: name.to_owned(),
                kind,
                columns: column.into_iter().collect(),
            }),
        }
    }
    Ok(objects)
}

/// The kind a `sys.objects` type code names; `None` for a code this app does not list.
fn kind_for_code(code: &str) -> Option<ObjectKind> {
    KINDS
        .into_iter()
        .find(|kind| kind.type_codes().contains(&code))
}

/// Runs `sql` with `names` as its `@P…` parameters and reads every row of its first result set.
async fn first_result(
    client: &mut Client<Compat<TcpStream>>,
    sql: &str,
    names: &[String],
) -> Result<Vec<Row>, String> {
    let params: Vec<&dyn ToSql> = names.iter().map(|name| name as &dyn ToSql).collect();

    client
        .query(sql, params.as_slice())
        .await
        .map_err(|error| error.to_string())?
        .into_first_result()
        .await
        .map_err(|error| error.to_string())
}

/// Column `column` of `row` borrowed from the row, SQL NULL as `None`; a column that is not text is a
/// broken catalog query, told as a message instead of a panic on the DB thread.
fn text_at(row: &Row, column: usize) -> Result<Option<&str>, String> {
    row.try_get::<&str, _>(column)
        .map_err(|error| error.to_string())
}

/// Column `column` of `row` as text, SQL NULL as the empty string.
fn text(row: &Row, column: usize) -> Result<String, String> {
    text_at(row, column).map(|value| value.unwrap_or_default().to_owned())
}

/// Column `column` of `row` as text, SQL NULL as `None`.
fn text_opt(row: &Row, column: usize) -> Result<Option<String>, String> {
    text_at(row, column).map(|value| value.map(str::to_owned))
}

/// Column `column` of `row` as text; a NULL where the catalog always has a value is a broken query.
fn required(row: &Row, column: usize) -> Result<&str, String> {
    text_at(row, column)?
        .ok_or_else(|| format!("the catalog query found no value in column {column}"))
}

/// One object of a database as schema compare reads it: the source of a view, procedure or function,
/// the lines of the columns of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaObject {
    /// Schema the object belongs to.
    pub schema: String,
    /// Name of the object as the server names it.
    pub name: String,
    /// Which kind of object this is.
    pub kind: ObjectKind,
    /// What is compared: the source of a module, one line per column (name, type, nullability) of a
    /// table; empty for an object whose source the server does not keep.
    pub text: String,
}

/// One row per object of `database` (schema, object, `sys.objects` type code, text) for every kind the
/// explorer lists, ordered by schema and object.
pub fn schema_query(database: &str) -> String {
    let db = quote_ident(database);
    let codes = type_codes_in(&KINDS);
    format!(
        "SELECT s.name, o.name, o.type, \
         CASE WHEN o.type = 'U' THEN cols.lines ELSE m.definition END \
         FROM {db}.sys.objects o \
         JOIN {db}.sys.schemas s ON s.schema_id = o.schema_id \
         LEFT JOIN {db}.sys.sql_modules m ON m.object_id = o.object_id \
         OUTER APPLY (SELECT STRING_AGG(CAST(QUOTENAME(c.name) + N' ' \
                      + UPPER({COLUMN_DETAIL}) AS nvarchar(max)), CHAR(10)) \
                      WITHIN GROUP (ORDER BY c.column_id) AS lines \
                      FROM {db}.sys.columns c \
                      JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
                      WHERE c.object_id = o.object_id AND o.type = 'U') cols \
         WHERE o.type IN ({codes}) \
         ORDER BY s.name, o.name"
    )
}

/// Every object of `database` on `client` with the text schema compare sets side by side.
pub async fn schema(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
) -> Result<Vec<SchemaObject>, String> {
    let sql = schema_query(database);
    let rows = first_result(client, &sql, &[]).await?;

    rows.iter()
        .map(|row| {
            let code = required(row, 2)?.trim();
            Ok(SchemaObject {
                schema: required(row, 0)?.to_owned(),
                name: required(row, 1)?.to_owned(),
                kind: kind_for_code(code).ok_or_else(|| format!("unknown object type: {code}"))?,
                text: text(row, 3)?,
            })
        })
        .collect()
}

/// One column of a table as the details view lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailColumn {
    /// Name of the column.
    pub name: String,
    /// Type with length or precision, then its nullability.
    pub type_detail: String,
    /// The default expression as the server keeps it; empty for a column without a default.
    pub default: String,
    /// Whether the server numbers this column itself.
    pub identity: bool,
}

/// One index of a table: its key columns in key order and, apart from them, its included columns.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexDetail {
    /// Name of the index.
    pub name: String,
    /// What the server calls its kind, such as `CLUSTERED` or `NONCLUSTERED`.
    pub kind: String,
    /// Whether the index rejects duplicate keys.
    pub unique: bool,
    /// Whether the index backs the primary key.
    pub primary_key: bool,
    /// The filter expression of a filtered index; empty for an index over all rows.
    pub filter: String,
    /// Key columns in key order.
    pub keys: Vec<String>,
    /// Columns the index carries without sorting on them.
    pub includes: Vec<String>,
}

/// One foreign key, however many columns it pairs.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignKey {
    /// Name of the constraint.
    pub name: String,
    /// `[schema].[table]` on the other end of the key.
    pub table: String,
    /// One pair per key column: the column of this table, then the column of the other one.
    pub pairs: Vec<(String, String)>,
}

/// The rows and the space of a table; a part the server would not tell is `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableSize {
    /// Rows in the table.
    pub rows: Option<u64>,
    /// Megabytes the table's own data takes; `None` without `VIEW DATABASE STATE`.
    pub data_mb: Option<f64>,
    /// Megabytes its other indexes take; `None` without `VIEW DATABASE STATE`.
    pub index_mb: Option<f64>,
}

/// Everything the details view of a table shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableDetails {
    /// Columns in declared order.
    pub columns: Vec<DetailColumn>,
    /// Indexes, the heap excluded.
    pub indexes: Vec<IndexDetail>,
    /// Foreign keys this table has on other tables.
    pub references: Vec<ForeignKey>,
    /// Foreign keys other tables have on this one.
    pub referenced_by: Vec<ForeignKey>,
    /// Names of the triggers on the table.
    pub triggers: Vec<String>,
    /// Row count and space.
    pub size: TableSize,
}

/// The `OBJECT_ID` parameter that names `[schema].[object]` in `database`.
fn object_name(database: &str, schema: &str, object: &str) -> String {
    format!("{}.{}", quote_ident(database), qualified(schema, object))
}

/// The columns of the object in `@P1`: name, type detail, default, identity flag (`1` or `0`).
fn detail_columns_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT c.name, {COLUMN_DETAIL}, ISNULL(dc.definition, N''), \
         CAST(c.is_identity AS nvarchar(1)) \
         FROM {db}.sys.columns c \
         JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
         LEFT JOIN {db}.sys.default_constraints dc \
              ON dc.parent_object_id = c.object_id AND dc.parent_column_id = c.column_id \
         WHERE c.object_id = OBJECT_ID(@P1) \
         ORDER BY c.column_id"
    )
}

/// One row per (index, column) of the object in `@P1`, keys before included columns: index name,
/// kind, unique, primary key, filter (each flag `1` or `0`), column, included flag. The heap has no
/// row.
fn detail_indexes_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT i.name, i.type_desc, CAST(i.is_unique AS nvarchar(1)), \
         CAST(i.is_primary_key AS nvarchar(1)), ISNULL(i.filter_definition, N''), c.name, \
         CAST(ic.is_included_column AS nvarchar(1)) \
         FROM {db}.sys.indexes i \
         LEFT JOIN {db}.sys.index_columns ic \
              ON ic.object_id = i.object_id AND ic.index_id = i.index_id \
         LEFT JOIN {db}.sys.columns c \
              ON c.object_id = ic.object_id AND c.column_id = ic.column_id \
         WHERE i.object_id = OBJECT_ID(@P1) AND i.type > 0 \
         ORDER BY i.index_id, ic.is_included_column, ic.key_ordinal, ic.index_column_id"
    )
}

/// One row per column pair of the foreign keys of the object in `@P1`: constraint, table at the other
/// end, column here, column there. `outgoing` lists the keys the table has; otherwise the keys other
/// tables have on it.
fn detail_foreign_keys_query(database: &str, outgoing: bool) -> String {
    let db = quote_ident(database);
    let (here, there) = if outgoing {
        ("parent", "referenced")
    } else {
        ("referenced", "parent")
    };
    format!(
        "SELECT fk.name, os.name + N'.' + o.name, hc.name, tc.name \
         FROM {db}.sys.foreign_keys fk \
         JOIN {db}.sys.foreign_key_columns fkc ON fkc.constraint_object_id = fk.object_id \
         JOIN {db}.sys.columns hc ON hc.object_id = fkc.{here}_object_id \
              AND hc.column_id = fkc.{here}_column_id \
         JOIN {db}.sys.columns tc ON tc.object_id = fkc.{there}_object_id \
              AND tc.column_id = fkc.{there}_column_id \
         JOIN {db}.sys.objects o ON o.object_id = fkc.{there}_object_id \
         JOIN {db}.sys.schemas os ON os.schema_id = o.schema_id \
         WHERE fkc.{here}_object_id = OBJECT_ID(@P1) \
         ORDER BY fk.name, fkc.constraint_column_id"
    )
}

/// The names of the triggers on the object in `@P1`.
fn detail_triggers_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT tr.name FROM {db}.sys.triggers tr \
         WHERE tr.parent_id = OBJECT_ID(@P1) ORDER BY tr.name"
    )
}

/// Whether the login may read `sys.dm_db_partition_stats` of the database in `@P1`: `1` or `0`.
const SIZE_PERMISSION: &str = "SELECT CAST(ISNULL(HAS_PERMS_BY_NAME(@P1, 'DATABASE', 'VIEW DATABASE STATE'), 0) \
     AS nvarchar(1))";

/// Rows, data megabytes and index megabytes of the object in `@P1`, from the partition statistics.
fn size_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT CAST(SUM(CASE WHEN ps.index_id < 2 THEN ps.row_count ELSE 0 END) AS nvarchar(20)), \
         CAST(CAST(SUM(CASE WHEN ps.index_id < 2 THEN ps.used_page_count ELSE 0 END) \
              * 8.0 / 1024 AS decimal(18, 2)) AS nvarchar(30)), \
         CAST(CAST(SUM(CASE WHEN ps.index_id >= 2 THEN ps.used_page_count ELSE 0 END) \
              * 8.0 / 1024 AS decimal(18, 2)) AS nvarchar(30)) \
         FROM {db}.sys.dm_db_partition_stats ps \
         WHERE ps.object_id = OBJECT_ID(@P1)"
    )
}

/// The row count of the object in `@P1` from `sys.partitions`, which needs no more than the right to
/// see the object.
fn row_count_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT CAST(SUM(p.rows) AS nvarchar(20)) FROM {db}.sys.partitions p \
         WHERE p.object_id = OBJECT_ID(@P1) AND p.index_id < 2"
    )
}

/// One row per column that leads a usable rowstore index of the object in `@P1`; the second arm
/// answers one row with a NULL column when a clustered columnstore holds the table.
fn index_leads_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT c.name, i.type_desc \
         FROM {db}.sys.indexes i \
         JOIN {db}.sys.index_columns ic \
              ON ic.object_id = i.object_id AND ic.index_id = i.index_id \
         JOIN {db}.sys.columns c \
              ON c.object_id = ic.object_id AND c.column_id = ic.column_id \
         WHERE i.object_id = OBJECT_ID(@P1) AND ic.key_ordinal = 1 \
           AND i.is_disabled = 0 AND i.has_filter = 0 AND i.type IN (1, 2) \
         UNION ALL \
         SELECT CAST(NULL AS sysname), i.type_desc FROM {db}.sys.indexes i \
         WHERE i.object_id = OBJECT_ID(@P1) AND i.type = 5"
    )
}

/// Rows and index-leading columns of `[schema].[object]`: the one reading the slow query guard
/// takes per table tab, on the connection of the fixed reads.
pub async fn table_facts(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    schema: &str,
    object: &str,
) -> Result<TableFacts, String> {
    let name = vec![object_name(database, schema, object)];

    let mut leads = IndexLeads::default();
    for row in &first_result(client, &index_leads_query(database), &name).await? {
        match text_opt(row, 0)? {
            Some(column) => leads.columns.push(column),
            None => leads.columnstore = true,
        }
    }

    let rows = first_result(client, &row_count_query(database), &name).await?;
    Ok(TableFacts {
        rows: rows
            .first()
            .map(|row| text(row, 0))
            .transpose()?
            .and_then(|count| count.parse().ok()),
        leads,
    })
}

/// Columns, indexes, foreign keys both ways, triggers and size of `[schema].[object]` on `client`.
pub async fn table_details(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    schema: &str,
    object: &str,
) -> Result<TableDetails, String> {
    let name = vec![object_name(database, schema, object)];

    let mut columns = Vec::new();
    for row in &first_result(client, &detail_columns_query(database), &name).await? {
        columns.push(DetailColumn {
            name: text(row, 0)?,
            type_detail: text(row, 1)?,
            default: text(row, 2)?,
            identity: text(row, 3)? == "1",
        });
    }
    if columns.is_empty() {
        return Err(format!("not found: {}", qualified(schema, object)));
    }

    let mut index_rows = Vec::new();
    for row in &first_result(client, &detail_indexes_query(database), &name).await? {
        index_rows.push(IndexRow {
            name: text(row, 0)?,
            kind: text(row, 1)?,
            unique: text(row, 2)? == "1",
            primary_key: text(row, 3)? == "1",
            filter: text(row, 4)?,
            column: text_opt(row, 5)?,
            included: text(row, 6)? == "1",
        });
    }

    let references = foreign_keys(client, database, &name, true).await?;
    let referenced_by = foreign_keys(client, database, &name, false).await?;

    let mut triggers = Vec::new();
    for row in &first_result(client, &detail_triggers_query(database), &name).await? {
        triggers.push(text(row, 0)?);
    }

    Ok(TableDetails {
        columns,
        indexes: fold_indexes(index_rows),
        references,
        referenced_by,
        triggers,
        size: table_size(client, database, &name).await?,
    })
}

/// The foreign keys of the object in `name`, outgoing or incoming.
async fn foreign_keys(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
    outgoing: bool,
) -> Result<Vec<ForeignKey>, String> {
    let sql = detail_foreign_keys_query(database, outgoing);
    let mut pairs = Vec::new();
    for row in &first_result(client, &sql, name).await? {
        pairs.push((text(row, 0)?, text(row, 1)?, text(row, 2)?, text(row, 3)?));
    }
    Ok(fold_foreign_keys(pairs))
}

/// Rows and space of the object in `name`; without `VIEW DATABASE STATE` only the row count.
async fn table_size(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
) -> Result<TableSize, String> {
    if let Ok(size) = measured_size(client, database, name).await {
        return Ok(size);
    }
    let rows = first_result(client, &row_count_query(database), name).await?;
    let count = rows.first().map(|row| text(row, 0)).transpose()?;
    Ok(TableSize {
        rows: count.and_then(|count| count.parse().ok()),
        ..TableSize::default()
    })
}

/// Rows and megabytes from the partition statistics; an error when the login may not read them.
async fn measured_size(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
) -> Result<TableSize, String> {
    let allowed = first_result(client, SIZE_PERMISSION, &[database.to_owned()]).await?;
    let may_measure = allowed
        .first()
        .map(|row| text(row, 0))
        .transpose()?
        .is_some_and(|flag| flag == "1");
    if !may_measure {
        return Err("VIEW DATABASE STATE is missing".to_owned());
    }
    let rows = first_result(client, &size_query(database), name).await?;
    let Some(row) = rows.first() else {
        return Ok(TableSize::default());
    };
    Ok(TableSize {
        rows: text(row, 0)?.parse().ok(),
        data_mb: text(row, 1)?.parse().ok(),
        index_mb: text(row, 2)?.parse().ok(),
    })
}

/// One row of the index query as the fold reads it.
struct IndexRow {
    name: String,
    kind: String,
    unique: bool,
    primary_key: bool,
    filter: String,
    column: Option<String>,
    included: bool,
}

/// One [`IndexDetail`] per index, folding the rows of an index onto each other in the order the query
/// returned them: key columns land in `keys`, included ones in `includes`.
fn fold_indexes(rows: Vec<IndexRow>) -> Vec<IndexDetail> {
    let mut indexes: Vec<IndexDetail> = Vec::new();

    for row in rows {
        if indexes.last().is_none_or(|last| last.name != row.name) {
            indexes.push(IndexDetail {
                name: row.name,
                kind: row.kind,
                unique: row.unique,
                primary_key: row.primary_key,
                filter: row.filter,
                keys: Vec::new(),
                includes: Vec::new(),
            });
        }
        if let (Some(last), Some(column)) = (indexes.last_mut(), row.column) {
            if row.included {
                last.includes.push(column);
            } else {
                last.keys.push(column);
            }
        }
    }
    indexes
}

/// One [`ForeignKey`] per constraint from rows of (constraint, other table, column here, column
/// there), keeping every pair of a composite key in the order the query returned them.
fn fold_foreign_keys(rows: Vec<(String, String, String, String)>) -> Vec<ForeignKey> {
    let mut keys: Vec<ForeignKey> = Vec::new();

    for (name, table, here, there) in rows {
        match keys.last_mut() {
            Some(last) if last.name == name && last.table == table => {
                last.pairs.push((here, there));
            }
            _ => keys.push(ForeignKey {
                name,
                table,
                pairs: vec![(here, there)],
            }),
        }
    }
    keys
}

/// A type as a `CREATE TABLE` writes it, from the `sys.types` row `t` and the `sys.columns`-shaped
/// row `c` (a column or a parameter): length, precision and scale included, nullability left out.
fn type_expression(t: &str, c: &str) -> String {
    format!(
        "CAST({t}.name \
        + CASE \
            WHEN {t}.name IN ('char', 'varchar', 'binary', 'varbinary') THEN \
                CASE WHEN {c}.max_length = -1 THEN '(max)' \
                     ELSE '(' + CAST({c}.max_length AS varchar(11)) + ')' END \
            WHEN {t}.name IN ('nchar', 'nvarchar') THEN \
                CASE WHEN {c}.max_length = -1 THEN '(max)' \
                     ELSE '(' + CAST({c}.max_length / 2 AS varchar(11)) + ')' END \
            WHEN {t}.name IN ('decimal', 'numeric') THEN \
                '(' + CAST({c}.precision AS varchar(11)) + ',' + CAST({c}.scale AS varchar(11)) + ')' \
            WHEN {t}.name IN ('datetime2', 'time', 'datetimeoffset') THEN \
                '(' + CAST({c}.scale AS varchar(11)) + ')' \
            ELSE '' \
        END AS nvarchar(max))"
    )
}

/// The `sys.objects` type code of the object in `@P1`; no row for an unknown name.
fn script_kind_query(database: &str) -> String {
    let db = quote_ident(database);
    format!("SELECT RTRIM(o.type) FROM {db}.sys.objects o WHERE o.object_id = OBJECT_ID(@P1)")
}

/// One row per column of the object in `@P1`, in declared order: name, type, nullable (`1` or `0`),
/// identity seed and increment, computed expression, persisted flag, default constraint and its
/// expression. A part the column does not have is NULL.
fn script_columns_query(database: &str) -> String {
    let db = quote_ident(database);
    let type_name = type_expression("t", "c");
    format!(
        "SELECT c.name, {type_name}, CAST(c.is_nullable AS nvarchar(1)), \
         CAST(ic.seed_value AS nvarchar(40)), CAST(ic.increment_value AS nvarchar(40)), \
         cc.definition, CAST(cc.is_persisted AS nvarchar(1)), dc.name, dc.definition \
         FROM {db}.sys.columns c \
         JOIN {db}.sys.types t ON t.user_type_id = c.user_type_id \
         LEFT JOIN {db}.sys.identity_columns ic \
              ON ic.object_id = c.object_id AND ic.column_id = c.column_id \
         LEFT JOIN {db}.sys.computed_columns cc \
              ON cc.object_id = c.object_id AND cc.column_id = c.column_id \
         LEFT JOIN {db}.sys.default_constraints dc \
              ON dc.parent_object_id = c.object_id AND dc.parent_column_id = c.column_id \
         WHERE c.object_id = OBJECT_ID(@P1) \
         ORDER BY c.column_id"
    )
}

/// One row per key column of the primary key of the object in `@P1`: constraint, index kind, column.
fn script_primary_key_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT i.name, i.type_desc, c.name \
         FROM {db}.sys.indexes i \
         JOIN {db}.sys.index_columns ic ON ic.object_id = i.object_id AND ic.index_id = i.index_id \
         JOIN {db}.sys.columns c ON c.object_id = ic.object_id AND c.column_id = ic.column_id \
         WHERE i.object_id = OBJECT_ID(@P1) AND i.is_primary_key = 1 \
         ORDER BY ic.key_ordinal"
    )
}

/// One row per column pair of the foreign keys of the object in `@P1`: constraint, referenced schema,
/// referenced table, column here, column there, delete action, update action.
fn script_foreign_keys_query(database: &str) -> String {
    let db = quote_ident(database);
    format!(
        "SELECT fk.name, os.name, o.name, hc.name, tc.name, \
         fk.delete_referential_action_desc, fk.update_referential_action_desc \
         FROM {db}.sys.foreign_keys fk \
         JOIN {db}.sys.foreign_key_columns fkc ON fkc.constraint_object_id = fk.object_id \
         JOIN {db}.sys.columns hc ON hc.object_id = fkc.parent_object_id \
              AND hc.column_id = fkc.parent_column_id \
         JOIN {db}.sys.columns tc ON tc.object_id = fkc.referenced_object_id \
              AND tc.column_id = fkc.referenced_column_id \
         JOIN {db}.sys.objects o ON o.object_id = fkc.referenced_object_id \
         JOIN {db}.sys.schemas os ON os.schema_id = o.schema_id \
         WHERE fkc.parent_object_id = OBJECT_ID(@P1) \
         ORDER BY fk.name, fkc.constraint_column_id"
    )
}

/// One row per parameter of the procedure in `@P1`, in declared order: name, type, output flag,
/// default flag (each `1` or `0`).
fn script_parameters_query(database: &str) -> String {
    let db = quote_ident(database);
    let type_name = type_expression("t", "p");
    format!(
        "SELECT p.name, {type_name}, CAST(p.is_output AS nvarchar(1)), \
         CAST(p.has_default_value AS nvarchar(1)) \
         FROM {db}.sys.parameters p \
         JOIN {db}.sys.types t ON t.user_type_id = p.user_type_id \
         WHERE p.object_id = OBJECT_ID(@P1) AND p.parameter_id > 0 \
         ORDER BY p.parameter_id"
    )
}

/// What a script of `[schema].[object]` is generated from, read from `client`: the columns and keys
/// of a table or view, the parameters of a procedure. `not found` for an unknown name, `no script`
/// for a kind of object no script covers.
pub async fn script_subject(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    schema: &str,
    object: &str,
) -> Result<ScriptSubject, String> {
    let name = vec![object_name(database, schema, object)];
    let kind = first_result(client, &script_kind_query(database), &name).await?;
    let code = kind
        .first()
        .map(|row| text(row, 0))
        .transpose()?
        .ok_or_else(|| format!("not found: {}", qualified(schema, object)))?;

    match code.as_str() {
        "U" | "V" => Ok(ScriptSubject::Table {
            schema: schema.to_owned(),
            name: object.to_owned(),
            is_table: code == "U",
            columns: script_columns(client, database, &name).await?,
            primary_key: script_primary_key(client, database, &name).await?,
            foreign_keys: script_foreign_keys(client, database, &name).await?,
        }),
        "P" | "PC" => {
            let mut parameters = Vec::new();
            for row in &first_result(client, &script_parameters_query(database), &name).await? {
                parameters.push(ScriptParameter {
                    name: text(row, 0)?,
                    type_name: text(row, 1)?,
                    output: text(row, 2)? == "1",
                    has_default: text(row, 3)? == "1",
                });
            }
            Ok(ScriptSubject::Routine {
                schema: schema.to_owned(),
                name: object.to_owned(),
                parameters,
            })
        }
        _ => Err(format!("no script: {}", qualified(schema, object))),
    }
}

/// The columns of the object in `name`, with identity, computed expression and default.
async fn script_columns(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
) -> Result<Vec<ScriptColumn>, String> {
    let mut columns = Vec::new();
    for row in &first_result(client, &script_columns_query(database), name).await? {
        let identity = match text_opt(row, 3)? {
            Some(seed) => Some((seed, text(row, 4)?)),
            None => None,
        };
        let computed = match text_opt(row, 5)? {
            Some(expression) => Some((expression, text(row, 6)? == "1")),
            None => None,
        };
        let default = match text_opt(row, 7)? {
            Some(constraint) => Some((constraint, text(row, 8)?)),
            None => None,
        };
        columns.push(ScriptColumn {
            name: text(row, 0)?,
            type_name: text(row, 1)?,
            nullable: text(row, 2)? == "1",
            identity,
            computed,
            default,
        });
    }
    Ok(columns)
}

/// The primary key of the object in `name`, when it has one.
async fn script_primary_key(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
) -> Result<Option<ScriptKey>, String> {
    let mut key: Option<ScriptKey> = None;
    for row in &first_result(client, &script_primary_key_query(database), name).await? {
        let column = text(row, 2)?;
        match key.as_mut() {
            Some(key) => key.columns.push(column),
            None => {
                key = Some(ScriptKey {
                    name: text(row, 0)?,
                    kind: text(row, 1)?,
                    columns: vec![column],
                });
            }
        }
    }
    Ok(key)
}

/// The foreign keys of the object in `name`, a composite key folded onto one value.
async fn script_foreign_keys(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    name: &[String],
) -> Result<Vec<ScriptForeignKey>, String> {
    let mut keys: Vec<ScriptForeignKey> = Vec::new();
    for row in &first_result(client, &script_foreign_keys_query(database), name).await? {
        let (constraint, here, there) = (text(row, 0)?, text(row, 3)?, text(row, 4)?);
        match keys.last_mut() {
            Some(last) if last.name == constraint => {
                last.columns.push(here);
                last.ref_columns.push(there);
            }
            _ => keys.push(ScriptForeignKey {
                name: constraint,
                columns: vec![here],
                ref_schema: text(row, 1)?,
                ref_table: text(row, 2)?,
                ref_columns: vec![there],
                on_delete: text(row, 5)?,
                on_update: text(row, 6)?,
            }),
        }
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name that breaks the query, or injects into it, the moment it reaches the SQL text raw.
    const ODD: &str = "odd]'b;c";

    // A `]` in a name closes the bracket quote early; every `]` has to be doubled, not just the first.
    #[test]
    fn quote_ident_doubles_every_closing_bracket() {
        assert_eq!(quote_ident("a]b"), "[a]]b]");
        assert_eq!(quote_ident("a]]b"), "[a]]]]b]");
        assert_eq!(quote_ident("]x]"), "[]]x]]]");
        assert_eq!(quote_ident("plain"), "[plain]");
        assert_eq!(quote_ident(""), "[]");
    }

    // A `_`, `%` or `[` in the term is a wildcard to LIKE unless escaped, and the term must reach the
    // server as a parameter, never inside the SQL text.
    #[test]
    fn search_escapes_wildcards_and_keeps_the_term_out_of_the_sql() {
        let (sql, params) = search_query("Sales", "a_b%[c]\\'; drop");

        assert_eq!(params, vec!["%a\\_b\\%\\[c]\\\\'; drop%".to_owned()]);
        assert!(!sql.contains("drop"));
        assert_eq!(sql.matches("[Sales].sys.objects").count(), 3);
        assert!(sql.contains("m.definition LIKE @P1"));
    }

    // Without HAS_DBACCESS the tree offers databases the login cannot open, and expanding one fails.
    #[test]
    fn databases_query_lists_accessible_databases_by_name() {
        let (sql, params) = children_query(&Node::Databases);

        assert!(params.is_empty());
        assert!(sql.contains("HAS_DBACCESS(name) = 1"));
        assert!(sql.contains("state_desc AS detail"));
        assert!(sql.contains("ORDER BY name"));
    }

    // An unqualified sys.schemas reads the session's database, and a schema filter that misses a kind
    // hides a schema holding only procedures or functions.
    #[test]
    fn schemas_query_reads_the_named_database_and_only_schemas_holding_objects() {
        let (sql, params) = children_query(&Node::Schemas {
            database: "Sales".to_owned(),
        });

        assert!(params.is_empty());
        assert_eq!(sql.matches("[Sales].sys").count(), 2);
        assert!(sql.contains("o.schema_id = s.schema_id"));
        assert!(sql.contains("IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
        assert!(sql.contains("ORDER BY s.name"));
    }

    // One database expand may cost one statement over metadata views only: a second statement, a
    // `dm_` view (needs VIEW DATABASE STATE), a COUNT(*) over the user's rows, or an inner join on
    // the partitions (which leaves a view, and a procedure, out of the list entirely).
    #[test]
    fn contents_query_lists_every_object_of_a_database_with_its_row_count_in_one_statement() {
        let (sql, params) = children_query(&Node::Contents {
            database: "Sales".to_owned(),
        });

        assert!(
            params.is_empty(),
            "the database is bracketed into the statement, not a parameter"
        );
        assert!(!sql.contains(';'), "one statement per database");
        assert_eq!(sql.matches("[Sales].sys").count(), 3);
        assert!(sql.contains("JOIN [Sales].sys.schemas s ON s.schema_id = o.schema_id"));
        assert!(sql.contains(
            "LEFT JOIN (SELECT object_id, SUM(rows) AS counted FROM [Sales].sys.partitions WHERE index_id < 2 GROUP BY object_id) pc"
        ));
        assert!(sql.contains("ON pc.object_id = o.object_id"));
        assert!(sql.contains("o.type IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
        assert!(sql.contains("ORDER BY s.name, o.name"));
        assert!(!sql.contains("dm_"));
        assert!(!sql.contains("COUNT("));
        assert!(!sql.contains("VIEW DATABASE STATE"));
    }

    // A kind carrying another kind's codes puts procedures under Tables.
    #[test]
    fn each_kind_lists_exactly_its_own_type_codes() {
        let query = |kind| {
            children_query(&Node::Objects {
                database: "d".to_owned(),
                schema: "dbo".to_owned(),
                kind,
            })
            .0
        };

        assert!(query(ObjectKind::Table).contains("IN ('U')"));
        assert!(query(ObjectKind::View).contains("IN ('V')"));
        assert!(query(ObjectKind::Procedure).contains("IN ('P', 'PC')"));
        assert!(query(ObjectKind::Function).contains("IN ('FN', 'IF', 'TF', 'FS', 'FT')"));
    }

    // SCHEMA_ID resolves in the session's database, so the schema has to be matched by name in its own.
    #[test]
    fn objects_query_takes_its_schema_as_a_parameter() {
        let (sql, params) = children_query(&Node::Objects {
            database: "Sales".to_owned(),
            schema: "sales".to_owned(),
            kind: ObjectKind::View,
        });

        assert_eq!(params, ["sales"]);
        assert_eq!(sql.matches("[Sales].sys").count(), 2);
        assert!(sql.contains("s.name = @P1"));
        assert!(sql.contains("ORDER BY o.name"));
    }

    // OBJECT_ID needs the three-part name to find the object in another database; column_id is the
    // order the table declares, which is what a SELECT * column list should follow.
    #[test]
    fn columns_query_locates_its_object_by_a_three_part_parameter() {
        let (sql, params) = children_query(&Node::Columns {
            database: "Sales".to_owned(),
            schema: "dbo".to_owned(),
            object: "Orders".to_owned(),
        });

        assert_eq!(params, ["[Sales].[dbo].[Orders]"]);
        assert_eq!(sql.matches("[Sales].sys").count(), 2);
        assert!(sql.contains("OBJECT_ID(@P1)"));
        assert!(sql.contains("ORDER BY c.column_id"));
    }

    // The detail is built in SQL: dropping the /2 shows nvarchar(100) for nvarchar(50), ignoring -1
    // shows nvarchar(-1) for nvarchar(max), and a missing nullability loses the whole point of it.
    #[test]
    fn column_detail_sql_formats_length_precision_and_nullability() {
        let (sql, _) = children_query(&Node::Columns {
            database: "d".to_owned(),
            schema: "dbo".to_owned(),
            object: "t".to_owned(),
        });

        assert!(sql.contains("c.max_length = -1 THEN '(max)'"));
        assert!(sql.contains("c.max_length / 2"));
        assert!(sql.contains(
            "'(' + CAST(c.precision AS varchar(11)) + ',' + CAST(c.scale AS varchar(11)) + ')'"
        ));
        assert!(sql.contains("c.is_nullable = 1 THEN ' null' ELSE ' not null'"));
        assert!(sql.contains("AS nvarchar(max)) AS detail"));
    }

    // A table has no OBJECT_DEFINITION: its script has to be built from its columns in declared order,
    // with the primary key as a line of its own and the type text the explorer shows for that column.
    // The key line aggregates its columns, so the index name it also selects has to be grouped: without
    // `GROUP BY i.name` the server rejects the whole query with 8120 and no definition comes back.
    #[test]
    fn definition_query_scripts_a_table_from_its_columns_and_primary_key() {
        let (sql, _) = definition_query("Sales", "sales", "Orders");

        assert!(sql.contains("WHEN o.type = 'U'"));
        assert!(
            sql.contains("N'CREATE TABLE ' + QUOTENAME(s.name) + N'.' + QUOTENAME(o.name) + N' ('")
        );
        assert!(sql.contains("STRING_AGG(CHAR(10) + QUOTENAME(c.name) + N' ' + UPPER("));
        assert!(sql.contains("WITHIN GROUP (ORDER BY c.column_id)"));
        assert!(sql.contains("c.is_nullable = 1 THEN ' null' ELSE ' not null'"));
        assert!(sql.contains("N'CONSTRAINT ' + QUOTENAME(i.name) + N' PRIMARY KEY ('"));
        assert!(sql.contains("WITHIN GROUP (ORDER BY ic.key_ordinal)"));
        assert!(sql.contains("GROUP BY i.name) pk"));
        assert!(sql.contains("i.is_primary_key = 1"));
        assert!(sql.contains("CASE WHEN pk.line IS NULL THEN N''"));
        assert!(sql.contains("CHAR(10) + N');'"));
    }

    // OBJECT_ID without the database part resolves in the session's database, and a kind decided in
    // Rust rather than in the CASE sends the source lookup for a table, which answers nothing. The
    // source itself has to be read from the named database: OBJECT_DEFINITION only knows the session's.
    #[test]
    fn definition_query_locates_one_object_by_a_three_part_parameter() {
        let (sql, params) = definition_query("Sales", "dbo", "v_orders");

        assert_eq!(params, ["[Sales].[dbo].[v_orders]"]);
        assert!(sql.contains("o.object_id = OBJECT_ID(@P1)"));
        assert!(sql.contains("ELSE src.definition END"));
        assert!(
            sql.contains("FROM [Sales].sys.sql_modules m WHERE m.object_id = o.object_id) src")
        );
        assert!(sql.contains("o.type IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
    }

    // An inner join on columns drops every procedure from the completion catalog, an ORDER BY without
    // column_id interleaves the columns of the objects that share a name prefix, and `catalog` reads
    // the select list by index.
    #[test]
    fn catalog_query_keeps_objects_without_columns_and_orders_by_object_then_column() {
        let sql = catalog_query("Sales");

        assert!(sql.starts_with("SELECT s.name, o.name, o.type, c.name,"));
        assert_eq!(sql.matches("[Sales].sys").count(), 4);
        assert!(sql.contains("LEFT JOIN [Sales].sys.columns c ON c.object_id = o.object_id"));
        assert!(sql.contains("LEFT JOIN [Sales].sys.types t ON t.user_type_id = c.user_type_id"));
        assert!(sql.contains("o.type IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
        assert!(sql.contains("ORDER BY s.name, o.name, c.column_id"));
        assert!(sql.contains("WHEN c.column_id IS NULL THEN CAST(NULL AS nvarchar(max))"));
        assert!(sql.contains("c.is_nullable = 1 THEN ' null' ELSE ' not null'"));
    }

    /// One catalog row as the fold reads it, `code` as the server sends it: `sys.objects.type` is
    /// fixed width, so a one-letter code arrives with a trailing space.
    fn row<'a>(
        schema: &'a str,
        name: &'a str,
        code: &'a str,
        column: Option<(&'a str, &'a str)>,
    ) -> Result<CatalogRow<'a>, String> {
        Ok(CatalogRow {
            schema,
            name,
            code,
            column: column.map(|(name, detail)| Item {
                name: name.to_owned(),
                detail: detail.to_owned(),
            }),
        })
    }

    fn item(name: &str, detail: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: detail.to_owned(),
        }
    }

    // The fold: the rows of one object must not start a new object per column, a procedure's NULL
    // column must not become a column with an empty name, and `dbo.orders` must not merge with
    // `sales.orders`.
    #[test]
    fn catalog_rows_fold_into_one_object_per_schema_and_name() {
        let rows = [
            row("dbo", "orders", "U ", Some(("id", "int not null"))),
            row("dbo", "orders", "U ", Some(("total", "decimal(9,2) null"))),
            row("dbo", "new_order", "P ", None),
            row("sales", "orders", "V ", Some(("id", "int not null"))),
        ];

        assert_eq!(
            fold_catalog(rows).unwrap(),
            [
                CatalogObject {
                    schema: "dbo".to_owned(),
                    name: "orders".to_owned(),
                    kind: ObjectKind::Table,
                    columns: vec![
                        item("id", "int not null"),
                        item("total", "decimal(9,2) null")
                    ],
                },
                CatalogObject {
                    schema: "dbo".to_owned(),
                    name: "new_order".to_owned(),
                    kind: ObjectKind::Procedure,
                    columns: Vec::new(),
                },
                CatalogObject {
                    schema: "sales".to_owned(),
                    name: "orders".to_owned(),
                    kind: ObjectKind::View,
                    columns: vec![item("id", "int not null")],
                },
            ]
        );
    }

    // A code mapped to the wrong kind hands completion the wrong objects; the one-letter codes reach
    // the driver space-padded.
    #[test]
    fn every_type_code_folds_to_an_object_of_its_own_kind() {
        let objects = [
            ("t", "U ", ObjectKind::Table),
            ("v", "V ", ObjectKind::View),
            ("p", "P ", ObjectKind::Procedure),
            ("pc", "PC", ObjectKind::Procedure),
            ("f", "FN", ObjectKind::Function),
            ("i", "IF", ObjectKind::Function),
            ("tv", "TF", ObjectKind::Function),
            ("fs", "FS", ObjectKind::Function),
            ("ft", "FT", ObjectKind::Function),
        ];

        let folded =
            fold_catalog(objects.map(|(name, code, _)| row("dbo", name, code, None))).unwrap();

        assert_eq!(
            folded
                .iter()
                .map(|object| object.kind)
                .collect::<Vec<ObjectKind>>(),
            objects.map(|(_, _, kind)| kind)
        );
    }

    // A code this app does not list (a sequence, a service) fails the load instead of guessing a kind
    // and putting a sequence among the tables.
    #[test]
    fn an_unknown_type_code_fails_the_catalog() {
        assert_eq!(
            fold_catalog([row("dbo", "seq", "S ", None)]).err(),
            Some("unknown object type: S".to_owned())
        );
    }

    // The three answers of the definition query: the source; no source, which an encrypted or CLR
    // object is and which is not an empty definition; and no row, the AC's `not found: [s].[o]` with
    // the name quoted so a `]` in it is not read as the end of the name.
    #[test]
    fn definition_answers_a_source_no_source_or_no_such_object() {
        assert_eq!(
            definition_text(Some(Some("CREATE VIEW [dbo].[v] AS SELECT 1;")), "dbo", "v")
                .as_deref(),
            Ok("CREATE VIEW [dbo].[v] AS SELECT 1;")
        );
        assert_eq!(
            definition_text(Some(None), "dbo", "v_secret").err(),
            Some("no definition: [dbo].[v_secret]".to_owned())
        );
        assert_eq!(
            definition_text(None, "dbo", "a]b'c").err(),
            Some("not found: [dbo].[a]]b'c]".to_owned())
        );
    }

    // A name reaching the SQL text instead of a parameter or doubled brackets ends a literal and runs
    // whatever follows it; the bracketed name appears exactly where a view is qualified.
    #[test]
    fn odd_names_reach_the_server_bracketed_or_as_parameters_only() {
        let quoted = quote_ident(ODD);
        let db_qualified = format!("{quoted}.sys");

        let (sql, params) = children_query(&Node::Schemas {
            database: ODD.to_owned(),
        });
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert!(params.is_empty());

        let (sql, params) = children_query(&Node::Contents {
            database: ODD.to_owned(),
        });
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 3);
        assert!(!sql.contains(ODD));
        assert!(params.is_empty());

        let (sql, params) = children_query(&Node::Objects {
            database: ODD.to_owned(),
            schema: ODD.to_owned(),
            kind: ObjectKind::Table,
        });
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [ODD]);

        let (sql, params) = children_query(&Node::Columns {
            database: ODD.to_owned(),
            schema: ODD.to_owned(),
            object: ODD.to_owned(),
        });
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [format!("{quoted}.{quoted}.{quoted}")]);

        let (sql, params) = definition_query(ODD, ODD, ODD);
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 8);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [format!("{quoted}.{quoted}.{quoted}")]);

        let sql = catalog_query(ODD);
        assert_eq!(sql.matches(db_qualified.as_str()).count(), 4);
        assert!(!sql.contains(ODD));
    }

    // A composite key read as one row per column pair, folded by name only, shows one pair or two keys.
    #[test]
    fn a_composite_foreign_key_folds_into_one_key_with_every_pair() {
        let rows = ["order_id", "line_no"]
            .map(|column| {
                (
                    "fk_a".to_owned(),
                    "[sales].[orders]".to_owned(),
                    column.to_owned(),
                    column.to_owned(),
                )
            })
            .into_iter()
            .chain([(
                "fk_b".to_owned(),
                "[sales].[products]".to_owned(),
                "sku".to_owned(),
                "id".to_owned(),
            )])
            .collect();

        let keys = fold_foreign_keys(rows);

        assert_eq!(keys.len(), 2);
        assert_eq!(
            keys[0].pairs,
            [
                ("order_id".to_owned(), "order_id".to_owned()),
                ("line_no".to_owned(), "line_no".to_owned())
            ]
        );
        assert_eq!(keys[1].pairs.len(), 1);
    }

    // Included columns listed among the keys makes the index look wider than it sorts.
    #[test]
    fn included_columns_fold_apart_from_the_keys() {
        let row = |column: &str, included: bool| IndexRow {
            name: "ix".to_owned(),
            kind: "NONCLUSTERED".to_owned(),
            unique: false,
            primary_key: false,
            filter: String::new(),
            column: Some(column.to_owned()),
            included,
        };

        let indexes = fold_indexes(vec![row("a", false), row("b", false), row("c", true)]);

        assert_eq!(indexes.len(), 1);
        assert_eq!(indexes[0].keys, ["a", "b"]);
        assert_eq!(indexes[0].includes, ["c"]);
    }

    // The partition statistics need VIEW DATABASE STATE: the fallback must not read them, or a login
    // without that right gets an error instead of a row count.
    #[test]
    fn the_row_count_fallback_reads_no_database_state() {
        assert!(!row_count_query("shop").contains("dm_db"));
        assert!(size_query("shop").contains("dm_db_partition_stats"));
    }

    // An index that is disabled, filtered, or only holds the column as an included column does not
    // lead a usable seek: listing its column makes the guard stay silent about a full scan, and a
    // read of `type = 5` left out calls a columnstore table a rowstore one.
    #[test]
    fn the_index_leads_are_the_first_key_column_of_a_usable_rowstore_index() {
        let query = index_leads_query("shop");
        assert!(query.contains("ic.key_ordinal = 1"), "{query}");
        assert!(query.contains("i.is_disabled = 0"), "{query}");
        assert!(query.contains("i.has_filter = 0"), "{query}");
        assert!(query.contains("i.type IN (1, 2)"), "{query}");
        assert!(query.contains("i.type = 5"), "{query}");
    }

    // Two indexes folded by position instead of by name merge into one, and a fold that drops the
    // flags or the filter shows a unique filtered index as a plain one.
    #[test]
    fn two_indexes_keep_their_own_flags_filter_and_key_order() {
        let row = |name: &str, column: &str, unique: bool, filter: &str| IndexRow {
            name: name.to_owned(),
            kind: "NONCLUSTERED".to_owned(),
            unique,
            primary_key: false,
            filter: filter.to_owned(),
            column: Some(column.to_owned()),
            included: false,
        };

        let indexes = fold_indexes(vec![
            row("ix_a", "b", true, "([b] > 0)"),
            row("ix_a", "a", true, "([b] > 0)"),
            row("ix_b", "c", false, ""),
        ]);

        assert_eq!(indexes.len(), 2);
        assert_eq!(indexes[0].keys, ["b", "a"]);
        assert!(indexes[0].unique);
        assert_eq!(indexes[0].filter, "([b] > 0)");
        assert!(!indexes[1].unique);
        assert_eq!(indexes[1].keys, ["c"]);
    }
}
