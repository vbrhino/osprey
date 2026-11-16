//! Writing a result set out as CSV, TSV, JSON, Markdown or INSERT.
//!
//! Every writer goes row by row into `out`, so an export costs no memory beyond the writer; in exchange
//! the caller hands a buffered writer (`BufWriter` around a `File`), never a bare file handle.

use std::collections::HashSet;
use std::io::{self, Write};
use std::ops::Range;

use crate::db::catalog::quote_ident;
use crate::model::format::{CellFormat, ColumnType};
use crate::model::result::{ResultSet, without_marks};
use crate::model::sort::{ValueKind, value_kind};

/// A format a result set can be written out in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// RFC 4180 CSV: comma-separated, `\r\n` line endings, NULL an empty field.
    Csv,
    /// Tab-separated: control characters in a value become spaces, so a row stays one line.
    Tsv,
    /// A JSON array of objects keyed by column name, every value a string.
    Json,
    /// A Markdown table, for tickets and wikis.
    Markdown,
    /// One T-SQL `INSERT` statement per row, for scripts.
    Insert,
}

impl Format {
    /// Every format, in the order the UI lists them.
    pub const ALL: [Format; 5] = [
        Format::Csv,
        Format::Tsv,
        Format::Json,
        Format::Markdown,
        Format::Insert,
    ];

    /// File extension of a file in this format, without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Tsv => "tsv",
            Format::Json => "json",
            Format::Markdown => "md",
            Format::Insert => "sql",
        }
    }

    /// Name of this format in the UI.
    pub fn label(self) -> &'static str {
        match self {
            Format::Csv => "CSV",
            Format::Tsv => "TSV",
            Format::Json => "JSON",
            Format::Markdown => "Markdown",
            Format::Insert => "INSERT",
        }
    }
}

/// How faithfully an export carries what the grid shows; the default is the plain form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExportOptions {
    /// CSV and TSV: the text of a NULL cell (empty when unset).
    pub null_token: String,
    /// CSV and TSV: start the file with a UTF-8 byte order mark, which Excel needs to read UTF-8.
    pub bom: bool,
    /// CSV and TSV: prefix a text cell that starts with `=`, `+`, `-` or `@` with `'`, so a
    /// spreadsheet does not run it as a formula.
    pub formula_guard: bool,
    /// JSON and INSERT: write numbers bare, bits as booleans (JSON) or `0`/`1` (INSERT) and binary
    /// as `0x…`, by the column's server type, instead of every value as a string.
    pub typed: bool,
}

/// Writes display rows `rows` (all when None) of `rs` in `format` with the default options, in the
/// order `order` gives (display row `i` is source row `order[i]`); `table` names the target of
/// Insert ("[dbo].[t]").
pub fn export(
    rs: &ResultSet,
    rows: Option<Range<usize>>,
    order: Option<&[u32]>,
    format: Format,
    table: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    export_with(
        rs,
        rows,
        order,
        format,
        table,
        &ExportOptions::default(),
        out,
    )
}

/// [`export`] with `options` applied.
pub fn export_with(
    rs: &ResultSet,
    rows: Option<Range<usize>>,
    order: Option<&[u32]>,
    format: Format,
    table: &str,
    options: &ExportOptions,
    out: &mut dyn Write,
) -> io::Result<()> {
    let rs = &*without_marks(rs);
    let rows = source_rows(rs, order, rows);
    match format {
        Format::Csv => write_csv(rs, rows, options, out),
        Format::Tsv => write_tsv(rs, rows, options, CellFormat::default(), out),
        Format::Json => write_json(rs, rows, options.typed, out),
        Format::Markdown => write_markdown(rs, rows, out),
        Format::Insert => write_insert(rs, rows, table, options.typed, out),
    }
}

/// The TSV of display rows `rows` (all when None) of `rs` in the order `order` gives, every cell in
/// `formats`' display form: what the grid's plain copy hands over. A file is written by [`export`],
/// which keeps the canonical text the DB thread wrote.
pub fn copy_tsv(
    rs: &ResultSet,
    rows: Option<Range<usize>>,
    order: Option<&[u32]>,
    formats: CellFormat,
    out: &mut dyn Write,
) -> io::Result<()> {
    let rs = &*without_marks(rs);
    let rows = source_rows(rs, order, rows);
    write_tsv(rs, rows, &ExportOptions::default(), formats, out)
}

/// Whether a text cell starting with `=`, `+`, `-` or `@` would be run as a formula; a number in a
/// numeric column is data, not a formula.
fn needs_guard(rs: &ResultSet, col: usize, value: &str) -> bool {
    value.starts_with(['=', '+', '-', '@'])
        && !(is_kind(rs, col, ValueKind::Number) && is_number(value))
}

/// Whether column `col` holds `kind` by its server type.
fn is_kind(rs: &ResultSet, col: usize, kind: ValueKind) -> bool {
    rs.columns()
        .get(col)
        .is_some_and(|column| value_kind(&column.type_name) == kind)
}

/// Whether column `col` is a binary type, whose cells are already `0x…` text.
fn is_binary(rs: &ResultSet, col: usize) -> bool {
    rs.columns().get(col).is_some_and(|column| {
        let name = column.type_name.to_ascii_lowercase();
        matches!(
            name.split('(').next().unwrap_or(&name),
            "binary" | "varbinary" | "image" | "timestamp" | "rowversion"
        )
    })
}

/// Whether `value` is a finite number written as a plain decimal.
fn is_number(value: &str) -> bool {
    value.parse::<f64>().is_ok_and(f64::is_finite)
}

/// Whether `value` is `0x` followed by hex digits only.
fn is_hex_literal(value: &str) -> bool {
    value
        .strip_prefix("0x")
        .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// Whether `value` is a number as JSON spells it: no `+`, no leading zero, no bare `.5`.
fn is_json_number(value: &str) -> bool {
    matches!(
        serde_json::from_str::<serde_json::Value>(value),
        Ok(serde_json::Value::Number(_))
    )
}

/// The source rows behind display rows `rows`: mapped through `order`, both clamped to the rows `rs` has.
fn source_rows<'a>(
    rs: &'a ResultSet,
    order: Option<&'a [u32]>,
    rows: Option<Range<usize>>,
) -> impl Iterator<Item = usize> + 'a {
    let display_rows = order.map_or(rs.row_count(), |order| order.len().min(rs.row_count()));
    let rows = rows.unwrap_or(0..display_rows);
    (rows.start..rows.end.min(display_rows))
        .map(move |row| order.map_or(row, |order| order[row] as usize))
}

/// CSV: header row, then one `\r\n`-terminated line per row.
fn write_csv(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    options: &ExportOptions,
    out: &mut dyn Write,
) -> io::Result<()> {
    if options.bom {
        out.write_all(BOM)?;
    }
    for (index, column) in rs.columns().iter().enumerate() {
        if index > 0 {
            out.write_all(b",")?;
        }
        csv_field(&column.name, "", out)?;
    }
    out.write_all(b"\r\n")?;
    for row in rows {
        for col in 0..rs.columns().len() {
            if col > 0 {
                out.write_all(b",")?;
            }
            match rs.cell(row, col) {
                Some(value) => {
                    let guard = options.formula_guard && needs_guard(rs, col, value);
                    csv_field(value, if guard { "'" } else { "" }, out)?;
                }
                None => csv_field(&options.null_token, "", out)?,
            }
        }
        out.write_all(b"\r\n")?;
    }
    Ok(())
}

/// UTF-8 byte order mark.
const BOM: &[u8] = b"\xEF\xBB\xBF";

/// One CSV field, `prefix` first: quoted when it holds a comma, a quote or a line break, with every
/// `"` doubled.
fn csv_field(value: &str, prefix: &str, out: &mut dyn Write) -> io::Result<()> {
    if !value.contains(['"', ',', '\r', '\n']) {
        out.write_all(prefix.as_bytes())?;
        return out.write_all(value.as_bytes());
    }
    out.write_all(b"\"")?;
    out.write_all(prefix.as_bytes())?;
    write_replacing(value, out, '"', b"\"\"")?;
    out.write_all(b"\"")
}

/// TSV: header row, then one `\n`-terminated line per row; cells in `formats`' display form, which
/// is the canonical text for every export.
fn write_tsv(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    options: &ExportOptions,
    formats: CellFormat,
    out: &mut dyn Write,
) -> io::Result<()> {
    let types: Vec<ColumnType> = rs
        .columns()
        .iter()
        .map(|column| ColumnType::parse(&column.type_name))
        .collect();
    if options.bom {
        out.write_all(BOM)?;
    }
    for (index, column) in rs.columns().iter().enumerate() {
        if index > 0 {
            out.write_all(b"\t")?;
        }
        tsv_field(&column.name, "", out)?;
    }
    out.write_all(b"\n")?;
    for row in rows {
        for (col, ty) in types.iter().enumerate() {
            if col > 0 {
                out.write_all(b"\t")?;
            }
            match rs.cell(row, col) {
                Some(value) => {
                    // the guard reads the canonical text: a grouped number is still a number
                    let guard = options.formula_guard && needs_guard(rs, col, value);
                    tsv_field(
                        &formats.display(value, *ty),
                        if guard { "'" } else { "" },
                        out,
                    )?;
                }
                None => tsv_field(&options.null_token, "", out)?,
            }
        }
        out.write_all(b"\n")?;
    }
    Ok(())
}

/// One TSV field, `prefix` first: a tab or line break in the value would move or split the row, so
/// it becomes a space.
fn tsv_field(value: &str, prefix: &str, out: &mut dyn Write) -> io::Result<()> {
    out.write_all(prefix.as_bytes())?;
    let bytes = value.as_bytes();
    let mut start = 0;
    for (index, ch) in value.char_indices() {
        if matches!(ch, '\t' | '\r' | '\n') {
            out.write_all(&bytes[start..index])?;
            out.write_all(b" ")?;
            start = index + ch.len_utf8();
        }
    }
    out.write_all(&bytes[start..])
}

/// JSON: one array of objects, `[` … `]`, a `,` between the objects; values are strings unless `typed`.
fn write_json(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    typed: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let keys = json_keys(rs);
    out.write_all(b"[")?;
    for (index, row) in rows.enumerate() {
        if index > 0 {
            out.write_all(b",")?;
        }
        out.write_all(b"{")?;
        for (col, key) in keys.iter().enumerate() {
            if col > 0 {
                out.write_all(b",")?;
            }
            serde_json::to_writer(&mut *out, key)?;
            out.write_all(b":")?;
            match rs.cell(row, col) {
                Some(value)
                    if typed && is_kind(rs, col, ValueKind::Number) && is_json_number(value) =>
                {
                    out.write_all(value.as_bytes())?;
                }
                Some(flag @ ("0" | "1")) if typed && is_kind(rs, col, ValueKind::Bit) => {
                    out.write_all(if flag == "1" { b"true" } else { b"false" })?;
                }
                Some(value) => serde_json::to_writer(&mut *out, value)?,
                None => out.write_all(b"null")?,
            }
        }
        out.write_all(b"}")?;
    }
    out.write_all(b"]")
}

/// The column names as JSON keys: a name already taken gets the next free `_2`, `_3`, … so no key is lost.
fn json_keys(rs: &ResultSet) -> Vec<String> {
    let mut used: HashSet<String> = HashSet::new();
    rs.columns()
        .iter()
        .map(|column| {
            let mut key = column.name.clone();
            let mut suffix = 1;
            while !used.insert(key.clone()) {
                suffix += 1;
                key = format!("{}_{}", column.name, suffix);
            }
            key
        })
        .collect()
}

/// Markdown: a header row, a `---` row, then one line per row.
fn write_markdown(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    out: &mut dyn Write,
) -> io::Result<()> {
    out.write_all(b"|")?;
    for column in rs.columns() {
        out.write_all(b" ")?;
        markdown_cell(&column.name, out)?;
        out.write_all(b" |")?;
    }
    out.write_all(b"\n|")?;
    for _ in rs.columns() {
        out.write_all(b" --- |")?;
    }
    out.write_all(b"\n")?;
    for row in rows {
        out.write_all(b"|")?;
        for col in 0..rs.columns().len() {
            out.write_all(b" ")?;
            match rs.cell(row, col) {
                Some(value) => markdown_cell(value, out)?,
                None => out.write_all(b"NULL")?,
            }
            out.write_all(b" |")?;
        }
        out.write_all(b"\n")?;
    }
    Ok(())
}

/// One Markdown cell: a `|` would end the cell and a line break the row, so they become `\|` and `<br>`.
fn markdown_cell(value: &str, out: &mut dyn Write) -> io::Result<()> {
    const ESCAPED_PIPE: &[u8] = b"\\|";
    const LINE_BREAK: &[u8] = b"<br>";

    let bytes = value.as_bytes();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        let hit: Option<(usize, &[u8])> = match bytes[index] {
            b'|' => Some((index + 1, ESCAPED_PIPE)),
            b'\r' if bytes.get(index + 1) == Some(&b'\n') => Some((index + 2, LINE_BREAK)),
            b'\r' | b'\n' => Some((index + 1, LINE_BREAK)),
            _ => None,
        };
        let Some((next, replacement)) = hit else {
            index += 1;
            continue;
        };
        out.write_all(&bytes[start..index])?;
        out.write_all(replacement)?;
        start = next;
        index = next;
    }
    out.write_all(&bytes[start..])
}

/// INSERT: one statement per row, `table` as the caller names it, column names quoted; values are
/// `N'…'` strings unless `typed`.
fn write_insert(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    table: &str,
    typed: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let names: Vec<String> = rs
        .columns()
        .iter()
        .map(|column| quote_ident(&column.name))
        .collect();
    let prefix = format!("INSERT INTO {table} ({}) VALUES (", names.join(", "));
    for row in rows {
        out.write_all(prefix.as_bytes())?;
        for col in 0..names.len() {
            if col > 0 {
                out.write_all(b", ")?;
            }
            match rs.cell(row, col) {
                Some(value) if typed && is_bare_literal(rs, col, value) => {
                    out.write_all(value.as_bytes())?;
                }
                Some(value) => {
                    out.write_all(b"N'")?;
                    write_replacing(value, out, '\'', b"''")?;
                    out.write_all(b"'")?;
                }
                None => out.write_all(b"NULL")?,
            }
        }
        out.write_all(b");\n")?;
    }
    Ok(())
}

/// Whether T-SQL takes `value` of column `col` without quotes: a number, a bit, a `0x…` binary.
fn is_bare_literal(rs: &ResultSet, col: usize, value: &str) -> bool {
    if is_kind(rs, col, ValueKind::Number) {
        is_number(value)
    } else if is_kind(rs, col, ValueKind::Bit) {
        matches!(value, "0" | "1")
    } else {
        is_binary(rs, col) && is_hex_literal(value)
    }
}

/// Writes `value` with every `target` replaced by `replacement`, without copying the value.
fn write_replacing(
    value: &str,
    out: &mut dyn Write,
    target: char,
    replacement: &[u8],
) -> io::Result<()> {
    let mut pieces = value.split(target);
    if let Some(piece) = pieces.next() {
        out.write_all(piece.as_bytes())?;
    }
    for piece in pieces {
        out.write_all(replacement)?;
        out.write_all(piece.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::format::{DateFormat, NullDisplay, NumberFormat};
    use crate::model::result::ColumnMeta;

    fn column(name: &str) -> ColumnMeta {
        ColumnMeta {
            name: name.to_owned(),
            type_name: "nvarchar".to_owned(),
        }
    }

    fn result_set(columns: &[&str], rows: &[&[Option<&str>]]) -> ResultSet {
        let columns = columns.iter().copied().map(column).collect();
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

    fn exported(
        rs: &ResultSet,
        rows: Option<Range<usize>>,
        order: Option<&[u32]>,
        format: Format,
    ) -> String {
        let mut out = Vec::new();
        export(rs, rows, order, format, "[dbo].[persoon]", &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    // RFC 4180: only a field holding a comma, quote or line break is quoted, and there every quote is doubled;
    // a plain field is not quoted, NULL is an empty field, and every line ends in \r\n.
    #[test]
    fn csv_quotes_only_what_needs_it_and_doubles_quotes() {
        let rs = result_set(
            &["id", "naam"],
            &[
                &[Some("1"), Some("plain; space é")],
                &[Some("2"), Some("a,b")],
                &[Some("3"), Some("hij zei \"hallo\"")],
                &[Some("4"), Some("regel 1\nregel 2\r\n einde")],
                &[Some("5"), Some("a\rb")],
                &[None, Some("stort")],
            ],
        );
        let want = [
            "id,naam",
            "1,plain; space é",
            "2,\"a,b\"",
            "3,\"hij zei \"\"hallo\"\"\"",
            "4,\"regel 1\nregel 2\r\n einde\"",
            "5,\"a\rb\"",
            ",stort",
        ]
        .join("\r\n")
            + "\r\n";
        assert_eq!(exported(&rs, None, None, Format::Csv), want);
    }

    // a tab, CR or LF inside a value would move a cell into the next column or split the row:
    // each becomes a space, NULL stays an empty field, and lines end in \n.
    #[test]
    fn tsv_turns_tabs_and_line_breaks_into_spaces() {
        let rs = result_set(
            &["a", "b"],
            &[&[Some("x\ty"), Some("p\r\nq\rr\ns")], &[Some("ok"), None]],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Tsv),
            "a\tb\nx y\tp  q r s\nok\t\n"
        );
    }

    // every cell is a JSON string (the grid text is already formatted) and NULL is JSON null, not "NULL" or "";
    // a quote, backslash or line break in a value must be escaped by serde, not pasted in raw.
    #[test]
    fn json_writes_objects_of_strings_with_null_for_null() {
        let rs = result_set(
            &["id", "notitie"],
            &[
                &[Some("42"), Some("zei \"hallo\"\n✓ \\ pad")],
                &[None, Some("")],
            ],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Json),
            r#"[{"id":"42","notitie":"zei \"hallo\"\n✓ \\ pad"},{"id":null,"notitie":""}]"#
        );
    }

    // two columns with the same name would collapse into one JSON key, losing a whole column: repeats get _2, _3.
    #[test]
    fn json_suffixes_duplicate_column_names() {
        let rs = result_set(
            &["v", "v", "w", "v"],
            &[&[Some("1"), Some("2"), Some("3"), Some("4")]],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Json),
            r#"[{"v":"1","v_2":"2","w":"3","v_3":"4"}]"#
        );
    }

    // a column that is already named like a suffix (`v`, `v_2`, `v`) must not steal the key of an
    // earlier column: the next free suffix is taken, so every column keeps a key.
    #[test]
    fn json_keys_stay_distinct_when_a_suffix_is_already_taken() {
        let rs = result_set(&["v", "v_2", "v"], &[&[Some("1"), Some("2"), Some("3")]]);
        assert_eq!(
            exported(&rs, None, None, Format::Json),
            r#"[{"v":"1","v_2":"2","v_3":"3"}]"#
        );
    }

    // a `|` in a value would end the cell and a line break would end the row: escaped as \| and <br>,
    // NULL shown as the word NULL, and the --- row has one group per column.
    #[test]
    fn markdown_escapes_pipes_and_line_breaks_and_marks_null() {
        let rs = result_set(
            &["a", "b"],
            &[&[Some("x|y"), Some("p\nq\r\nr\rs")], &[None, Some("z")]],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Markdown),
            "| a | b |\n| --- | --- |\n| x\\|y | p<br>q<br>r<br>s |\n| NULL | z |\n"
        );
    }

    // a column name is written like any other value: an alias such as `a,b`, `x|y` or `p\tq` must be
    // escaped in the header row too, or the header lands in the wrong columns.
    #[test]
    fn headers_are_escaped_like_values() {
        let rs = result_set(
            &["a,b", "x|y", "p\tq"],
            &[&[Some("1"), Some("2"), Some("3")]],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Csv),
            "\"a,b\",x|y,p\tq\r\n1,2,3\r\n"
        );
        assert_eq!(
            exported(&rs, None, None, Format::Tsv),
            "a,b\tx|y\tp q\n1\t2\t3\n"
        );
        assert_eq!(
            exported(&rs, None, None, Format::Markdown),
            "| a,b | x\\|y | p\tq |\n| --- | --- | --- |\n| 1 | 2 | 3 |\n"
        );
    }

    // T-SQL: column names go through quote_ident (a `]` in a name doubled), values are N'' strings with
    // every ' doubled, NULL is the word NULL, and one statement stands per row.
    #[test]
    fn insert_writes_one_statement_per_row_with_quoted_names() {
        let rs = result_set(
            &["id", "it's", "a]b"],
            &[
                &[Some("1"), Some("d'Artagnan"), None],
                &[None, Some(""), Some("x")],
            ],
        );
        assert_eq!(
            exported(&rs, None, None, Format::Insert),
            "INSERT INTO [dbo].[persoon] ([id], [it's], [a]]b]) VALUES (N'1', N'd''Artagnan', NULL);\n\
             INSERT INTO [dbo].[persoon] ([id], [it's], [a]]b]) VALUES (NULL, N'', N'x');\n"
        );
    }

    // rows: Some(range) is a slice of the result set — the header is written once, an end past the last
    // row clamps instead of panicking, and an empty range still writes a valid document.
    #[test]
    fn rows_range_writes_a_slice_and_clamps_past_the_last_row() {
        let rs = result_set(&["n"], &[&[Some("1")], &[Some("2")], &[Some("3")]]);
        assert_eq!(
            exported(&rs, Some(1..99), None, Format::Csv),
            "n\r\n2\r\n3\r\n"
        );
        assert_eq!(
            exported(&rs, Some(1..3), None, Format::Json),
            r#"[{"n":"2"},{"n":"3"}]"#
        );
        assert_eq!(
            exported(&rs, Some(2..3), None, Format::Insert),
            "INSERT INTO [dbo].[persoon] ([n]) VALUES (N'3');\n"
        );
        assert_eq!(exported(&rs, Some(3..3), None, Format::Json), "[]");
    }

    // an order is the order the user sees: the rows leave in that order, `rows` counts display rows, and
    // a range longer than the order stops at its end instead of writing rows the grid never showed.
    #[test]
    fn an_order_writes_the_rows_in_display_order() {
        let rs = result_set(&["n"], &[&[Some("1")], &[Some("2")], &[Some("3")]]);
        let order = [2, 0, 1];
        assert_eq!(
            exported(&rs, None, Some(&order), Format::Csv),
            "n\r\n3\r\n1\r\n2\r\n"
        );
        assert_eq!(
            exported(&rs, Some(0..2), Some(&order), Format::Csv),
            "n\r\n3\r\n1\r\n"
        );
        assert_eq!(
            exported(&rs, Some(1..99), Some(&order[..2]), Format::Csv),
            "n\r\n1\r\n"
        );
        // the comma between objects follows the position in the output, not the row number: an order that
        // starts above its second row would otherwise glue two objects together.
        assert_eq!(
            exported(&rs, None, Some(&order), Format::Json),
            r#"[{"n":"3"},{"n":"1"},{"n":"2"}]"#
        );
    }

    // no whole-output String: the largest single write stays the size of one cell, not of the result set.
    #[test]
    fn export_streams_row_by_row_into_the_writer() {
        struct LargestWrite {
            largest: usize,
            total: usize,
        }
        impl Write for LargestWrite {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.largest = self.largest.max(buf.len());
                self.total += buf.len();
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let cell = "x".repeat(200);
        let mut rs = ResultSet::new(["a", "b", "c"].into_iter().map(column).collect());
        for _ in 0..500 {
            for _ in 0..3 {
                rs.push_cell(|text| {
                    text.push_str(&cell);
                    true
                })
                .unwrap();
            }
        }
        let mut out = LargestWrite {
            largest: 0,
            total: 0,
        };
        export(&rs, None, None, Format::Csv, "[t]", &mut out).unwrap();
        assert_eq!(
            out.total,
            "a,b,c\r\n".len() + 500 * (3 * cell.len() + 2 + 2)
        );
        assert_eq!(out.largest, cell.len());
    }

    // the writer belongs to the caller: a write that fails halfway must come back as an error,
    // not as a silently truncated file.
    #[test]
    fn export_reports_a_writer_that_fails_halfway() {
        struct DiskFull {
            room: usize,
        }
        impl Write for DiskFull {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                let taken = buf.len().min(self.room);
                self.room -= taken;
                if taken == 0 {
                    return Err(io::Error::other("disk full"));
                }
                Ok(taken)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let rs = result_set(&["a"], &[&[Some("1")], &[Some("2")]]);
        let mut out = DiskFull { room: 3 };
        let error = export(&rs, None, None, Format::Csv, "[t]", &mut out).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Other);
    }

    fn typed_set(rows: &[&[Option<&str>]]) -> ResultSet {
        let types = [
            ("id", "int"),
            ("price", "decimal"),
            ("flag", "bit"),
            ("blob", "varbinary"),
            ("name", "nvarchar"),
        ];
        let columns = types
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

    fn exported_with(rs: &ResultSet, format: Format, options: &ExportOptions) -> Vec<u8> {
        let mut out = Vec::new();
        export_with(rs, None, None, format, "[dbo].[t]", options, &mut out).unwrap();
        out
    }

    // a NULL token tells NULL from an empty string in a spreadsheet; it is quoted like any field, and
    // an empty cell stays empty, in both CSV and TSV.
    #[test]
    fn null_token_replaces_null_but_not_the_empty_string() {
        let rs = result_set(&["a", "b"], &[&[None, Some("")], &[Some("x"), None]]);
        let options = ExportOptions {
            null_token: "\\N".to_owned(),
            ..ExportOptions::default()
        };
        let csv = exported_with(&rs, Format::Csv, &options);
        assert_eq!(csv, b"a,b\r\n\\N,\r\nx,\\N\r\n");
        let tsv = exported_with(&rs, Format::Tsv, &options);
        assert_eq!(tsv, b"a\tb\n\\N\t\nx\t\\N\n");
        let comma = ExportOptions {
            null_token: "n,a".to_owned(),
            ..ExportOptions::default()
        };
        assert_eq!(
            exported_with(&rs, Format::Csv, &comma),
            b"a,b\r\n\"n,a\",\r\nx,\"n,a\"\r\n"
        );
    }

    // without the BOM Excel reads UTF-8 as ANSI and mangles é and ✓: the three bytes come first in
    // CSV and TSV, once, before the header, and never in JSON where they would be invalid.
    #[test]
    fn bom_leads_csv_and_tsv_only() {
        let rs = result_set(&["é"], &[&[Some("✓")]]);
        let options = ExportOptions {
            bom: true,
            ..ExportOptions::default()
        };
        assert!(exported_with(&rs, Format::Csv, &options).starts_with(b"\xEF\xBB\xBF\xC3\xA9\r\n"));
        assert!(exported_with(&rs, Format::Tsv, &options).starts_with(b"\xEF\xBB\xBF\xC3\xA9\n"));
        assert_eq!(exported_with(&rs, Format::Json, &options)[0], b'[');
        assert!(!exported_with(&rs, Format::Csv, &ExportOptions::default()).starts_with(b"\xEF"));
    }

    // a text cell starting = + - @ is run as a formula by Excel (=HYPERLINK, =cmd|…): it gets a ' prefix,
    // inside the quotes when the field needs them; a number in a numeric column (-5) is data and stays.
    #[test]
    fn formula_guard_prefixes_formula_cells_but_not_numbers() {
        let rs = typed_set(&[&[
            Some("-5"),
            Some("+1.5"),
            Some("1"),
            Some("0x"),
            Some("=1+1,\"x\""),
        ]]);
        let options = ExportOptions {
            formula_guard: true,
            ..ExportOptions::default()
        };
        assert_eq!(
            exported_with(&rs, Format::Csv, &options),
            b"id,price,flag,blob,name\r\n-5,+1.5,1,0x,\"'=1+1,\"\"x\"\"\"\r\n"
        );
        let text = result_set(&["a"], &[&[Some("@SUM(1)")], &[Some("-x")], &[Some("ok-")]]);
        assert_eq!(
            exported_with(&text, Format::Tsv, &options),
            b"a\n'@SUM(1)\n'-x\nok-\n"
        );
        assert_eq!(
            exported_with(&text, Format::Csv, &ExportOptions::default()),
            b"a\r\n@SUM(1)\r\n-x\r\nok-\r\n"
        );
    }

    // typed JSON: numbers and bits stop being strings, but only when the text is a valid JSON number
    // (007 and +1 stay strings), binary stays its 0x… text, and NULL is still null.
    #[test]
    fn typed_json_writes_numbers_and_bits_bare() {
        let rs = typed_set(&[
            &[
                Some("42"),
                Some("12.50"),
                Some("1"),
                Some("0x0ABC"),
                Some("x"),
            ],
            &[Some("007"), Some("+1"), Some("0"), None, None],
        ]);
        let typed = ExportOptions {
            typed: true,
            ..ExportOptions::default()
        };
        assert_eq!(
            String::from_utf8(exported_with(&rs, Format::Json, &typed)).unwrap(),
            r#"[{"id":42,"price":12.50,"flag":true,"blob":"0x0ABC","name":"x"},{"id":"007","price":"+1","flag":false,"blob":null,"name":null}]"#
        );
        assert!(
            String::from_utf8(exported_with(&rs, Format::Json, &ExportOptions::default()))
                .unwrap()
                .starts_with(r#"[{"id":"42","price":"12.50","flag":"1""#)
        );
    }

    // the plain copy is the only path that dresses a cell up: a TSV file, CSV, JSON and INSERT write
    // the canonical text, so the same rows export exactly as they do with the default formats.
    #[test]
    fn copy_tsv_shows_the_chosen_formats_and_every_file_keeps_the_canonical_text() {
        let types = [
            ("n", "int"),
            ("amount", "decimal"),
            ("day", "date"),
            ("at", "datetime2"),
            ("text", "nvarchar"),
        ];
        let columns = types
            .iter()
            .map(|&(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .collect();
        let mut rs = ResultSet::new(columns);
        for value in [
            "1234567",
            "1234.5",
            "2026-11-16",
            "2026-11-16 14:03:07.1234567",
            "1234.5",
        ] {
            rs.push_cell(|text| {
                text.push_str(value);
                true
            })
            .unwrap();
        }
        let european = CellFormat {
            numbers: NumberFormat::Dot,
            dates: DateFormat::DayMonthYear,
            null: NullDisplay::Symbol,
        };

        let mut copied = Vec::new();
        copy_tsv(&rs, None, None, european, &mut copied).unwrap();
        assert_eq!(
            String::from_utf8(copied).unwrap(),
            "n\tamount\tday\tat\ttext\n\
             1.234.567\t1.234,5\t16/11/2026\t16/11/2026 14:03:07.1234567\t1234.5\n"
        );

        for format in [Format::Tsv, Format::Csv, Format::Json, Format::Insert] {
            let text = exported(&rs, None, None, format);
            assert!(
                text.contains("1234567")
                    && text.contains("2026-11-16")
                    && !text.contains("1.234.567"),
                "{} writes the canonical text: {text}",
                format.label()
            );
        }
    }

    // a negative number in a numeric column is data: the plain copy puts the sign outside the
    // grouping and leaves the apostrophe a spreadsheet needs in front of a text cell that reads as a
    // formula where it is asked for — a number that gets one no longer reads as a number.
    #[test]
    fn the_plain_copy_groups_a_negative_number_and_never_guards_a_number() {
        let columns = [("n", "int"), ("text", "nvarchar")]
            .iter()
            .map(|&(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .collect();
        let mut rs = ResultSet::new(columns);
        for value in ["-1234", "-1234"] {
            rs.push_cell(|text| {
                text.push_str(value);
                true
            })
            .unwrap();
        }
        let mut copied = Vec::new();
        copy_tsv(
            &rs,
            None,
            None,
            CellFormat {
                numbers: NumberFormat::Dot,
                ..CellFormat::default()
            },
            &mut copied,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(copied).unwrap(),
            "n\ttext\n-1.234\t-1234\n",
            "a number column groups, a text column keeps what the server sent"
        );
    }

    // typed INSERT: numbers, bits and 0x… binary are bare literals, text stays N'…', and a value that
    // only looks numeric in a text column, or a non-hex "binary", stays quoted instead of breaking the script.
    #[test]
    fn typed_insert_writes_numbers_and_binary_bare() {
        let rs = typed_set(&[
            &[
                Some("42"),
                Some("12.50"),
                Some("1"),
                Some("0x0ABC"),
                Some("7"),
            ],
            &[Some("NaN"), Some("-3"), Some("0"), Some("0xZZ"), None],
        ]);
        let typed = ExportOptions {
            typed: true,
            ..ExportOptions::default()
        };
        let want = "INSERT INTO [dbo].[t] ([id], [price], [flag], [blob], [name]) VALUES ";
        assert_eq!(
            String::from_utf8(exported_with(&rs, Format::Insert, &typed)).unwrap(),
            format!("{want}(42, 12.50, 1, 0x0ABC, N'7');\n{want}(N'NaN', -3, 0, N'0xZZ', NULL);\n")
        );
    }
}
