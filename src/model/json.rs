//! A server's JSON as the grid reads it: leaves by dotted path, the kind a column's values were,
//! and the cell each value becomes.

use serde_json::Value;

use crate::model::result::{ColumnMeta, ResultSet, unmarked};

/// Every leaf of `value` below `prefix`: objects open a dotted path, arrays and empty objects are leaves.
pub(crate) fn flatten<'a>(prefix: &str, value: &'a Value, out: &mut Vec<(String, &'a Value)>) {
    match value.as_object() {
        Some(fields) if !fields.is_empty() => {
            for (key, child) in fields {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&path, child, out);
            }
        }
        _ => out.push((prefix.to_owned(), value)),
    }
}

/// The JSON values seen in one column, which decide the type name it gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum JsonKind {
    /// No value of this column has been seen, or every value of it was null.
    #[default]
    Empty,
    /// Whole numbers only.
    Integer,
    /// Numbers, at least one of them with a decimal point.
    Float,
    /// Strings, and anything that reaches the grid as JSON text.
    Text,
    /// Booleans only.
    Flag,
    /// Values of more than one kind.
    Mixed,
}

impl JsonKind {
    /// The kind of this column once a value of kind `other` joins it.
    pub(crate) fn merged(self, other: JsonKind) -> JsonKind {
        match (self, other) {
            (JsonKind::Empty, kind) | (kind, JsonKind::Empty) => kind,
            (JsonKind::Integer, JsonKind::Float) | (JsonKind::Float, JsonKind::Integer) => {
                JsonKind::Float
            }
            (kind, other) if kind == other => kind,
            _ => JsonKind::Mixed,
        }
    }

    /// The kind of one JSON value; null has no kind, it only leaves the cell empty.
    pub(crate) fn of(value: &Value) -> JsonKind {
        match value {
            Value::Null => JsonKind::Empty,
            Value::Bool(_) => JsonKind::Flag,
            Value::String(_) => JsonKind::Text,
            number @ Value::Number(_) if number.is_i64() || number.is_u64() => JsonKind::Integer,
            Value::Number(_) => JsonKind::Float,
            _ => JsonKind::Text,
        }
    }

    /// The type name the grid sorts a column of this kind as.
    pub(crate) fn type_name(self) -> &'static str {
        match self {
            JsonKind::Integer => "long",
            JsonKind::Float => "double",
            JsonKind::Flag => "boolean",
            JsonKind::Empty | JsonKind::Text | JsonKind::Mixed => "keyword",
        }
    }
}

/// A column of the grid: its name and the type its values were read as.
pub(crate) fn meta(name: &str, type_name: &str) -> ColumnMeta {
    ColumnMeta {
        name: name.to_owned(),
        type_name: type_name.to_owned(),
    }
}

/// Appends one cell; NULL when the value is not there or is JSON null.
pub(crate) fn push_cell(set: &mut ResultSet, value: Option<&Value>) {
    let _ = set.push_cell(|out| value.is_some_and(|value| write_value(out, value)));
}

/// The text of a JSON value as a cell; false for null, which leaves the cell empty. A cell never
/// carries the grid's own match markers, wherever they came from.
fn write_value(out: &mut String, value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => {
            out.push_str(&unmarked(text));
            true
        }
        other => {
            out.push_str(&unmarked(&other.to_string()));
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // A column that saw a whole number and a decimal sorts as a number, not as text; one that saw a
    // string and a number is text.
    #[test]
    fn a_column_of_two_number_kinds_sorts_as_a_number() {
        let kind = JsonKind::of(&json!(1)).merged(JsonKind::of(&json!(1.5)));
        assert_eq!(kind.type_name(), "double");
        assert_eq!(
            JsonKind::of(&json!(1))
                .merged(JsonKind::of(&json!("1")))
                .type_name(),
            "keyword"
        );
        assert_eq!(
            JsonKind::of(&json!(null)),
            JsonKind::Empty,
            "null adds nothing"
        );
    }

    // An empty object is a leaf, not a path of no leaves: a details view that showed nothing for
    // `{}` cannot tell an empty setting from a missing one.
    #[test]
    fn an_empty_object_is_a_leaf() {
        let answer = json!({"a": {}, "b": {"c": 1}});
        let mut leaves = Vec::new();
        flatten("", &answer, &mut leaves);
        let paths: Vec<&str> = leaves.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["a", "b.c"]);
    }
}
