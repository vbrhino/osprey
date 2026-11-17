//! Elasticsearch responses as result sets: the tables a response becomes in the grid.

use std::fmt::Write as _;

use serde_json::{Map, Value};

use crate::es::console::EsRequest;
use crate::es::profile::{asks_profile, profile_set};
use crate::model::json::{JsonKind, flatten, meta, push_cell};
use crate::model::result::{MATCH_START, MATCH_TYPE, ResultSet};

/// The column naming the document a hits row is; the grid draws it weak, last.
pub const ID_COLUMN: &str = "_id";

/// The query clauses that make Elasticsearch score its hits: a search built without one answers with
/// a `_score` that says nothing, so it gets no column.
const SCORING_CLAUSES: [&str; 10] = [
    "match",
    "match_phrase",
    "match_phrase_prefix",
    "match_bool_prefix",
    "multi_match",
    "query_string",
    "simple_query_string",
    "fuzzy",
    "function_score",
    "script_score",
];

/// The request keys whose clauses run in filter context, or answer with something other than scored
/// hits: a clause below one of them never scores, whatever its name.
const UNSCORED_KEYS: [&str; 6] = [
    "filter",
    "must_not",
    "post_filter",
    "aggs",
    "aggregations",
    "highlight",
];

/// The JSON response to `req` as result sets: hits, one set per aggregation, `_cat` arrays,
/// SQL / ES|QL columnar answers, else `path`,`value` leaves.
pub fn shape(req: &EsRequest, body: &Value) -> Vec<ResultSet> {
    let marks = req.body.as_deref().is_some_and(asks_marks);
    let scoring = asks_scoring(req.body.as_deref());
    let mut sets = shape_body(body, marks, scoring);
    if asks_profile(req) {
        sets.push(profile_set(body));
    }
    sets
}

/// Whether a request body names [`MATCH_START`], as the raw char or a `\uXXXX` escape of any hex case.
fn asks_marks(body: &str) -> bool {
    let escape = format!("\\u{:04x}", u32::from(MATCH_START));
    body.contains(MATCH_START) || body.to_ascii_lowercase().contains(&escape)
}

/// Whether the request asks Elasticsearch to score: its `query` names one of [`SCORING_CLAUSES`]
/// outside filter context. A body that is no JSON asks for nothing.
fn asks_scoring(body: Option<&str>) -> bool {
    body.and_then(|body| serde_json::from_str::<Value>(body).ok())
        .is_some_and(|request| request.get("query").is_some_and(scores))
}

/// Whether `value` is a scoring clause, or holds one below it; the clauses of one of
/// [`UNSCORED_KEYS`] are left out of the walk, because they answer with matches that carry no score.
/// A clause body is always an object, which keeps a document field named `match` from reading as one.
fn scores(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.iter().any(|(name, child)| {
            (SCORING_CLAUSES.contains(&name.as_str()) && child.is_object())
                || (!UNSCORED_KEYS.contains(&name.as_str()) && scores(child))
        }),
        Value::Array(items) => items.iter().any(scores),
        _ => false,
    }
}

/// The sets of a JSON response; `marks` when the request asked for highlights tagged with
/// [`MATCH_START`], which gives its hits a `match` column, and `scoring` when it asked Elasticsearch
/// to score, which gives them a `_score` column.
fn shape_body(body: &Value, marks: bool, scoring: bool) -> Vec<ResultSet> {
    match body {
        Value::Object(fields) => object_sets(body, fields, marks, scoring),
        Value::Array(items) if items.iter().any(Value::is_object) => vec![object_rows(items)],
        Value::Null => Vec::new(),
        other => vec![leaf_set(other)],
    }
}

/// The one-row `message` set that stands for the 400 `GET /_cluster/allocation/explain` answers when
/// no shard is unassigned: that is a healthy cluster, not a failed request. None for any other answer.
pub(crate) fn no_unassigned_shards(path: &str, status: u16, body: &str) -> Option<ResultSet> {
    let route = path.split('?').next().unwrap_or_default();
    if status != 400
        || route.trim_end_matches('/') != "/_cluster/allocation/explain"
        || !(body.contains("no unassigned shards")
            || body.contains("unable to find any unassigned shards"))
    {
        return None;
    }
    let mut set = ResultSet::new(vec![meta("message", "keyword")]);
    let _ = set.push_cell(|out| {
        out.push_str("No unassigned shards: nothing to explain.");
        true
    });
    Some(set)
}

/// Sets of a JSON object response: its hits, one per aggregation, a columnar answer, else its leaves.
fn object_sets(
    body: &Value,
    fields: &Map<String, Value>,
    marks: bool,
    scoring: bool,
) -> Vec<ResultSet> {
    let mut sets = Vec::new();
    if let Some(hits) = fields
        .get("hits")
        .and_then(Value::as_object)
        .and_then(|hits| hits.get("hits"))
        .and_then(Value::as_array)
        && (!hits.is_empty() || !fields.contains_key("aggregations"))
    {
        sets.push(hits_set(hits, marks, scoring));
    }
    if let Some(set) = columnar_set(fields) {
        sets.push(set);
    }
    if let Some(aggregations) = fields.get("aggregations").and_then(Value::as_object) {
        sets.extend(aggregations.values().map(aggregation_set));
    }
    if sets.is_empty() {
        sets.push(leaf_set(body));
    }
    sets
}

/// The `match` cell of one hit: `field: fragment` per highlighted field, markers kept, line breaks
/// inside a fragment flattened; a sub-field is left out when its parent field is highlighted too.
/// None when the hit carries no fragment marked with [`MATCH_START`].
fn match_cell(hit: &Value) -> Option<String> {
    let fields = hit.get("highlight")?.as_object()?;
    let mut cell = String::new();
    for (field, fragments) in fields {
        let parent_too = field
            .rsplit_once('.')
            .is_some_and(|(parent, _)| fields.contains_key(parent));
        let joined = fragments
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" … ");
        if parent_too || !joined.contains(MATCH_START) {
            continue;
        }
        if !cell.is_empty() {
            cell.push('\n');
        }
        let _ = write!(cell, "{field}: ");
        cell.extend(joined.chars().map(|ch| match ch {
            '\n' | '\r' | '\t' => ' ',
            other => other,
        }));
    }
    (!cell.is_empty()).then_some(cell)
}

/// Whether `hits` come from more than one index: an alias over one index answers every hit with the
/// index behind it, which is the same for all of them and says nothing as a column.
fn spans_indexes(hits: &[Value]) -> bool {
    let first = hits
        .iter()
        .find_map(|hit| hit.get("_index").and_then(Value::as_str));
    hits.iter()
        .filter_map(|hit| hit.get("_index").and_then(Value::as_str))
        .any(|index| Some(index) != first)
}

/// One row per hit: the `match` column first when the search asked for marked highlights (`marks`),
/// NULL for a hit that matched only where ES makes no fragment (numbers, dates); `_index` only when
/// the hits come from more than one index, `_score` only when the query scores; then every `_source`
/// leaf in first-seen order and [`ID_COLUMN`] last.
fn hits_set(hits: &[Value], marks: bool, scoring: bool) -> ResultSet {
    let mut names: Vec<String> = Vec::new();
    let mut kinds: Vec<JsonKind> = Vec::new();
    let mut leaves: Vec<(String, &Value)> = Vec::new();
    for hit in hits {
        source_leaves(hit, &mut leaves);
        note(&mut names, &mut kinds, &leaves);
    }
    let matches: Vec<Option<String>> = hits.iter().map(match_cell).collect();
    let matched = marks || matches.iter().any(Option::is_some);
    let across = spans_indexes(hits);
    let mut columns = Vec::new();
    if matched {
        columns.push(meta("match", MATCH_TYPE));
    }
    if across {
        columns.push(meta("_index", "keyword"));
    }
    if scoring {
        columns.push(meta("_score", "double"));
    }
    columns.extend(
        names
            .iter()
            .zip(&kinds)
            .map(|(name, kind)| meta(name, kind.type_name())),
    );
    columns.push(meta(ID_COLUMN, "keyword"));

    let mut set = ResultSet::new(columns);
    for (hit, cell) in hits.iter().zip(&matches) {
        source_leaves(hit, &mut leaves);
        if matched {
            let _ = set.push_cell(|out| match cell {
                Some(cell) => {
                    out.push_str(cell);
                    true
                }
                None => false,
            });
        }
        if across {
            push_cell(&mut set, hit.get("_index"));
        }
        if scoring {
            push_cell(&mut set, hit.get("_score"));
        }
        for name in &names {
            push_cell(
                &mut set,
                leaves
                    .iter()
                    .find(|(path, _)| path == name)
                    .map(|(_, v)| *v),
            );
        }
        push_cell(&mut set, hit.get(ID_COLUMN));
    }
    set
}

/// The `_source` of one hit as `(dotted path, value)` pairs; a hit without a source has none.
fn source_leaves<'a>(hit: &'a Value, out: &mut Vec<(String, &'a Value)>) {
    out.clear();
    if let Some(source) = hit.get("_source") {
        flatten("", source, out);
    }
}

/// Records `leaves` as columns in first-seen order and merges their kinds into those columns.
fn note(names: &mut Vec<String>, kinds: &mut Vec<JsonKind>, leaves: &[(String, &Value)]) {
    for (path, value) in leaves {
        record(names, kinds, path, value);
    }
}

/// Adds `name` as a column when it is new and merges the kind of `value` into it.
fn record(names: &mut Vec<String>, kinds: &mut Vec<JsonKind>, name: &str, value: &Value) {
    let kind = JsonKind::of(value);
    match names.iter().position(|known| known == name) {
        Some(index) => kinds[index] = kinds[index].merged(kind),
        None => {
            names.push(name.to_owned());
            kinds.push(kind);
        }
    }
}

/// The table one aggregation becomes: one row per bucket, or one row of the numbers it answers with.
fn aggregation_set(agg: &Value) -> ResultSet {
    let Some(fields) = agg.as_object() else {
        return leaf_set(agg);
    };
    if let Some(buckets) = fields.get("buckets").and_then(Value::as_array) {
        return bucket_set(buckets);
    }
    let numbers: Vec<(&String, &Value)> = fields
        .iter()
        .filter(|(_, value)| value.is_number())
        .collect();
    if numbers.is_empty() {
        return leaf_set(agg);
    }
    let mut set = ResultSet::new(
        numbers
            .iter()
            .map(|(name, value)| meta(name, JsonKind::of(value).type_name()))
            .collect(),
    );
    for (_, value) in &numbers {
        push_cell(&mut set, Some(value));
    }
    set
}

/// One row per bucket: `key` (`key_as_string` when present), `doc_count`, then each sub-aggregation.
fn bucket_set(buckets: &[Value]) -> ResultSet {
    let mut names: Vec<String> = Vec::new();
    let mut kinds: Vec<JsonKind> = Vec::new();
    let mut key = JsonKind::default();
    for bucket in buckets {
        key = key.merged(bucket_key(bucket).map_or(JsonKind::Empty, JsonKind::of));
        for (name, sub) in bucket.as_object().into_iter().flatten() {
            if bucket_field(name) {
                continue;
            }
            if let Some(value) = sub.get("value") {
                record(&mut names, &mut kinds, name, value);
            }
        }
    }
    let mut columns = vec![meta("key", key.type_name()), meta("doc_count", "long")];
    columns.extend(
        names
            .iter()
            .zip(&kinds)
            .map(|(name, kind)| meta(name, kind.type_name())),
    );

    let mut set = ResultSet::new(columns);
    for bucket in buckets {
        push_cell(&mut set, bucket_key(bucket));
        push_cell(&mut set, bucket.get("doc_count"));
        for name in &names {
            let value = bucket
                .get(name)
                .and_then(Value::as_object)
                .and_then(|sub| sub.get("value"));
            push_cell(&mut set, value);
        }
    }
    set
}

/// The key of a bucket: what the server wrote it as text when it did, else the key itself.
fn bucket_key(bucket: &Value) -> Option<&Value> {
    bucket.get("key_as_string").or_else(|| bucket.get("key"))
}

/// A bucket field that is part of the bucket, not one of its aggregations.
fn bucket_field(name: &str) -> bool {
    name == "key" || name == "key_as_string" || name == "doc_count"
}

/// ES SQL (`columns` + `rows`) and ES|QL (`columns` + `values`): those columns, with their types.
fn columnar_set(fields: &Map<String, Value>) -> Option<ResultSet> {
    let columns = fields.get("columns")?.as_array()?;
    let rows = fields.get("rows").or_else(|| fields.get("values"))?;
    let rows = rows.as_array()?;
    let mut set = ResultSet::new(
        columns
            .iter()
            .map(|column| {
                meta(
                    column.get("name").and_then(Value::as_str).unwrap_or(""),
                    column.get("type").and_then(Value::as_str).unwrap_or(""),
                )
            })
            .collect(),
    );
    for row in rows {
        let cells = row.as_array();
        for index in 0..set.columns().len() {
            push_cell(&mut set, cells.and_then(|cells| cells.get(index)));
        }
    }
    Some(set)
}

/// A response nothing else matched: one `path`,`value` row for every leaf of the JSON.
fn leaf_set(value: &Value) -> ResultSet {
    let mut leaves: Vec<(String, &Value)> = Vec::new();
    flatten("", value, &mut leaves);
    let mut kind = JsonKind::default();
    for (_, leaf) in &leaves {
        kind = kind.merged(JsonKind::of(leaf));
    }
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

/// One row per object of a top-level array (other items are skipped), its columns in first-seen order over the objects.
fn object_rows(items: &[Value]) -> ResultSet {
    let mut names: Vec<String> = Vec::new();
    let mut kinds: Vec<JsonKind> = Vec::new();
    for item in items {
        for (name, value) in item.as_object().into_iter().flatten() {
            record(&mut names, &mut kinds, name, value);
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::es::console::Method;
    use crate::model::result::{MatchLine, match_lines};

    fn shaped(body: Value) -> Vec<ResultSet> {
        let req = EsRequest {
            method: Method::Get,
            path: "/orders/_search".to_owned(),
            body: None,
        };
        shape(&req, &body)
    }

    fn names(set: &ResultSet) -> Vec<(&str, &str)> {
        set.columns()
            .iter()
            .map(|c| (c.name.as_str(), c.type_name.as_str()))
            .collect()
    }

    // Columns appear in first-seen order over the hits (keys within one object come sorted), a
    // missing field is NULL, arrays stay JSON text, types follow the values, and the hit's own id
    // comes last.
    #[test]
    fn hits_become_dotted_columns_with_types_and_nulls() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "orders", "_id": "1", "_score": 1.5,
             "_source": {"customer": {"city": "Ghent"}, "qty": 2, "tags": ["a", {"b": 1}], "ok": true}},
            {"_index": "orders", "_id": "2", "_score": null,
             "_source": {"qty": 3.5, "extra": "x", "ok": false}}
        ]}}));
        assert_eq!(sets.len(), 1);
        let set = &sets[0];
        assert_eq!(
            names(set),
            [
                ("customer.city", "keyword"),
                ("ok", "boolean"),
                ("qty", "double"),
                ("tags", "keyword"),
                ("extra", "keyword"),
                ("_id", "keyword"),
            ]
        );
        assert_eq!(set.cell(0, 0), Some("Ghent"));
        assert_eq!(set.cell(0, 3), Some(r#"["a",{"b":1}]"#));
        assert_eq!(set.cell(0, 1), Some("true"));
        assert_eq!(set.cell(1, 0), None, "a field the second hit lacks");
        assert_eq!(set.cell(1, 2), Some("3.5"));
        assert_eq!(set.cell(1, 4), Some("x"));
        assert_eq!(set.cell(0, 5), Some("1"), "the id of the hit, last");
    }

    // An alias over one index answers every hit with the same `_index`: a column repeating it says
    // nothing, as does a page whose hits carry no `_index` at all; hits that really come from two
    // indexes must say which one each came from, even when one of them names neither.
    #[test]
    fn the_index_column_appears_only_when_the_hits_span_indexes() {
        let one = shaped(json!({"hits": {"hits": [
            {"_index": "shop-orders-2026", "_id": "1"},
            {"_index": "shop-orders-2026", "_id": "2"}
        ]}}));
        assert!(
            names(&one[0]).iter().all(|(name, _)| *name != "_index"),
            "{:?}",
            names(&one[0])
        );
        let none = shaped(json!({"hits": {"hits": [{"_id": "1"}, {"_id": "2"}]}}));
        assert!(
            names(&none[0]).iter().all(|(name, _)| *name != "_index"),
            "{:?}",
            names(&none[0])
        );
        let two = shaped(json!({"hits": {"hits": [
            {"_index": "shop-orders-2026", "_id": "1"},
            {"_index": "shop-customers", "_id": "2"}
        ]}}));
        assert_eq!(names(&two[0])[0], ("_index", "keyword"));
        assert_eq!(two[0].cell(1, 0), Some("shop-customers"));
        let half = shaped(json!({"hits": {"hits": [
            {"_index": "shop-orders-2026", "_id": "1"},
            {"_index": "shop-customers", "_id": "2"},
            {"_id": "3"}
        ]}}));
        assert_eq!(names(&half[0])[0], ("_index", "keyword"));
        assert_eq!(half[0].cell(2, 0), None, "the hit that carries no index");
    }

    // With marked highlights, hits from two indexes and a scoring clause at once, the columns come in
    // the order the grid draws them: `match` first, then the meta columns, the document's fields and
    // the id last — an `_id` pushed before the fields shifts every cell one column to the left.
    #[test]
    fn a_search_with_marks_two_indexes_and_a_score_orders_its_columns() {
        let req = EsRequest {
            method: Method::Post,
            path: "/orders/_search".to_owned(),
            body: Some(
                r#"{"query":{"match":{"note":"paid"}},
                    "highlight":{"pre_tags":["\ue000"],"post_tags":["\ue001"]}}"#
                    .to_owned(),
            ),
        };
        let sets = shape(
            &req,
            &json!({"hits": {"hits": [
                {"_index": "a", "_id": "1", "_score": 2.5, "_source": {"note": "paid"},
                 "highlight": {"note": ["\u{E000}paid\u{E001}"]}},
                {"_index": "b", "_id": "2", "_score": 1.5, "_source": {"note": "paid"},
                 "highlight": {"note": ["\u{E000}paid\u{E001}"]}}
            ]}}),
        );
        assert_eq!(
            names(&sets[0]),
            [
                ("match", MATCH_TYPE),
                ("_index", "keyword"),
                ("_score", "double"),
                ("note", "keyword"),
                ("_id", "keyword"),
            ]
        );
        assert_eq!(sets[0].cell(0, 1), Some("a"));
        assert_eq!(sets[0].cell(0, 2), Some("2.5"));
        assert_eq!(sets[0].cell(1, 4), Some("2"), "the id of the second hit");
    }

    // Every clause that scores must give the hits a `_score`, wherever it sits in the query, and one
    // in filter context — the clause a filter chip on a text field becomes — or in an aggregation,
    // and a document field that happens to be named `match`, must not: that column would hold the
    // same number on every row.
    #[test]
    fn the_score_column_follows_the_query_that_scored() {
        let names_of = |body: Option<&str>| -> Vec<String> {
            let req = EsRequest {
                method: Method::Post,
                path: "/orders/_search".to_owned(),
                body: body.map(str::to_owned),
            };
            shape(
                &req,
                &json!({"hits": {"hits": [{"_id": "1", "_score": 2.5}]}}),
            )[0]
            .columns()
            .iter()
            .map(|column| column.name.clone())
            .collect()
        };
        let scores = |body: &str| names_of(Some(body)).iter().any(|name| name == "_score");
        for clause in SCORING_CLAUSES {
            assert!(
                scores(&format!(r#"{{"query":{{"{clause}":{{"f":"paid"}}}}}}"#)),
                "{clause}"
            );
        }
        for body in [
            r#"{"query":{"bool":{"must":[{"match":{"note":"paid"}}]}}}"#,
            r#"{"query":{"bool":{"should":[{"multi_match":{"query":"paid"}}]}}}"#,
            r#"{"query":{"function_score":{"query":{"match":{"note":"paid"}}}}}"#,
        ] {
            assert!(scores(body), "{body}");
        }
        for body in [
            r#"{"query":{"match_all":{}}}"#,
            r#"{"query":{"bool":{"filter":[{"match":{"note":"paid"}}]}}}"#,
            r#"{"query":{"bool":{"must_not":[{"match":{"note":"paid"}}]}}}"#,
            r#"{"query":{"match_all":{}},"aggs":{"m":{"terms":{"field":"match"}}}}"#,
            r#"{"query":{"term":{"match":"paid"}}}"#,
            r#"{"query":{"bool":{"filter":[{"term":{"match":"paid"}}]}}}"#,
            "{ not json",
        ] {
            assert!(!scores(body), "{body}");
        }
        assert!(
            names_of(None).iter().all(|name| name != "_score"),
            "a request without a body"
        );
        assert_eq!(
            names_of(Some(r#"{"query":{"match":{"note":"paid"}}}"#))[0],
            "_score",
            "the score comes before the fields"
        );
    }

    // A hit must keep each highlighted field with its fragment, flattened to one line so a match past
    // the first line of a value still shows, with the markers turned into ranges of what is shown.
    #[test]
    fn highlights_become_a_match_column_with_marked_ranges() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "orders", "_id": "1", "_source": {"note": "x"},
             "highlight": {
                 "note": ["first line\nthen \u{E000}paid\u{E001} in \u{E000}full\u{E001}"],
                 "note.keyword": ["\u{E000}first line\u{E001}"],
                 "ref": ["\u{E000}A\u{E001}-\u{E000}1\u{E001}"]
             }},
            {"_index": "orders", "_id": "2", "_source": {"note": "y"}}
        ]}}));
        let set = &sets[0];
        assert_eq!(names(set)[0], ("match", MATCH_TYPE));
        assert_eq!(set.cell(1, 0), None);
        assert_eq!(set.cell(0, 2), Some("1"), "the hit's own cells follow");
        let lines = match_lines(set.cell(0, 0).unwrap());
        assert_eq!(
            lines,
            [
                MatchLine {
                    field: "note",
                    text: "first line then paid in full".to_owned(),
                    marked: vec![16..20, 24..28],
                },
                MatchLine {
                    field: "ref",
                    text: "A-1".to_owned(),
                    marked: vec![0..1, 2..3],
                },
            ]
        );
    }

    // Private-use characters in business data must not read as markers: a cell outside the match
    // column shows without them.
    #[test]
    fn data_cells_drop_the_match_markers() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "orders", "_id": "1", "_source": {"note": "a\u{E000}b\u{E001}c"}}
        ]}}));
        assert_eq!(sets[0].cell(0, 0), Some("abc"));
    }

    // Strings nested in arrays and objects are data too: they show without the markers.
    #[test]
    fn nested_data_cells_drop_the_match_markers() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "orders", "_id": "1", "_source": {"tags": ["a\u{E000}b"]}}
        ]}}));
        assert_eq!(sets[0].cell(0, 0), Some(r#"["ab"]"#));
    }

    // A request naming the marker as the raw char or a lowercase escape still asks for marks.
    #[test]
    fn marks_are_detected_as_raw_char_and_lowercase_escape() {
        for body in [
            "{\"pre_tags\": [\"\u{E000}\"]}",
            r#"{"pre_tags": ["\ue000"]}"#,
        ] {
            let req = EsRequest {
                method: Method::Get,
                path: "/orders/_search".to_owned(),
                body: Some(body.to_owned()),
            };
            let sets = shape(
                &req,
                &json!({"hits": {"hits": [{"_index": "orders", "_id": "1", "_source": {}}]}}),
            );
            assert_eq!(names(&sets[0])[0], ("match", MATCH_TYPE), "{body}");
        }
    }

    // Highlights a user asked for with their own tags carry no markers: no match column then.
    #[test]
    fn highlights_without_markers_add_no_match_column() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "orders", "_id": "1", "_source": {"note": "x"},
             "highlight": {"note": ["<em>x</em>"]}}
        ]}}));
        assert!(
            names(&sets[0]).iter().all(|(name, _)| *name != "match"),
            "{:?}",
            names(&sets[0])
        );
    }

    // ES makes no fragment for a match on a number or date: a search that asked for marked
    // highlights must still get its match column, NULL for such a hit, not lose the column.
    #[test]
    fn a_search_asking_for_marks_keeps_the_match_column_without_fragments() {
        let req = EsRequest {
            method: Method::Get,
            path: "/orders/_search".to_owned(),
            body: Some(
                r#"{"highlight": {"pre_tags": ["\uE000"], "post_tags": ["\uE001"]}}"#.to_owned(),
            ),
        };
        let sets = shape(
            &req,
            &json!({"hits": {"hits": [
                {"_index": "orders", "_id": "1", "_source": {"total": 2024}}
            ]}}),
        );
        assert_eq!(names(&sets[0])[0], ("match", MATCH_TYPE));
        assert_eq!(sets[0].cell(0, 0), None);
    }

    // Bucket keys prefer key_as_string; sub-aggregation values become columns; the empty hits of size 0 add no set.
    #[test]
    fn buckets_and_metrics_become_sets() {
        let sets = shaped(json!({"hits": {"hits": []}, "aggregations": {
            "by_day": {"buckets": [
                {"key": 1, "key_as_string": "2024-01-01", "doc_count": 4, "total": {"value": 9.5}},
                {"key": 2, "key_as_string": "2024-01-02", "doc_count": 1, "total": {"value": 1.0}}
            ]},
            "stats": {"count": 3, "avg": 2.5, "note": "x"}
        }}));
        assert_eq!(sets.len(), 2);
        assert_eq!(
            names(&sets[0]),
            [
                ("key", "keyword"),
                ("doc_count", "long"),
                ("total", "double")
            ]
        );
        assert_eq!(sets[0].cell(1, 0), Some("2024-01-02"));
        assert_eq!(sets[0].cell(0, 2), Some("9.5"));
        assert_eq!(sets[1].row_count(), 1);
        assert_eq!(names(&sets[1]), [("avg", "double"), ("count", "long")]);
    }

    // ES SQL (`rows`) and ES|QL (`values`) keep the server's column types; short rows are NULL.
    #[test]
    fn columnar_answers_keep_server_types() {
        for rows_key in ["rows", "values"] {
            let sets = shaped(json!({
                "columns": [{"name": "n", "type": "long"}, {"name": "s", "type": "text"}],
                rows_key: [[1, "a"], [2, null]]
            }));
            assert_eq!(sets.len(), 1, "{rows_key}");
            assert_eq!(names(&sets[0]), [("n", "long"), ("s", "text")]);
            assert_eq!(sets[0].cell(1, 0), Some("2"));
            assert_eq!(sets[0].cell(1, 1), None);
        }
    }

    // A `_cat` array has one row per object and a missing key is NULL.
    #[test]
    fn top_level_array_is_one_row_per_object() {
        let sets = shaped(json!([{"index": "a", "docs": "1"}, {"index": "b", "health": "green"}]));
        assert_eq!(sets[0].row_count(), 2);
        assert_eq!(
            names(&sets[0]),
            [
                ("docs", "keyword"),
                ("index", "keyword"),
                ("health", "keyword")
            ]
        );
        assert_eq!(sets[0].cell(1, 0), None);
    }

    // A response without a known shape lists every leaf with its dotted path.
    #[test]
    fn unknown_response_lists_leaves() {
        let sets = shaped(json!({"name": "node", "version": {"number": "8.0"}}));
        assert_eq!(names(&sets[0]), [("path", "keyword"), ("value", "keyword")]);
        assert_eq!(sets[0].row_count(), 2);
        assert_eq!(sets[0].cell(1, 0), Some("version.number"));
        assert_eq!(sets[0].cell(1, 1), Some("8.0"));
    }

    // An all-integer column is `long`, and a column mixing kinds is `keyword`, not `double`.
    #[test]
    fn column_types_follow_all_values() {
        let sets = shaped(json!({"hits": {"hits": [
            {"_index": "i", "_id": "1", "_score": 1.0, "_source": {"n": 1, "m": 1, "b": true}},
            {"_index": "i", "_id": "2", "_score": 1.0, "_source": {"n": 2, "m": "x", "b": 1}},
            {"_index": "i", "_id": "3", "_score": 1.0}
        ]}}));
        assert_eq!(
            names(&sets[0])[..3],
            [("b", "keyword"), ("m", "keyword"), ("n", "long")]
        );
        assert_eq!(sets[0].row_count(), 3);
        assert_eq!(sets[0].cell(2, 2), None);
    }

    // Hits without aggregations stay a (possibly empty) set; with aggregations they come first.
    #[test]
    fn hits_set_is_kept_unless_empty_beside_aggregations() {
        let empty = shaped(json!({"hits": {"hits": []}}));
        assert_eq!(empty.len(), 1);
        assert_eq!(
            empty[0].columns()[0].name,
            "_id",
            "an empty page keeps the column that names a row"
        );
        assert_eq!(empty[0].row_count(), 0);

        let both = shaped(json!({"hits": {"hits": [{"_index": "i", "_id": "1"}]},
            "aggregations": {"a": {"value": 1}}}));
        assert_eq!(both.len(), 2);
        assert_eq!(names(&both[0])[0].0, "_id");
        assert_eq!(names(&both[1]), [("value", "long")]);
    }

    // A numeric bucket key without key_as_string is shown as its number; a bucket lacking a
    // sub-aggregation or doc_count gets NULL; a sub-aggregation without `value` is no column.
    // Aggregation sets follow the (sorted) key order of the response object.
    #[test]
    fn bucket_edge_cases() {
        let sets = shaped(json!({"aggregations": {
            "b_terms": {"buckets": [
                {"key": 7, "doc_count": 2, "avg": {"value": 1.5}, "st": {"min": 1}},
                {"key": 8}
            ]},
            "a_max": {"value": 3}
        }}));
        assert_eq!(names(&sets[0]), [("value", "long")]);
        let terms = &sets[1];
        assert_eq!(
            names(terms),
            [("key", "long"), ("doc_count", "long"), ("avg", "double")]
        );
        assert_eq!(terms.cell(0, 0), Some("7"));
        assert_eq!(terms.cell(1, 1), None);
        assert_eq!(terms.cell(1, 2), None);
    }

    // An aggregation with no buckets array and no number falls back to path/value leaves.
    #[test]
    fn aggregation_without_numbers_lists_leaves() {
        let sets = shaped(json!({"aggregations": {"k": {"buckets": {"x": {"doc_count": 1}}}}}));
        assert_eq!(names(&sets[0]), [("path", "keyword"), ("value", "long")]);
        assert_eq!(sets[0].cell(0, 0), Some("buckets.x.doc_count"));
    }

    // A row shorter than the columns pads with NULL instead of panicking.
    #[test]
    fn short_columnar_row_is_null_padded() {
        let sets = shaped(json!({
            "columns": [{"name": "a"}, {"name": "b"}],
            "rows": [[1], 5]
        }));
        assert_eq!(names(&sets[0]), [("a", ""), ("b", "")]);
        assert_eq!(sets[0].cell(0, 0), Some("1"));
        assert_eq!(sets[0].cell(0, 1), None);
        assert_eq!(sets[0].cell(1, 0), None);
    }

    // Scalars, null, scalar arrays and empty containers do not panic; null has no rows to show.
    #[test]
    fn non_object_bodies_become_leaves() {
        assert!(shaped(Value::Null).is_empty());
        let number = shaped(json!(4.5));
        assert_eq!(
            names(&number[0]),
            [("path", "keyword"), ("value", "double")]
        );
        assert_eq!(number[0].cell(0, 1), Some("4.5"));
        let strings = shaped(json!(["a", "b"]));
        assert_eq!(strings[0].row_count(), 1);
        assert_eq!(strings[0].cell(0, 1), Some(r#"["a","b"]"#));
    }

    // Scalars among the objects of a top-level array are skipped and nested values stay JSON text.
    #[test]
    fn mixed_array_skips_scalars() {
        let sets = shaped(json!([{"a": 1, "o": {"k": [1]}}, "x"]));
        assert_eq!(names(&sets[0]), [("a", "long"), ("o", "keyword")]);
        assert_eq!(sets[0].cell(0, 1), Some(r#"{"k":[1]}"#));
        assert_eq!(sets[0].cell(1, 0), None);
    }

    // A search that asked for its profile gets the profile set after its hits; one that did not gets no
    // extra set, so ordinary searches look as before.
    #[test]
    fn a_profiled_search_adds_the_profile_set_after_the_hits() {
        let req = |body: Option<&str>| EsRequest {
            method: Method::Post,
            path: "/orders/_search".to_owned(),
            body: body.map(str::to_owned),
        };
        let body = json!({
            "hits": {"hits": [{"_id": "1"}]},
            "profile": {"shards": [{"id": "s0", "searches": [{"query": [{
                "type": "BooleanQuery", "description": "a b", "time_in_nanos": 2_000,
                "children": [
                    {"type": "TermQuery", "description": "a", "time_in_nanos": 1_000},
                    {"type": "TermQuery", "description": "b", "time_in_nanos": 1_000}
                ]
            }]}]}]}
        });
        let sets = shape(&req(Some("{\"profile\":true}")), &body);
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[0].columns()[0].name, "_id");
        assert_eq!(sets[1].columns()[3].name, "time_ms");
        assert_eq!(sets[1].row_count(), 3);
        assert_eq!(shape(&req(Some("{}")), &body).len(), 1);
    }

    /// The 400 body a live Elasticsearch 9.5 sends when nothing is unassigned.
    const NO_UNASSIGNED: &str = r#"{"error":{"root_cause":[{"type":"illegal_argument_exception","reason":"There are no unassigned shards in this cluster. Specify an assigned shard in the request body to explain its allocation."}],"type":"illegal_argument_exception","reason":"There are no unassigned shards in this cluster. Specify an assigned shard in the request body to explain its allocation."},"status":400}"#;

    // the 400 for "no unassigned shards" is the answer a healthy cluster gives; as an error it
    // would read as a failed diagnostic. Query string and trailing slash still name the route; any
    // other 400, status or route stays an error.
    #[test]
    fn explain_without_unassigned_shards_is_one_message_row() {
        for path in [
            "/_cluster/allocation/explain",
            "/_cluster/allocation/explain/",
            "/_cluster/allocation/explain?include_disk_info=true",
        ] {
            let set = no_unassigned_shards(path, 400, NO_UNASSIGNED).expect(path);
            assert_eq!(set.row_count(), 1);
            assert_eq!(set.columns()[0].name, "message");
            assert_eq!(
                set.cell(0, 0),
                Some("No unassigned shards: nothing to explain.")
            );
        }
        let other = r#"{"error":{"type":"parse_exception","reason":"bad body"},"status":400}"#;
        assert!(no_unassigned_shards("/_cluster/allocation/explain", 400, other).is_none());
        assert!(no_unassigned_shards("/_search", 400, NO_UNASSIGNED).is_none());
        assert!(no_unassigned_shards("/_cluster/allocation/explain", 200, NO_UNASSIGNED).is_none());
    }
}
