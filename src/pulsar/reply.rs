//! Pulsar answers as result sets: the tables a broker's JSON becomes in the grid.

use serde_json::Value;

use crate::model::json::{JsonKind, flatten, meta, push_cell};
use crate::model::result::ResultSet;

/// The JSON answer of a broker request as result sets: one row per object of a top-level array with
/// one column per field, a list of names as one `value` column, an object as `path`,`value` leaves,
/// a bare value as one cell.
pub fn shape(body: &Value) -> Vec<ResultSet> {
    match body {
        Value::Null => Vec::new(),
        Value::Array(items) if items.iter().any(Value::is_object) => vec![object_rows(items)],
        Value::Array(items) => vec![value_rows(items)],
        Value::Object(_) => vec![leaf_set(body)],
        other => vec![one_cell(other)],
    }
}

/// One row per object of a top-level array, one column per field the objects carry; an item
/// without a column's field gets an empty cell.
fn object_rows(items: &[Value]) -> ResultSet {
    let mut names: Vec<String> = Vec::new();
    let mut kinds: Vec<JsonKind> = Vec::new();
    for item in items {
        for (name, value) in item.as_object().into_iter().flatten() {
            match names.iter().position(|known| known == name) {
                Some(index) => kinds[index] = kinds[index].merged(JsonKind::of(value)),
                None => {
                    names.push(name.clone());
                    kinds.push(JsonKind::of(value));
                }
            }
        }
    }
    let mut set = ResultSet::new(
        names
            .iter()
            .zip(&kinds)
            .map(|(name, kind)| meta(name, kind.type_name()))
            .collect(),
    );
    for item in items {
        for name in &names {
            push_cell(&mut set, item.get(name));
        }
    }
    set
}

/// One row per item of a top-level array of names or numbers, in the single column `value`.
fn value_rows(items: &[Value]) -> ResultSet {
    let kind = items.iter().fold(JsonKind::Empty, |kind, item| {
        kind.merged(JsonKind::of(item))
    });
    let mut set = ResultSet::new(vec![meta("value", kind.type_name())]);
    for item in items {
        push_cell(&mut set, Some(item));
    }
    set
}

/// The `path`,`value` leaves of a JSON object: every leaf by its dotted path, objects walked into.
fn leaf_set(value: &Value) -> ResultSet {
    let mut leaves: Vec<(String, &Value)> = Vec::new();
    flatten("", value, &mut leaves);
    let kind = leaves.iter().fold(JsonKind::Empty, |kind, (_, leaf)| {
        kind.merged(JsonKind::of(leaf))
    });
    let mut set = ResultSet::new(vec![
        meta("path", "keyword"),
        meta("value", kind.type_name()),
    ]);
    for (path, leaf) in &leaves {
        let _ = set.push_cell(|out| {
            out.push_str(path);
            true
        });
        push_cell(&mut set, Some(leaf));
    }
    set
}

/// A bare JSON value: the one cell the grid shows for it.
fn one_cell(value: &Value) -> ResultSet {
    let mut set = ResultSet::new(vec![meta("value", JsonKind::of(value).type_name())]);
    push_cell(&mut set, Some(value));
    set
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// One set as the grid would read it: its column names and its rows of cells.
    type Cells = (Vec<String>, Vec<Vec<Option<String>>>);

    /// The cells of every set, as the grid would read them.
    fn cells(sets: &[ResultSet]) -> Vec<Cells> {
        sets.iter()
            .map(|set| {
                (
                    set.columns()
                        .iter()
                        .map(|column| column.name.clone())
                        .collect(),
                    (0..set.row_count())
                        .map(|row| {
                            (0..set.columns().len())
                                .map(|column| set.cell(row, column).map(str::to_owned))
                                .collect()
                        })
                        .collect(),
                )
            })
            .collect()
    }

    // A tenant list is an array of strings: shaped as objects it would come out as no rows at all,
    // and the tree's root would look empty on a broker that has tenants.
    #[test]
    fn a_list_of_names_gets_one_row_per_name() {
        assert_eq!(
            cells(&shape(&json!(["public", "acerta"]))),
            vec![(
                vec!["value".to_owned()],
                vec![
                    vec![Some("public".to_owned())],
                    vec![Some("acerta".to_owned())]
                ],
            )]
        );
    }

    // Topics come back as objects that do not all carry the same fields: a column set from the
    // first object alone drops the later fields, and a row that skips a field shifts its cells left.
    #[test]
    fn objects_of_different_shape_keep_one_column_per_field() {
        let sets = shape(&json!([
            {"name": "a", "partitions": 3},
            {"name": "b"}
        ]));
        let (names, rows) = cells(&sets).remove(0);
        assert_eq!(names, ["name", "partitions"]);
        assert_eq!(
            rows,
            vec![
                vec![Some("a".to_owned()), Some("3".to_owned())],
                vec![Some("b".to_owned()), None]
            ]
        );
        assert_eq!(
            sets[0].columns()[1].type_name,
            "long",
            "a count sorts as a number"
        );
    }

    // A stats answer is a tree of objects: shown as one JSON blob per top-level key it is unreadable,
    // shown without its nesting the two `messageRate` values of the answer collide.
    #[test]
    fn an_object_shows_its_leaves_by_path() {
        let sets = shape(&json!({
            "msgRateIn": 1.5,
            "subscriptionBacklog": {"ce": 7},
            "publishers": []
        }));
        let (names, rows) = cells(&sets).remove(0);
        assert_eq!(names, ["path", "value"]);
        assert_eq!(
            rows,
            vec![
                vec![Some("msgRateIn".to_owned()), Some("1.5".to_owned())],
                vec![Some("publishers".to_owned()), Some("[]".to_owned())],
                vec![
                    Some("subscriptionBacklog.ce".to_owned()),
                    Some("7".to_owned())
                ],
            ]
        );
    }
}
