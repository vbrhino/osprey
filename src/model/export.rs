//! Writing a result set out as CSV, TSV, JSON, Markdown or INSERT.
//!
//! Every writer goes row by row into `out`, so an export costs no memory beyond the writer; in exchange
//! the caller hands a buffered writer (`BufWriter` around a `File`), never a bare file handle.

use std::collections::HashSet;
use std::io::{self, Write};
use std::ops::Range;

use crate::db::catalog::quote_ident;
use crate::model::result::ResultSet;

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

/// Writes display rows `rows` (all when None) of `rs` in `format`, in the order `order` gives
/// (display row `i` is source row `order[i]`); `table` names the target of Insert ("[dbo].[t]").
pub fn export(
    rs: &ResultSet,
    rows: Option<Range<usize>>,
    order: Option<&[u32]>,
    format: Format,
    table: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let rows = source_rows(rs, order, rows);
    match format {
        Format::Csv => write_csv(rs, rows, out),
        Format::Tsv => write_tsv(rs, rows, out),
        Format::Json => write_json(rs, rows, out),
        Format::Markdown => write_markdown(rs, rows, out),
        Format::Insert => write_insert(rs, rows, table, out),
    }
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
    out: &mut dyn Write,
) -> io::Result<()> {
    for (index, column) in rs.columns().iter().enumerate() {
        if index > 0 {
            out.write_all(b",")?;
        }
        csv_field(&column.name, out)?;
    }
    out.write_all(b"\r\n")?;
    for row in rows {
        for col in 0..rs.columns().len() {
            if col > 0 {
                out.write_all(b",")?;
            }
            if let Some(value) = rs.cell(row, col) {
                csv_field(value, out)?;
            }
        }
        out.write_all(b"\r\n")?;
    }
    Ok(())
}

/// One CSV field: quoted when it holds a comma, a quote or a line break, with every `"` doubled.
fn csv_field(value: &str, out: &mut dyn Write) -> io::Result<()> {
    if !value.contains(['"', ',', '\r', '\n']) {
        return out.write_all(value.as_bytes());
    }
    out.write_all(b"\"")?;
    write_replacing(value, out, '"', b"\"\"")?;
    out.write_all(b"\"")
}

/// TSV: header row, then one `\n`-terminated line per row.
fn write_tsv(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    out: &mut dyn Write,
) -> io::Result<()> {
    for (index, column) in rs.columns().iter().enumerate() {
        if index > 0 {
            out.write_all(b"\t")?;
        }
        tsv_field(&column.name, out)?;
    }
    out.write_all(b"\n")?;
    for row in rows {
        for col in 0..rs.columns().len() {
            if col > 0 {
                out.write_all(b"\t")?;
            }
            if let Some(value) = rs.cell(row, col) {
                tsv_field(value, out)?;
            }
        }
        out.write_all(b"\n")?;
    }
    Ok(())
}

/// One TSV field: a tab or line break in the value would move or split the row, so it becomes a space.
fn tsv_field(value: &str, out: &mut dyn Write) -> io::Result<()> {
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

/// JSON: one array of objects, `[` … `]`, a `,` between the objects.
fn write_json(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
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

/// INSERT: one statement per row, `table` as the caller names it, column names quoted.
fn write_insert(
    rs: &ResultSet,
    rows: impl Iterator<Item = usize>,
    table: &str,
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
}
