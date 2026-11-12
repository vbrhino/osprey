//! Templates for an object: the CREATE, SELECT, INSERT, UPDATE, DELETE and EXEC the explorer offers.
//! The text is only generated; running it meets the same gate as anything the user typed.

use crate::db::catalog::quote_ident;

/// Which script the user asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptAs {
    /// The statements that recreate the object.
    Create,
    /// A `SELECT` of every column.
    Select,
    /// An `INSERT` of the columns the server does not fill itself.
    Insert,
    /// An `UPDATE` of the columns the server does not fill itself.
    Update,
    /// A `DELETE` with a condition left to fill in.
    Delete,
    /// An `EXEC` of a procedure with every parameter.
    Exec,
}

impl ScriptAs {
    /// The words of the explorer menu entry and of the tab title.
    pub fn label(self) -> &'static str {
        match self {
            Self::Create => "CREATE",
            Self::Select => "SELECT",
            Self::Insert => "INSERT",
            Self::Update => "UPDATE",
            Self::Delete => "DELETE",
            Self::Exec => "EXEC",
        }
    }
}

/// One column of a table or view as the server declares it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptColumn {
    /// Name of the column.
    pub name: String,
    /// Type with length, precision or scale, as it is written in a `CREATE TABLE`.
    pub type_name: String,
    /// Whether the column accepts NULL.
    pub nullable: bool,
    /// Seed and increment when the server numbers the column itself.
    pub identity: Option<(String, String)>,
    /// The expression of a computed column, and whether the server stores its value.
    pub computed: Option<(String, bool)>,
    /// Name and expression of the default constraint of the column.
    pub default: Option<(String, String)>,
}

/// One foreign key of a table, however many columns it pairs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptForeignKey {
    /// Name of the constraint.
    pub name: String,
    /// Columns of this table.
    pub columns: Vec<String>,
    /// Schema of the table the key points at.
    pub ref_schema: String,
    /// The table the key points at.
    pub ref_table: String,
    /// Columns of that table, in the order of `columns`.
    pub ref_columns: Vec<String>,
    /// What a delete of the referenced row does, as the server names it (`CASCADE`, `NO_ACTION`, …).
    pub on_delete: String,
    /// What an update of the referenced key does, as the server names it.
    pub on_update: String,
}

/// The primary key of a table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptKey {
    /// Name of the constraint.
    pub name: String,
    /// `CLUSTERED` or `NONCLUSTERED`.
    pub kind: String,
    /// Key columns in key order.
    pub columns: Vec<String>,
}

/// One parameter of a procedure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScriptParameter {
    /// Name including the leading `@`.
    pub name: String,
    /// Type with length, precision or scale.
    pub type_name: String,
    /// Whether the procedure hands a value back through it.
    pub output: bool,
    /// Whether the procedure declares a default for it.
    pub has_default: bool,
}

/// What a script is generated from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScriptSubject {
    /// A table, or a view when `is_table` is false.
    Table {
        /// Schema of the object.
        schema: String,
        /// Name of the object.
        name: String,
        /// Whether the object is a table; a view has no `CREATE`, `INSERT`, `UPDATE` or `DELETE` here.
        is_table: bool,
        /// Columns in declared order.
        columns: Vec<ScriptColumn>,
        /// The primary key, when there is one.
        primary_key: Option<ScriptKey>,
        /// Foreign keys the table has on other tables.
        foreign_keys: Vec<ScriptForeignKey>,
    },
    /// A stored procedure.
    Routine {
        /// Schema of the procedure.
        schema: String,
        /// Name of the procedure.
        name: String,
        /// Parameters in declared order.
        parameters: Vec<ScriptParameter>,
    },
}

/// The script `kind` for `subject` in `database`, or why the object cannot have that script. A
/// `CREATE` leaves the database out of its names so it runs in whichever database it is pasted to.
pub fn script(kind: ScriptAs, database: &str, subject: &ScriptSubject) -> Result<String, String> {
    match subject {
        ScriptSubject::Routine {
            schema,
            name,
            parameters,
        } if kind == ScriptAs::Exec => Ok(exec(database, schema, name, parameters)),
        ScriptSubject::Routine { .. } => Err(format!("{} needs a table", kind.label())),
        ScriptSubject::Table {
            schema,
            name,
            is_table,
            columns,
            primary_key,
            foreign_keys,
        } => {
            if !is_table && !matches!(kind, ScriptAs::Select | ScriptAs::Exec) {
                return Err(format!("{} needs a table", kind.label()));
            }
            let target = format!(
                "{}.{}.{}",
                quote_ident(database),
                quote_ident(schema),
                quote_ident(name)
            );
            match kind {
                ScriptAs::Create => Ok(create(
                    schema,
                    name,
                    columns,
                    primary_key.as_ref(),
                    foreign_keys,
                )),
                ScriptAs::Select => Ok(select(&target, columns)),
                ScriptAs::Insert => Ok(insert(&target, columns)),
                ScriptAs::Update => update(&target, columns),
                ScriptAs::Delete => Ok(format!("DELETE FROM {target}\nWHERE <search_condition>;")),
                ScriptAs::Exec => Err("EXEC needs a procedure".to_owned()),
            }
        }
    }
}

/// Whether the server fills the column itself, so a script leaves it out of a write.
fn server_filled(column: &ScriptColumn) -> bool {
    column.identity.is_some()
        || column.computed.is_some()
        || column.type_name.eq_ignore_ascii_case("timestamp")
}

/// The columns a write names: those the server does not fill itself.
fn writable(columns: &[ScriptColumn]) -> Vec<&ScriptColumn> {
    columns
        .iter()
        .filter(|column| !server_filled(column))
        .collect()
}

/// `<column, type>`, the placeholder for a value to fill in.
fn placeholder(column: &ScriptColumn) -> String {
    format!("<{}, {}>", column.name, column.type_name)
}

/// A `SELECT` listing every column.
fn select(target: &str, columns: &[ScriptColumn]) -> String {
    let list = columns
        .iter()
        .map(|column| quote_ident(&column.name))
        .collect::<Vec<_>>()
        .join(",\n       ");
    format!("SELECT {list}\nFROM {target};")
}

/// An `INSERT` of the writable columns, `DEFAULT VALUES` when the server fills them all.
fn insert(target: &str, columns: &[ScriptColumn]) -> String {
    let columns = writable(columns);
    if columns.is_empty() {
        return format!("INSERT INTO {target}\nDEFAULT VALUES;");
    }
    let names = columns
        .iter()
        .map(|column| quote_ident(&column.name))
        .collect::<Vec<_>>()
        .join(", ");
    let values = columns
        .iter()
        .map(|column| placeholder(column))
        .collect::<Vec<_>>()
        .join(", ");
    format!("INSERT INTO {target} ({names})\nVALUES ({values});")
}

/// An `UPDATE` of the writable columns with a condition left to fill in.
fn update(target: &str, columns: &[ScriptColumn]) -> Result<String, String> {
    let columns = writable(columns);
    if columns.is_empty() {
        return Err("no column to update".to_owned());
    }
    let assignments = columns
        .iter()
        .map(|column| format!("{} = {}", quote_ident(&column.name), placeholder(column)))
        .collect::<Vec<_>>()
        .join(",\n    ");
    Ok(format!(
        "UPDATE {target}\nSET {assignments}\nWHERE <search_condition>;"
    ))
}

/// An `EXEC` naming every parameter, its type and what else the server says of it in a comment.
fn exec(database: &str, schema: &str, name: &str, parameters: &[ScriptParameter]) -> String {
    let target = format!(
        "{}.{}.{}",
        quote_ident(database),
        quote_ident(schema),
        quote_ident(name)
    );
    if parameters.is_empty() {
        return format!("EXEC {target};");
    }
    let mut text = format!("EXEC {target}");
    for (index, parameter) in parameters.iter().enumerate() {
        let mut notes = vec![parameter.type_name.as_str()];
        if parameter.output {
            notes.push("output");
        }
        if parameter.has_default {
            notes.push("has default");
        }
        let last = index + 1 == parameters.len();
        let output = if parameter.output { " OUTPUT" } else { "" };
        text.push_str(&format!(
            "\n    {} = NULL{output}{} -- {}",
            parameter.name,
            if last { ";" } else { "," },
            notes.join(", ")
        ));
    }
    text
}

/// `CREATE TABLE` with its columns, defaults and primary key, then one `ALTER TABLE` per foreign key
/// so that the tables can be created in any order.
fn create(
    schema: &str,
    name: &str,
    columns: &[ScriptColumn],
    primary_key: Option<&ScriptKey>,
    foreign_keys: &[ScriptForeignKey],
) -> String {
    let table = format!("{}.{}", quote_ident(schema), quote_ident(name));
    let mut lines: Vec<String> = columns.iter().map(column_line).collect();
    if let Some(key) = primary_key {
        lines.push(format!(
            "CONSTRAINT {} PRIMARY KEY {} ({})",
            quote_ident(&key.name),
            key.kind,
            name_list(&key.columns)
        ));
    }
    let mut text = format!("CREATE TABLE {table} (\n    {}\n);", lines.join(",\n    "));
    for key in foreign_keys {
        text.push_str(&format!(
            "\nALTER TABLE {table} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {}.{} ({}){}{};",
            quote_ident(&key.name),
            name_list(&key.columns),
            quote_ident(&key.ref_schema),
            quote_ident(&key.ref_table),
            name_list(&key.ref_columns),
            action("DELETE", &key.on_delete),
            action("UPDATE", &key.on_update),
        ));
    }
    text
}

/// One column of a `CREATE TABLE`.
fn column_line(column: &ScriptColumn) -> String {
    let name = quote_ident(&column.name);
    if let Some((expression, persisted)) = &column.computed {
        let persisted = if *persisted { " PERSISTED" } else { "" };
        return format!("{name} AS {expression}{persisted}");
    }
    let mut line = format!("{name} {}", column.type_name);
    if let Some((seed, increment)) = &column.identity {
        line.push_str(&format!(" IDENTITY({seed},{increment})"));
    }
    line.push_str(if column.nullable {
        " NULL"
    } else {
        " NOT NULL"
    });
    if let Some((constraint, expression)) = &column.default {
        line.push_str(&format!(
            " CONSTRAINT {} DEFAULT {expression}",
            quote_ident(constraint)
        ));
    }
    line
}

/// `[a], [b]`.
fn name_list(names: &[String]) -> String {
    names
        .iter()
        .map(|name| quote_ident(name))
        .collect::<Vec<_>>()
        .join(", ")
}

/// ` ON DELETE CASCADE` for an action the server names, nothing for the default `NO_ACTION`.
fn action(event: &str, action: &str) -> String {
    if action.is_empty() || action == "NO_ACTION" {
        String::new()
    } else {
        format!(" ON {event} {}", action.replace('_', " "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(name: &str, type_name: &str) -> ScriptColumn {
        ScriptColumn {
            name: name.to_owned(),
            type_name: type_name.to_owned(),
            nullable: false,
            ..ScriptColumn::default()
        }
    }

    fn orders() -> ScriptSubject {
        let id = ScriptColumn {
            identity: Some(("1".to_owned(), "1".to_owned())),
            ..column("id", "int")
        };
        let status = ScriptColumn {
            default: Some(("DF_orders_status".to_owned(), "('new')".to_owned())),
            ..column("status", "nvarchar(20)")
        };
        let total = ScriptColumn {
            computed: Some(("([qty]*[price])".to_owned(), false)),
            ..column("total", "decimal(18,2)")
        };
        let stamp = column("rv", "timestamp");
        ScriptSubject::Table {
            schema: "dbo".to_owned(),
            name: "orders".to_owned(),
            is_table: true,
            columns: vec![
                id,
                column("customer_id", "int"),
                status,
                column("qty", "int"),
                column("price", "decimal(18,2)"),
                total,
                stamp,
            ],
            primary_key: Some(ScriptKey {
                name: "PK_orders".to_owned(),
                kind: "CLUSTERED".to_owned(),
                columns: vec!["id".to_owned()],
            }),
            foreign_keys: vec![ScriptForeignKey {
                name: "FK_orders_customer".to_owned(),
                columns: vec!["customer_id".to_owned()],
                ref_schema: "dbo".to_owned(),
                ref_table: "customer".to_owned(),
                ref_columns: vec!["id".to_owned()],
                on_delete: "SET_NULL".to_owned(),
                on_update: "NO_ACTION".to_owned(),
            }],
        }
    }

    // A column the server fills in an INSERT or UPDATE fails the statement at run time.
    #[test]
    fn insert_and_update_leave_out_identity_computed_and_rowversion_columns() {
        let insert = script(ScriptAs::Insert, "shop", &orders()).unwrap();
        assert_eq!(
            insert,
            "INSERT INTO [shop].[dbo].[orders] ([customer_id], [status], [qty], [price])\n\
             VALUES (<customer_id, int>, <status, nvarchar(20)>, <qty, int>, <price, decimal(18,2)>);"
        );
        let update = script(ScriptAs::Update, "shop", &orders()).unwrap();
        assert!(
            !update.contains("[id]") && !update.contains("[total]") && !update.contains("[rv]")
        );
        assert!(update.contains("[qty] = <qty, int>"), "{update}");
    }

    // A CREATE without its defaults, key or foreign keys is not a recreation of the table.
    #[test]
    fn create_carries_identity_default_computed_primary_key_and_foreign_keys() {
        let text = script(ScriptAs::Create, "shop", &orders()).unwrap();
        for part in [
            "[id] int IDENTITY(1,1) NOT NULL",
            "[status] nvarchar(20) NOT NULL CONSTRAINT [DF_orders_status] DEFAULT ('new')",
            "[total] AS ([qty]*[price])",
            "CONSTRAINT [PK_orders] PRIMARY KEY CLUSTERED ([id])",
            "ALTER TABLE [dbo].[orders] ADD CONSTRAINT [FK_orders_customer] FOREIGN KEY \
             ([customer_id]) REFERENCES [dbo].[customer] ([id]) ON DELETE SET NULL;",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(
            !text.contains("[shop]"),
            "a CREATE must run in any database: {text}"
        );
    }

    // A parameter missing from the template is a parameter the caller forgets to pass.
    #[test]
    fn exec_lists_every_parameter_with_its_type_as_a_comment() {
        let subject = ScriptSubject::Routine {
            schema: "dbo".to_owned(),
            name: "place_order".to_owned(),
            parameters: vec![
                ScriptParameter {
                    name: "@customer_id".to_owned(),
                    type_name: "int".to_owned(),
                    ..ScriptParameter::default()
                },
                ScriptParameter {
                    name: "@note".to_owned(),
                    type_name: "nvarchar(max)".to_owned(),
                    has_default: true,
                    ..ScriptParameter::default()
                },
                ScriptParameter {
                    name: "@order_id".to_owned(),
                    type_name: "int".to_owned(),
                    output: true,
                    ..ScriptParameter::default()
                },
            ],
        };
        assert_eq!(
            script(ScriptAs::Exec, "shop", &subject).unwrap(),
            "EXEC [shop].[dbo].[place_order]\n\
             \x20   @customer_id = NULL, -- int\n\
             \x20   @note = NULL, -- nvarchar(max), has default\n\
             \x20   @order_id = NULL OUTPUT; -- int, output"
        );
    }

    // A view cannot be inserted into through a template that was built for a table.
    #[test]
    fn a_view_only_has_a_select() {
        let ScriptSubject::Table {
            schema,
            name,
            columns,
            ..
        } = orders()
        else {
            unreachable!()
        };
        let view = ScriptSubject::Table {
            schema,
            name,
            is_table: false,
            columns,
            primary_key: None,
            foreign_keys: Vec::new(),
        };
        assert!(script(ScriptAs::Select, "shop", &view).is_ok());
        for kind in [
            ScriptAs::Create,
            ScriptAs::Insert,
            ScriptAs::Update,
            ScriptAs::Delete,
        ] {
            assert_eq!(
                script(kind, "shop", &view),
                Err(format!("{} needs a table", kind.label()))
            );
        }
    }

    // A composite key written in the wrong order, ON DELETE and ON UPDATE swapped, or a lost PERSISTED
    // gives a table that differs from the one scripted.
    #[test]
    fn create_keeps_composite_key_order_actions_and_persisted() {
        let subject = ScriptSubject::Table {
            schema: "dbo".to_owned(),
            name: "line".to_owned(),
            is_table: true,
            columns: vec![
                column("a", "int"),
                column("b", "int"),
                ScriptColumn {
                    computed: Some(("([a]+[b])".to_owned(), true)),
                    ..column("sum", "int")
                },
            ],
            primary_key: Some(ScriptKey {
                name: "PK_line".to_owned(),
                kind: "NONCLUSTERED".to_owned(),
                columns: vec!["b".to_owned(), "a".to_owned()],
            }),
            foreign_keys: vec![ScriptForeignKey {
                name: "FK_line".to_owned(),
                columns: vec!["b".to_owned(), "a".to_owned()],
                ref_schema: "x".to_owned(),
                ref_table: "y".to_owned(),
                ref_columns: vec!["q".to_owned(), "p".to_owned()],
                on_delete: "NO_ACTION".to_owned(),
                on_update: "SET_DEFAULT".to_owned(),
            }],
        };
        assert_eq!(
            script(ScriptAs::Create, "shop", &subject).unwrap(),
            "CREATE TABLE [dbo].[line] (\n    [a] int NOT NULL,\n    [b] int NOT NULL,\n    \
             [sum] AS ([a]+[b]) PERSISTED,\n    \
             CONSTRAINT [PK_line] PRIMARY KEY NONCLUSTERED ([b], [a])\n);\n\
             ALTER TABLE [dbo].[line] ADD CONSTRAINT [FK_line] FOREIGN KEY ([b], [a]) \
             REFERENCES [x].[y] ([q], [p]) ON UPDATE SET DEFAULT;"
        );
    }

    // A table whose columns the server fills has nothing to name: `INSERT INTO t ()` is invalid, and
    // an UPDATE with an empty SET is too.
    #[test]
    fn a_table_the_server_fills_gets_default_values_and_no_update() {
        let subject = ScriptSubject::Table {
            schema: "dbo".to_owned(),
            name: "t".to_owned(),
            is_table: true,
            columns: vec![ScriptColumn {
                identity: Some(("1".to_owned(), "1".to_owned())),
                ..column("id", "int")
            }],
            primary_key: None,
            foreign_keys: Vec::new(),
        };
        assert_eq!(
            script(ScriptAs::Insert, "d", &subject).unwrap(),
            "INSERT INTO [d].[dbo].[t]\nDEFAULT VALUES;"
        );
        assert_eq!(
            script(ScriptAs::Update, "d", &subject),
            Err("no column to update".to_owned())
        );
        assert_eq!(
            script(ScriptAs::Delete, "d", &subject).unwrap(),
            "DELETE FROM [d].[dbo].[t]\nWHERE <search_condition>;"
        );
        assert_eq!(
            script(ScriptAs::Select, "d", &orders()).unwrap(),
            "SELECT [id],\n       [customer_id],\n       [status],\n       [qty],\n       [price],\n       \
             [total],\n       [rv]\nFROM [d].[dbo].[orders];"
        );
    }

    // EXEC on a table, a table script on a procedure and a parameterless procedure each have to say
    // so instead of producing broken text.
    #[test]
    fn exec_and_table_scripts_refuse_the_wrong_object() {
        let routine = ScriptSubject::Routine {
            schema: "dbo".to_owned(),
            name: "p".to_owned(),
            parameters: Vec::new(),
        };
        assert_eq!(
            script(ScriptAs::Exec, "d", &routine).unwrap(),
            "EXEC [d].[dbo].[p];"
        );
        assert_eq!(
            script(ScriptAs::Insert, "d", &routine),
            Err("INSERT needs a table".to_owned())
        );
        assert_eq!(
            script(ScriptAs::Exec, "d", &orders()),
            Err("EXEC needs a procedure".to_owned())
        );
    }
}
