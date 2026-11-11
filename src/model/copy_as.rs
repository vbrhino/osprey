//! The grid's `Copy as` menu: a result set as an `IN (...)` list, INSERT statements, Markdown or JSON.

use crate::db::catalog::quote_ident;
use crate::model::export::{Format, export};
use crate::model::result::ResultSet;

/// What the `Copy as` menu of the grid turns rows into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyAs {
    /// `IN (...)` over the values of one column.
    InList,
    /// One `INSERT` statement per row.
    Insert,
    /// A Markdown table.
    Markdown,
    /// A JSON array of objects.
    Json,
}

impl CopyAs {
    /// Every entry of the menu, in the order it lists them.
    pub const ALL: [CopyAs; 4] = [Self::InList, Self::Insert, Self::Markdown, Self::Json];

    /// The menu entry's text.
    pub fn label(self) -> &'static str {
        match self {
            Self::InList => "IN (...)",
            Self::Insert => "INSERT statements",
            Self::Markdown => "Markdown table",
            Self::Json => "JSON",
        }
    }
}

/// Server types whose values are written without quotes.
const NUMERIC_TYPES: [&str; 9] = [
    "tinyint", "smallint", "int", "bigint", "decimal", "numeric", "float", "real", "money",
];

/// The text of `rs` in the form `kind` asks for, in display order (`order` as in [`export`]): every
/// row, the columns as the grid shows them. `col` is the column an `IN (...)` list reads and `table`
/// the target of an `INSERT`.
pub fn copy_as(
    rs: &ResultSet,
    order: Option<&[u32]>,
    kind: CopyAs,
    col: usize,
    table: &str,
) -> String {
    let rows = order.map_or(rs.row_count(), |order| order.len().min(rs.row_count()));
    let source = |row: usize| order.map_or(row, |order| order[row] as usize);
    match kind {
        CopyAs::InList => in_list(rs, col, (0..rows).map(source)),
        CopyAs::Insert => insert(rs, table, (0..rows).map(source)),
        CopyAs::Markdown => exported(rs, order, Format::Markdown, table),
        CopyAs::Json => exported(rs, order, Format::Json, table),
    }
}

/// The set written by [`export`] in `format`.
fn exported(rs: &ResultSet, order: Option<&[u32]>, format: Format, table: &str) -> String {
    let mut out = Vec::new();
    if export(rs, None, order, format, table, &mut out).is_err() {
        return String::new();
    }
    String::from_utf8(out).unwrap_or_default()
}

/// `IN (a, b, ...)` over column `col` of `rows`.
fn in_list(rs: &ResultSet, col: usize, rows: impl Iterator<Item = usize>) -> String {
    let mut out = String::from("IN (");
    for (index, row) in rows.enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        push_literal(&mut out, rs, row, col);
    }
    out.push(')');
    out
}

/// One `INSERT INTO table (columns) VALUES (...);` line per row of `rows`.
fn insert(rs: &ResultSet, table: &str, rows: impl Iterator<Item = usize>) -> String {
    let names: Vec<String> = rs
        .columns()
        .iter()
        .map(|column| quote_ident(&column.name))
        .collect();
    let prefix = format!("INSERT INTO {table} ({}) VALUES (", names.join(", "));
    let mut out = String::new();
    for row in rows {
        out.push_str(&prefix);
        for col in 0..names.len() {
            if col > 0 {
                out.push_str(", ");
            }
            push_literal(&mut out, rs, row, col);
        }
        out.push_str(");\n");
    }
    out
}

/// The cell as a T-SQL literal: `NULL`, a bare number in a numeric column, else `N'text'` with every
/// `'` doubled.
fn push_literal(out: &mut String, rs: &ResultSet, row: usize, col: usize) {
    let Some(value) = rs.cell(row, col) else {
        out.push_str("NULL");
        return;
    };
    let numeric = rs.columns().get(col).is_some_and(|column| {
        NUMERIC_TYPES.contains(&column.type_name.to_ascii_lowercase().as_str())
    });
    if numeric && value.parse::<f64>().is_ok_and(f64::is_finite) {
        out.push_str(value);
        return;
    }
    out.push_str("N'");
    out.push_str(&value.replace('\'', "''"));
    out.push('\'');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;

    fn set(columns: &[(&str, &str)], rows: &[&[Option<&str>]]) -> ResultSet {
        let columns = columns
            .iter()
            .map(|&(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .collect();
        let mut rs = ResultSet::new(columns);
        for row in rows {
            for value in row.iter().copied() {
                rs.push_cell(|text| match value {
                    Some(value) => {
                        text.push_str(value);
                        true
                    }
                    None => false,
                })
                .unwrap();
            }
        }
        rs
    }

    // a NULL left as text, a quote left single or a number left quoted breaks the query it is pasted in.
    #[test]
    fn an_in_list_writes_null_doubles_quotes_and_leaves_numbers_bare() {
        let names = set(
            &[("n", "nvarchar")],
            &[&[Some("d'Artagnan")], &[None], &[Some("x")]],
        );
        assert_eq!(
            copy_as(&names, None, CopyAs::InList, 0, ""),
            "IN (N'd''Artagnan', NULL, N'x')"
        );
        let ids = set(&[("id", "int")], &[&[Some("1")], &[None], &[Some("-2.5")]]);
        assert_eq!(
            copy_as(&ids, None, CopyAs::InList, 0, ""),
            "IN (1, NULL, -2.5)"
        );
    }

    // a numeric column holding text that is no number (`NaN`, `1; DROP`) must stay quoted, never bare.
    #[test]
    fn a_numeric_column_value_that_is_no_number_stays_quoted() {
        let rs = set(&[("v", "float")], &[&[Some("NaN")], &[Some("1; DROP")]]);
        assert_eq!(
            copy_as(&rs, None, CopyAs::InList, 0, ""),
            "IN (N'NaN', N'1; DROP')"
        );
    }

    // columns come out in the grid's order and rows in the display order, the INSERT names the table.
    #[test]
    fn insert_follows_the_grid_order_of_columns_and_rows() {
        let rs = set(
            &[("name", "nvarchar"), ("id", "int")],
            &[&[Some("a"), Some("1")], &[Some("b"), None]],
        );
        assert_eq!(
            copy_as(&rs, Some(&[1, 0]), CopyAs::Insert, 0, "[dbo].[t]"),
            "INSERT INTO [dbo].[t] ([name], [id]) VALUES (N'b', NULL);\n\
             INSERT INTO [dbo].[t] ([name], [id]) VALUES (N'a', 1);\n"
        );
    }

    // 100 000 cells must build in a blink: a quadratic string build would stall the frame.
    #[test]
    fn a_hundred_thousand_cells_copy_fast() {
        let mut rs = ResultSet::new(vec![ColumnMeta {
            name: "id".to_owned(),
            type_name: "int".to_owned(),
        }]);
        for row in 0..100_000 {
            rs.push_cell(|text| {
                text.push_str(&row.to_string());
                true
            })
            .unwrap();
        }
        let started = std::time::Instant::now();
        let text = copy_as(&rs, None, CopyAs::InList, 0, "");
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        assert!(text.starts_with("IN (0, 1, 2") && text.ends_with("99999)"));
    }
}
