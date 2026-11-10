//! The catalog queries: the children of a node in the object tree, the source of one object, and the
//! completion catalog of a whole database.

use tiberius::{Client, Row, ToSql};
use tokio::net::TcpStream;
use tokio_util::compat::Compat;

/// The kind of object a branch of the object tree lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// The schemas of one database that hold objects.
    Schemas {
        /// Database as the server names it.
        database: String,
    },
    /// The objects of one kind in one schema.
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

/// One child of a node: its name and what the server says about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Name of the database, schema, object or column.
    pub name: String,
    /// Column type or database state; empty where there is nothing to show.
    pub detail: String,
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

/// The query listing the children of `node`, and its parameters (`@P1`, `@P2`, … in order).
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
                vec![format!(
                    "{db}.{}.{}",
                    quote_ident(schema),
                    quote_ident(object)
                )],
            )
        }
    }
}

/// The source of one object: `OBJECT_DEFINITION` for a view, procedure or function, and a
/// `CREATE TABLE` of its columns and primary key for a table; one row, no row for an unknown name.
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
                ELSE OBJECT_DEFINITION(OBJECT_ID(@P1)) END AS definition \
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
                          WHERE i.object_id = o.object_id AND i.is_primary_key = 1) pk \
             WHERE o.object_id = OBJECT_ID(@P1) AND o.type IN ({codes})"
        ),
        vec![format!(
            "{db}.{}.{}",
            quote_ident(schema),
            quote_ident(object)
        )],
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

/// Runs the query of `node` on `client` and collects one [`Item`] per row (columns: name, detail);
/// a failure of the driver or the server becomes its message.
pub async fn children(
    client: &mut Client<Compat<TcpStream>>,
    node: &Node,
) -> Result<Vec<Item>, String> {
    let (sql, names) = children_query(node);
    let rows = rows(client, &sql, &names).await?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(Item {
            name: text(row, 0)?,
            detail: text(row, 1)?,
        });
    }
    Ok(items)
}

/// The source of one object on `client`; an object the server does not have fails with `not found`.
pub async fn definition(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
    schema: &str,
    object: &str,
) -> Result<String, String> {
    let (sql, names) = definition_query(database, schema, object);
    let rows = rows(client, &sql, &names).await?;

    let row = rows
        .first()
        .ok_or_else(|| format!("not found: {}.{}", quote_ident(schema), quote_ident(object)))?;
    text(row, 0)
}

/// Every object of `database` on `client` with its columns, folding the rows of the catalog query into
/// one [`CatalogObject`] per object, in the order the query returns them.
pub async fn catalog(
    client: &mut Client<Compat<TcpStream>>,
    database: &str,
) -> Result<Vec<CatalogObject>, String> {
    let sql = catalog_query(database);
    let rows = rows(client, &sql, &[]).await?;

    let mut objects: Vec<CatalogObject> = Vec::new();
    for row in &rows {
        let schema = text(row, 0)?;
        let name = text(row, 1)?;
        let code = text(row, 2)?;
        let kind = kind_for_code(&code).ok_or_else(|| format!("unknown object type: {code}"))?;
        let column = match text_opt(row, 3)? {
            Some(name) => Some(Item {
                name,
                detail: text(row, 4)?,
            }),
            None => None,
        };

        match objects.last_mut() {
            Some(last) if last.schema == schema && last.name == name && last.kind == kind => {
                if let Some(column) = column {
                    last.columns.push(column);
                }
            }
            _ => objects.push(CatalogObject {
                schema,
                name,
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
async fn rows(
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

/// Column `column` of `row` as text, SQL NULL as the empty string; a column that is not text is a
/// broken catalog query, told as a message instead of a panic on the DB thread.
fn text(row: &Row, column: usize) -> Result<String, String> {
    text_opt(row, column).map(|value| value.unwrap_or_default())
}

/// Column `column` of `row` as text, SQL NULL as `None`.
fn text_opt(row: &Row, column: usize) -> Result<Option<String>, String> {
    row.try_get::<&str, _>(column)
        .map(|value| value.map(str::to_owned))
        .map_err(|error| error.to_string())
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
        assert!(sql.contains("i.is_primary_key = 1"));
        assert!(sql.contains("CASE WHEN pk.line IS NULL THEN N''"));
        assert!(sql.contains("CHAR(10) + N');'"));
    }

    // OBJECT_ID without the database part resolves in the session's database, and a kind decided in
    // Rust rather than in the CASE sends OBJECT_DEFINITION for a table, which answers nothing.
    #[test]
    fn definition_query_locates_one_object_by_a_three_part_parameter() {
        let (sql, params) = definition_query("Sales", "dbo", "v_orders");

        assert_eq!(params, ["[Sales].[dbo].[v_orders]"]);
        assert!(sql.contains("o.object_id = OBJECT_ID(@P1)"));
        assert!(sql.contains("ELSE OBJECT_DEFINITION(OBJECT_ID(@P1)) END"));
        assert!(sql.contains("o.type IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
    }

    // An inner join on columns drops every procedure from the completion catalog, and an ORDER BY
    // without column_id interleaves the columns of the objects that share a name prefix.
    #[test]
    fn catalog_query_keeps_objects_without_columns_and_orders_by_object_then_column() {
        let sql = catalog_query("Sales");

        assert_eq!(sql.matches("[Sales].sys").count(), 4);
        assert!(sql.contains("LEFT JOIN [Sales].sys.columns c ON c.object_id = o.object_id"));
        assert!(sql.contains("LEFT JOIN [Sales].sys.types t ON t.user_type_id = c.user_type_id"));
        assert!(sql.contains("o.type IN ('U', 'V', 'P', 'PC', 'FN', 'IF', 'TF', 'FS', 'FT')"));
        assert!(sql.contains("ORDER BY s.name, o.name, c.column_id"));
        assert!(sql.contains("WHEN c.column_id IS NULL THEN CAST(NULL AS nvarchar(max))"));
        assert!(sql.contains("c.is_nullable = 1 THEN ' null' ELSE ' not null'"));
    }

    // A name reaching the SQL text instead of a parameter or doubled brackets ends a literal and runs
    // whatever follows it; the bracketed name appears exactly where a view is qualified.
    #[test]
    fn odd_names_reach_the_server_bracketed_or_as_parameters_only() {
        let quoted = quote_ident(ODD);
        let qualified = format!("{quoted}.sys");

        let (sql, params) = children_query(&Node::Schemas {
            database: ODD.to_owned(),
        });
        assert_eq!(sql.matches(qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert!(params.is_empty());

        let (sql, params) = children_query(&Node::Objects {
            database: ODD.to_owned(),
            schema: ODD.to_owned(),
            kind: ObjectKind::Table,
        });
        assert_eq!(sql.matches(qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [ODD]);

        let (sql, params) = children_query(&Node::Columns {
            database: ODD.to_owned(),
            schema: ODD.to_owned(),
            object: ODD.to_owned(),
        });
        assert_eq!(sql.matches(qualified.as_str()).count(), 2);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [format!("{quoted}.{quoted}.{quoted}")]);

        let (sql, params) = definition_query(ODD, ODD, ODD);
        assert_eq!(sql.matches(qualified.as_str()).count(), 7);
        assert!(!sql.contains(ODD));
        assert_eq!(params, [format!("{quoted}.{quoted}.{quoted}")]);

        let sql = catalog_query(ODD);
        assert_eq!(sql.matches(qualified.as_str()).count(), 4);
        assert!(!sql.contains(ODD));
    }
}
