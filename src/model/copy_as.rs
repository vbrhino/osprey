//! The grid's `Copy as` menu: a result set as an `IN (...)` list, INSERT statements, Markdown or JSON.

use crate::db::catalog::quote_ident;
use crate::model::export::{Format, export};
use crate::model::result::{ResultSet, without_marks};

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
const NUMERIC_TYPES: [&str; 10] = [
    "tinyint",
    "smallint",
    "int",
    "bigint",
    "decimal",
    "numeric",
    "float",
    "real",
    "money",
    "smallmoney",
];

/// The text of `rs` in the form `kind` asks for, in display order (`order` as in [`export`]): every
/// row, the columns as the grid shows them; `None` when the text cannot be written. `col` is the
/// column an `IN (...)` list reads (an empty set gives `IN (NULL)`, which matches nothing) and `table`
/// the target of an `INSERT`.
pub fn copy_as(
    rs: &ResultSet,
    order: Option<&[u32]>,
    kind: CopyAs,
    col: usize,
    table: &str,
) -> Option<String> {
    let rows = order.map_or(rs.row_count(), |order| order.len().min(rs.row_count()));
    let source = |row: usize| order.map_or(row, |order| order[row] as usize);
    let rs = &*without_marks(rs);
    match kind {
        CopyAs::InList => Some(in_list(rs, col, (0..rows).map(source))),
        CopyAs::Insert => Some(insert(rs, table, (0..rows).map(source))),
        CopyAs::Markdown => exported(rs, order, Format::Markdown, table),
        CopyAs::Json => exported(rs, order, Format::Json, table),
    }
}

/// The set written by [`export`] in `format`.
fn exported(rs: &ResultSet, order: Option<&[u32]>, format: Format, table: &str) -> Option<String> {
    let mut out = Vec::new();
    export(rs, None, order, format, table, &mut out).ok()?;
    String::from_utf8(out).ok()
}

/// Whether column `col` holds numbers, by its server type.
fn is_numeric(rs: &ResultSet, col: usize) -> bool {
    rs.columns().get(col).is_some_and(|column| {
        NUMERIC_TYPES
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&column.type_name))
    })
}

/// `IN (a, b, ...)` over column `col` of `rows`.
fn in_list(rs: &ResultSet, col: usize, rows: impl Iterator<Item = usize>) -> String {
    let numeric = is_numeric(rs, col);
    let mut out = String::from("IN (");
    for (index, row) in rows.enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        push_literal(&mut out, rs, row, col, numeric);
    }
    if out.ends_with('(') {
        out.push_str("NULL");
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
    let numeric: Vec<bool> = (0..names.len()).map(|col| is_numeric(rs, col)).collect();
    let prefix = format!("INSERT INTO {table} ({}) VALUES (", names.join(", "));
    let mut out = String::new();
    for row in rows {
        out.push_str(&prefix);
        for (col, &numeric) in numeric.iter().enumerate() {
            if col > 0 {
                out.push_str(", ");
            }
            push_literal(&mut out, rs, row, col, numeric);
        }
        out.push_str(");\n");
    }
    out
}

/// The cell as a T-SQL literal: `NULL`, a bare number in a numeric column, else `N'text'` with every
/// `'` doubled.
fn push_literal(out: &mut String, rs: &ResultSet, row: usize, col: usize, numeric: bool) {
    let Some(value) = rs.cell(row, col) else {
        out.push_str("NULL");
        return;
    };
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

    fn text(rs: &ResultSet, order: Option<&[u32]>, kind: CopyAs, col: usize) -> String {
        copy_as(rs, order, kind, col, "[dbo].[t]").unwrap()
    }

    // a NULL left as text, a quote left single or a number left quoted breaks the query it is pasted in.
    #[test]
    fn an_in_list_writes_null_doubles_quotes_and_leaves_numbers_bare() {
        let names = set(
            &[("n", "nvarchar")],
            &[&[Some("d'Artagnan")], &[None], &[Some("x")]],
        );
        assert_eq!(
            text(&names, None, CopyAs::InList, 0),
            "IN (N'd''Artagnan', NULL, N'x')"
        );
        let ids = set(&[("id", "int")], &[&[Some("1")], &[None], &[Some("-2.5")]]);
        assert_eq!(text(&ids, None, CopyAs::InList, 0), "IN (1, NULL, -2.5)");
    }

    // a numeric type missing from the list is pasted quoted; a text column holding digits must stay quoted.
    #[test]
    fn exactly_the_numeric_types_are_bare() {
        for type_name in [
            "tinyint",
            "smallint",
            "int",
            "bigint",
            "decimal",
            "numeric",
            "float",
            "real",
            "money",
            "smallmoney",
        ] {
            let rs = set(&[("v", type_name)], &[&[Some("1.5")]]);
            assert_eq!(
                text(&rs, None, CopyAs::InList, 0),
                "IN (1.5)",
                "{type_name}"
            );
        }
        for type_name in ["bit", "datetime", "varchar", "nvarchar", "uniqueidentifier"] {
            let rs = set(&[("v", type_name)], &[&[Some("123")]]);
            assert_eq!(
                text(&rs, None, CopyAs::InList, 0),
                "IN (N'123')",
                "{type_name}"
            );
        }
    }

    // a numeric column holding text that is no number (`NaN`, `1; DROP`) must stay quoted, never bare.
    #[test]
    fn a_numeric_column_value_that_is_no_number_stays_quoted() {
        let rs = set(&[("v", "float")], &[&[Some("NaN")], &[Some("1; DROP")]]);
        assert_eq!(
            text(&rs, None, CopyAs::InList, 0),
            "IN (N'NaN', N'1; DROP')"
        );
    }

    // `IN ()` is a syntax error where the list is pasted; `IN (NULL)` is valid and matches nothing.
    #[test]
    fn an_empty_set_gives_a_valid_list() {
        let rs = set(&[("v", "int")], &[]);
        assert_eq!(text(&rs, None, CopyAs::InList, 0), "IN (NULL)");
    }

    // an IN-list built from set order instead of display order, or from an order shorter than the
    // set, lists rows the grid does not show.
    #[test]
    fn an_in_list_follows_the_display_order_and_only_its_rows() {
        let rs = set(&[("v", "int")], &[&[Some("1")], &[Some("2")], &[Some("3")]]);
        assert_eq!(text(&rs, Some(&[2, 0]), CopyAs::InList, 0), "IN (3, 1)");
    }

    // columns come out in the grid's order and rows in the display order; quotes and `]` are escaped.
    #[test]
    fn insert_follows_the_grid_order_and_escapes_names_and_values() {
        let rs = set(
            &[("name", "nvarchar"), ("a]b", "int")],
            &[&[Some("o'neil"), Some("1")], &[Some("b"), None]],
        );
        assert_eq!(
            text(&rs, Some(&[1, 0]), CopyAs::Insert, 0),
            "INSERT INTO [dbo].[t] ([name], [a]]b]) VALUES (N'b', NULL);\n\
             INSERT INTO [dbo].[t] ([name], [a]]b]) VALUES (N'o''neil', 1);\n"
        );
    }

    // Markdown and JSON must take the display order and keep NULLs; swapped formats or a dropped
    // order would still produce text.
    #[test]
    fn markdown_and_json_follow_the_display_order_and_keep_null() {
        let rs = set(
            &[("id", "int"), ("n", "nvarchar")],
            &[&[Some("1"), Some("a")], &[Some("2"), None]],
        );
        assert_eq!(
            text(&rs, Some(&[1, 0]), CopyAs::Markdown, 0),
            "| id | n |\n| --- | --- |\n| 2 | NULL |\n| 1 | a |\n"
        );
        assert_eq!(
            text(&rs, Some(&[1, 0]), CopyAs::Json, 0),
            r#"[{"id":"2","n":null},{"id":"1","n":"a"}]"#
        );
    }

    // 100 000 cells of the heavier path: a wrong row or column count shows in the output, no timing.
    #[test]
    fn a_hundred_thousand_cells_copy_whole() {
        let mut rs = ResultSet::new(
            ["id", "n"]
                .map(|name| ColumnMeta {
                    name: name.to_owned(),
                    type_name: "int".to_owned(),
                })
                .to_vec(),
        );
        for row in 0..50_000 {
            for _ in 0..2 {
                rs.push_cell(|text| {
                    text.push_str(&row.to_string());
                    true
                })
                .unwrap();
            }
        }
        let inserts = text(&rs, None, CopyAs::Insert, 0);
        assert_eq!(inserts.lines().count(), 50_000);
        assert!(inserts.ends_with("VALUES (49999, 49999);\n"));
        let list = text(&rs, None, CopyAs::InList, 1);
        assert!(list.starts_with("IN (0, 1, 2") && list.ends_with("49999)"));
    }

    // the match markers of a search hit are for the grid only: a copy or an export that keeps them
    // puts invisible control characters (or `\uE000` escapes) in the clipboard and in files.
    #[test]
    fn copies_and_exports_leave_the_match_markers_out() {
        use crate::model::result::MATCH_TYPE;
        let rs = set(
            &[("match", MATCH_TYPE), ("note", "keyword")],
            &[&[Some("note: \u{E000}paid\u{E001} in full"), Some("paid")]],
        );
        for kind in CopyAs::ALL {
            let copied = text(&rs, None, kind, 0);
            assert!(
                !copied.contains(['\u{E000}', '\u{E001}']) && !copied.contains("\\uE00"),
                "{kind:?}: {copied:?}"
            );
            assert!(
                copied.contains("note: paid in full"),
                "{kind:?}: {copied:?}"
            );
        }
        let mut file = Vec::new();
        export(&rs, None, None, Format::Csv, "", &mut file).unwrap();
        assert_eq!(
            String::from_utf8(file).unwrap(),
            "match,note\r\nnote: paid in full,paid\r\n"
        );
    }
}
