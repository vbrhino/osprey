//! Redis replies as result sets: the table a command's reply becomes in the grid.

use std::fmt::Write as _;

use redis::Value;

use crate::kv::command::quote_arg;
use crate::model::result::{ColumnMeta, ResultSet};

/// Columns of a flat field/value reply: `HGETALL`, `CONFIG GET`, a map.
const FIELD_VALUE: [(&str, &str); 2] = [("field", ""), ("value", "")];
/// Columns of a reply the command asked for with `WITHSCORES`.
const MEMBER_SCORE: [(&str, &str); 2] = [("member", ""), ("score", "float")];

/// The reply of `args` as a table: scalars one cell `value`; HGETALL/CONFIG GET pairs `field`,`value`;
/// a `WITHSCORES` reply `member`,`score`; XRANGE `id`,`field`,`value`; other arrays `#`,`value`;
/// nested collections as one line of text; nil as a NULL cell. A server error is not shaped here.
pub fn shape(args: &[String], reply: &Value) -> ResultSet {
    match reply {
        Value::ServerError(_) => ResultSet::default(),
        Value::Attribute { data, .. } => shape(args, data),
        Value::Array(items) => array_set(args, items),
        Value::Set(items) => list_set(items),
        Value::Map(pairs) => map_set(args, pairs),
        Value::Push { data, .. } => list_set(data),
        scalar => one_value_row(scalar),
    }
}

/// The command that shows `key` on a tab, from the `TYPE` reply of that key.
pub fn view_command(key: &str, kind: &str) -> String {
    let key = quote_arg(key);
    match kind.to_ascii_lowercase().as_str() {
        "string" => format!("GET {key}"),
        "hash" => format!("HGETALL {key}"),
        "list" => format!("LRANGE {key} 0 999"),
        "set" => format!("SMEMBERS {key}"),
        "zset" => format!("ZRANGE {key} 0 999 WITHSCORES"),
        "stream" => format!("XRANGE {key} - + COUNT 1000"),
        _ => format!("TYPE {key}"),
    }
}

/// One row, one `value` cell; a nil reply leaves that cell NULL.
fn one_value_row(value: &Value) -> ResultSet {
    let mut set = ResultSet::new(columns(&[("value", "")]));
    push_cell(&mut set, Some(value));
    set
}

/// An array reply: pairs for HGETALL/CONFIG GET/WITHSCORES, stream rows for XRANGE, else a list.
fn array_set(args: &[String], items: &[Value]) -> ResultSet {
    if has_arg(args, "WITHSCORES") {
        return pairs_set(MEMBER_SCORE, items);
    }
    if arg_is(args, 0, "HGETALL") || (arg_is(args, 0, "CONFIG") && arg_is(args, 1, "GET")) {
        return pairs_set(FIELD_VALUE, items);
    }
    if arg_is(args, 0, "XRANGE") || arg_is(args, 0, "XREVRANGE") {
        return stream_set(items);
    }
    list_set(items)
}

/// Two-cell rows out of a flat array; a trailing field without a value gets a NULL value.
fn pairs_set(spec: [(&str, &str); 2], items: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&spec));
    for pair in items.chunks(2) {
        push_cell(&mut set, Some(&pair[0]));
        push_cell(&mut set, pair.get(1));
    }
    set
}

/// A map reply is pairs whatever the command was; `WITHSCORES` still decides the column names.
fn map_set(args: &[String], pairs: &[(Value, Value)]) -> ResultSet {
    let spec = if has_arg(args, "WITHSCORES") {
        MEMBER_SCORE
    } else {
        FIELD_VALUE
    };
    let mut set = ResultSet::new(columns(&spec));
    for (key, value) in pairs {
        push_cell(&mut set, Some(key));
        push_cell(&mut set, Some(value));
    }
    set
}

/// A plain list: a 1-based `#` and the value.
fn list_set(items: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&[("#", "int"), ("value", "")]));
    for (index, item) in items.iter().enumerate() {
        let number = index + 1;
        let _ = set.push_cell(|out| {
            let _ = write!(out, "{number}");
            true
        });
        push_cell(&mut set, Some(item));
    }
    set
}

/// XRANGE/XREVRANGE: every entry `[id, [field, value, …]]` gives one row per field.
fn stream_set(entries: &[Value]) -> ResultSet {
    let mut set = ResultSet::new(columns(&[("id", ""), ("field", ""), ("value", "")]));
    for entry in entries {
        let (id, fields) = stream_entry(entry);
        if fields.is_empty() {
            push_cell(&mut set, Some(id));
            push_cell(&mut set, None);
            push_cell(&mut set, None);
        } else {
            for pair in fields.chunks(2) {
                push_cell(&mut set, Some(id));
                push_cell(&mut set, Some(&pair[0]));
                push_cell(&mut set, pair.get(1));
            }
        }
    }
    set
}

/// The id and the flat list of fields of one stream entry.
fn stream_entry(entry: &Value) -> (&Value, &[Value]) {
    match entry {
        Value::Array(parts) if !parts.is_empty() => match &parts[1..] {
            [Value::Array(fields), ..] => (&parts[0], fields),
            fields => (&parts[0], fields),
        },
        other => (other, &[]),
    }
}

/// Appends one cell; NULL when the value is not there or is nil.
fn push_cell(set: &mut ResultSet, value: Option<&Value>) {
    let _ = set.push_cell(|out| value.is_some_and(|value| write_value(out, value)));
}

/// The text of a reply value as a cell; false for nil, which leaves the cell empty.
fn write_value(out: &mut String, value: &Value) -> bool {
    match value {
        Value::Nil => false,
        Value::Okay => {
            out.push_str("OK");
            true
        }
        Value::Int(number) => {
            let _ = write!(out, "{number}");
            true
        }
        Value::Double(number) => {
            let _ = write!(out, "{number}");
            true
        }
        Value::Boolean(flag) => {
            let _ = write!(out, "{}", u8::from(*flag));
            true
        }
        Value::SimpleString(text) | Value::VerbatimString { text, .. } => {
            out.push_str(text);
            true
        }
        Value::BulkString(bytes) | Value::BigNumber(bytes) => {
            write_bytes(out, bytes);
            true
        }
        Value::Array(items) | Value::Set(items) | Value::Push { data: items, .. } => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_nested(out, item);
            }
            out.push(']');
            true
        }
        Value::Map(pairs) => {
            out.push('[');
            for (index, (key, value)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                write_nested(out, key);
                out.push_str(": ");
                write_nested(out, value);
            }
            out.push(']');
            true
        }
        Value::Attribute { data, .. } => write_value(out, data),
        Value::ServerError(error) => {
            out.push_str(&error.to_string());
            true
        }
        // A reply kind this version of the driver does not name yet still reaches the grid as text.
        other => {
            let _ = write!(out, "{other:?}");
            true
        }
    }
}

/// A value inside a line of text: nil has no cell to be NULL in, so it is written out.
fn write_nested(out: &mut String, value: &Value) {
    if !write_value(out, value) {
        out.push_str("(nil)");
    }
}

/// Valid UTF-8 as it is; otherwise every byte that is not printable ASCII as `\xHH`.
fn write_bytes(out: &mut String, bytes: &[u8]) {
    if let Ok(text) = std::str::from_utf8(bytes) {
        out.push_str(text);
        return;
    }
    for byte in bytes {
        if (0x20..0x7f).contains(byte) {
            out.push(*byte as char);
        } else {
            let _ = write!(out, "\\x{byte:02x}");
        }
    }
}

/// Columns from `(name, type_name)` pairs; the type name is what the grid sorts a column as.
fn columns(spec: &[(&str, &str)]) -> Vec<ColumnMeta> {
    spec.iter()
        .map(|(name, type_name)| ColumnMeta {
            name: (*name).to_owned(),
            type_name: (*type_name).to_owned(),
        })
        .collect()
}

/// `args[index]` is `word`, ignoring case.
fn arg_is(args: &[String], index: usize, word: &str) -> bool {
    args.get(index)
        .is_some_and(|arg| arg.eq_ignore_ascii_case(word))
}

/// Any argument after the command and its key is `word`, ignoring case.
fn has_arg(args: &[String], word: &str) -> bool {
    args.iter()
        .skip(2)
        .any(|arg| arg.eq_ignore_ascii_case(word))
}

#[cfg(test)]
mod tests {
    use super::{shape, view_command};
    use crate::kv::command::parse_line;
    use crate::model::result::ResultSet;
    use redis::Value;

    /// The arguments of a command line, as the worker would hand them to `shape`.
    fn args(line: &str) -> Vec<String> {
        parse_line(line).unwrap()
    }

    /// A bulk string, the form Redis sends most values in.
    fn bulk(text: &str) -> Value {
        Value::BulkString(text.as_bytes().to_vec())
    }

    /// Every cell of `set`, row by row; `None` is a NULL cell.
    fn rows(set: &ResultSet) -> Vec<Vec<Option<&str>>> {
        (0..set.row_count())
            .map(|row| {
                (0..set.columns().len())
                    .map(|col| set.cell(row, col))
                    .collect()
            })
            .collect()
    }

    /// Column names of `set`.
    fn names(set: &ResultSet) -> Vec<&str> {
        set.columns().iter().map(|c| c.name.as_str()).collect()
    }

    // A nil reply is one NULL cell, not an empty table: the user sees that the key has no value.
    #[test]
    fn a_nil_reply_is_one_null_cell() {
        let set = shape(&args("GET missing"), &Value::Nil);
        assert_eq!(names(&set), ["value"]);
        assert_eq!(rows(&set), [vec![None]]);
    }

    // Every scalar reply lands in one `value` cell, a bool as 1/0 and OK as the word the server sent.
    #[test]
    fn scalar_replies_fill_one_value_cell() {
        let cases = [
            (bulk("hello"), "hello"),
            (Value::SimpleString("PONG".to_owned()), "PONG"),
            (Value::Okay, "OK"),
            (Value::Int(-7), "-7"),
            (Value::Double(1.5), "1.5"),
            (Value::Boolean(true), "1"),
            (Value::Boolean(false), "0"),
            (
                Value::VerbatimString {
                    format: redis::VerbatimFormat::Markdown,
                    text: "# help".to_owned(),
                },
                "# help",
            ),
            (
                Value::BigNumber(b"12345678901234567890".to_vec()),
                "12345678901234567890",
            ),
        ];
        for (reply, expected) in &cases {
            let set = shape(&args("GET k"), reply);
            assert_eq!(names(&set), ["value"], "{reply:?}");
            assert_eq!(rows(&set), [vec![Some(*expected)]], "{reply:?}");
        }
    }

    // HGETALL comes back flat on RESP2 and as a map on RESP3; both read as the same field/value rows.
    #[test]
    fn hgetall_reads_as_fields_and_values() {
        let flat = Value::Array(vec![bulk("a"), bulk("1"), bulk("b"), bulk("2")]);
        let map = Value::Map(vec![(bulk("a"), bulk("1")), (bulk("b"), bulk("2"))]);
        for reply in [&flat, &map] {
            let set = shape(&args("HGETALL h"), reply);
            assert_eq!(names(&set), ["field", "value"], "{reply:?}");
            assert_eq!(
                rows(&set),
                [vec![Some("a"), Some("1")], vec![Some("b"), Some("2")]],
                "{reply:?}"
            );
        }
    }

    // CONFIG GET is a two-word command whose reply is a flat pair array as well.
    #[test]
    fn config_get_reads_as_fields_and_values() {
        let reply = Value::Array(vec![bulk("maxmemory"), bulk("0")]);
        let set = shape(&args("CONFIG GET maxmemory"), &reply);
        assert_eq!(names(&set), ["field", "value"]);
        assert_eq!(rows(&set), [vec![Some("maxmemory"), Some("0")]]);
    }

    // `WITHSCORES` is what makes a reply member/score, whatever case the argument is typed in.
    #[test]
    fn a_withscores_argument_reads_as_members_and_scores() {
        let reply = Value::Array(vec![bulk("one"), Value::Double(1.5)]);
        let set = shape(&args("ZRANGE z 0 10 withscores"), &reply);
        assert_eq!(names(&set), ["member", "score"]);
        assert_eq!(rows(&set), [vec![Some("one"), Some("1.5")]]);
    }

    // A key that happens to be named WITHSCORES must not relay a plain list into member/score columns.
    #[test]
    fn a_key_named_withscores_keeps_a_list_a_list() {
        let reply = Value::Array(vec![bulk("a"), bulk("b")]);
        let set = shape(&args("LRANGE WITHSCORES 0 10"), &reply);
        assert_eq!(names(&set), ["#", "value"]);
    }

    // XRANGE nests `[id, [field, value, …]]`: every field gets its own row, carrying the id.
    #[test]
    fn xrange_gives_every_field_its_own_row() {
        let reply = Value::Array(vec![
            Value::Array(vec![
                bulk("1-0"),
                Value::Array(vec![bulk("f1"), bulk("v1"), bulk("f2"), bulk("v2")]),
            ]),
            Value::Array(vec![
                bulk("2-0"),
                Value::Array(vec![bulk("f1"), Value::Nil]),
            ]),
        ]);
        let set = shape(&args("XRANGE s - +"), &reply);
        assert_eq!(names(&set), ["id", "field", "value"]);
        assert_eq!(
            rows(&set),
            [
                vec![Some("1-0"), Some("f1"), Some("v1")],
                vec![Some("1-0"), Some("f2"), Some("v2")],
                vec![Some("2-0"), Some("f1"), None],
            ]
        );
    }

    // An odd number of paired values keeps the trailing field with a NULL value instead of dropping it.
    #[test]
    fn a_trailing_field_without_a_value_keeps_its_row() {
        let reply = Value::Array(vec![bulk("a"), bulk("1"), bulk("b")]);
        let set = shape(&args("HGETALL h"), &reply);
        assert_eq!(
            rows(&set),
            [vec![Some("a"), Some("1")], vec![Some("b"), None]]
        );
    }

    // Any other array and a set are a list: the row number starts at 1, not 0.
    #[test]
    fn other_arrays_and_sets_are_numbered_from_one() {
        let set = shape(
            &args("LRANGE l 0 10"),
            &Value::Array(vec![bulk("x"), Value::Int(2)]),
        );
        assert_eq!(names(&set), ["#", "value"]);
        assert_eq!(
            rows(&set),
            [vec![Some("1"), Some("x")], vec![Some("2"), Some("2")]]
        );
        let set = shape(&args("SMEMBERS s"), &Value::Set(vec![bulk("only")]));
        assert_eq!(rows(&set), [vec![Some("1"), Some("only")]]);
    }

    // A nested collection is one line of text in its parent's row, and a nil in it is spelled out.
    #[test]
    fn a_nested_array_becomes_one_line_of_text() {
        let reply = Value::Array(vec![
            Value::Array(vec![bulk("a"), Value::Int(2)]),
            Value::Array(vec![bulk("a"), Value::Nil]),
        ]);
        let set = shape(&args("LRANGE l 0 10"), &reply);
        assert_eq!(
            rows(&set),
            [
                vec![Some("1"), Some("[a, 2]")],
                vec![Some("2"), Some("[a, (nil)]")],
            ]
        );
    }

    // Bytes that are not UTF-8 are shown as escapes, printable ASCII stays readable, and a valid
    // string with non-ASCII characters is shown as it is.
    #[test]
    fn bytes_that_are_not_utf8_show_hex_escapes() {
        let reply = Value::BulkString(vec![0xff, b'a', 0x00, 0xc3, b'(', b'b']);
        let set = shape(&args("GET k"), &reply);
        assert_eq!(rows(&set), [vec![Some("\\xffa\\x00\\xc3(b")]]);

        let set = shape(&args("GET k"), &bulk("café ✓"));
        assert_eq!(rows(&set), [vec![Some("café ✓")]]);
    }

    // A server error is the worker's to report: shaping it would hide it in a table of rows.
    #[test]
    fn an_error_reply_is_not_shaped() {
        let reply = redis::parse_redis_value(b"-ERR wrong number of arguments\r\n").unwrap();
        assert!(matches!(reply, Value::ServerError(_)), "{reply:?}");
        let set = shape(&args("GET"), &reply);
        assert!(set.columns().is_empty());
        assert_eq!(set.row_count(), 0);
    }

    // Every TYPE has its own read; a type this app does not know asks for TYPE instead of a wrong command.
    #[test]
    fn view_command_reads_each_type_its_own_way() {
        let cases = [
            ("string", "GET k"),
            ("hash", "HGETALL k"),
            ("list", "LRANGE k 0 999"),
            ("set", "SMEMBERS k"),
            ("zset", "ZRANGE k 0 999 WITHSCORES"),
            ("stream", "XRANGE k - + COUNT 1000"),
            ("none", "TYPE k"),
            ("unknown", "TYPE k"),
        ];
        for (kind, expected) in &cases {
            assert_eq!(view_command("k", kind), *expected);
        }
    }

    // A key with a space survives view_command as one argument, quoted the way parse_line reads it back.
    #[test]
    fn view_command_quotes_a_key_that_needs_it() {
        assert_eq!(view_command("user:42", "hash"), "HGETALL user:42");
        assert_eq!(view_command("two words", "string"), "GET \"two words\"");
    }
}
