//! Scratch probe for P-15 review findings; deleted before commit.

use mssql_ui::db::catalog::{CatalogObject, Item, ObjectKind};
use mssql_ui::ui::complete::{complete, identifier_at};

fn object(schema: &str, name: &str, kind: ObjectKind, columns: &[(&str, &str)]) -> CatalogObject {
    CatalogObject {
        schema: schema.into(),
        name: name.into(),
        kind,
        columns: columns
            .iter()
            .map(|(name, detail)| Item {
                name: (*name).into(),
                detail: (*detail).into(),
            })
            .collect(),
    }
}

fn catalog() -> Vec<CatalogObject> {
    vec![
        object(
            "dbo",
            "orders",
            ObjectKind::Table,
            &[
                ("recorded", "datetime2"),
                ("order_id", "int"),
                ("customer_id", "int"),
                ("note", "nvarchar(200)"),
            ],
        ),
        object("sales", "lines", ObjectKind::Table, &[("line_id", "int")]),
        object("sales", "recent", ObjectKind::View, &[("order_id", "int")]),
        object("reporting", "total_orders", ObjectKind::Procedure, &[]),
    ]
}

fn main() {
    let catalog = catalog();
    for sql in [
        "SELECT * FROM orders o, sales.lines l WHERE l.",
        "SELECT * FROM orders o JOIN sales.lines l WHERE l.",
        "SELECT * FROM orders o, sales.lines l WHERE ",
        "SELECT * FROM [sal",
        "SELECT * FROM [",
        "SELECT * FROM [ord",
        "SELECT * FROM \"ord",
        "INSERT INTO orders (recorded, ",
        "SELECT * FROM orders WHERE x IN (1, ",
        "SELECT a, ",
        "-- c\nSELECT * FROM ",
        "UPDATE orders SET note = 'x', ",
    ] {
        let (range, got) = complete(sql, sql.chars().count(), &catalog, 20);
        println!(
            "{sql:?} range={range:?} word={:?} -> {:?}",
            &sql[range.clone()],
            got.iter().map(|c| c.insert.as_str()).collect::<Vec<_>>()
        );
    }
    for (sql, cursor) in [
        ("[a]]b].[c]", 2),
        ("[a]]b].[c]", 4),
        ("[a]]b].[c]", 8),
        ("SELECT -- x\nFROM orders", 17),
        ("SELECT /* x */ [s].[t]", 18),
        ("SELECT * FROM orders -- c", 24),
    ] {
        println!("{sql:?} @{cursor} -> {:?}", identifier_at(sql, cursor));
    }
}
