//! The explorer's catalog queries: the children of a node in the object tree.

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

/// Runs the query of `node` on `client` and collects one [`Item`] per row (columns: name, detail);
/// a failure of the driver or the server becomes its message.
pub async fn children(
    client: &mut Client<Compat<TcpStream>>,
    node: &Node,
) -> Result<Vec<Item>, String> {
    let (sql, names) = children_query(node);
    let params: Vec<&dyn ToSql> = names.iter().map(|name| name as &dyn ToSql).collect();

    let rows = client
        .query(sql.as_str(), params.as_slice())
        .await
        .map_err(|error| error.to_string())?
        .into_first_result()
        .await
        .map_err(|error| error.to_string())?;

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(Item {
            name: text(row, 0)?,
            detail: text(row, 1)?,
        });
    }
    Ok(items)
}

/// Column `column` of `row` as text, SQL NULL as the empty string; a column that is not text is a
/// broken catalog query, told as a message instead of a panic on the DB thread.
fn text(row: &Row, column: usize) -> Result<String, String> {
    row.try_get::<&str, _>(column)
        .map(|value| value.unwrap_or_default().to_owned())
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
    }
}
