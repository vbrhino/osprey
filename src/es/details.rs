//! The details of one index as result sets: size, settings, mapping fields and aliases.

use serde_json::Value;

use crate::model::result::{ColumnMeta, ResultSet};

/// Shown where the cluster sent no figure.
const UNKNOWN: &str = "n/a";
/// The refresh interval a cluster uses for an index that sets none.
const DEFAULT_REFRESH: &str = "1s (default)";
/// Binary units of a size, smallest first.
const UNITS: [&str; 5] = ["KiB", "MiB", "GiB", "TiB", "PiB"];

/// The answers of `GET /<index>/_settings?flat_settings=true`, `/_mapping`, `/_alias` and
/// `/_cat/indices/<index>?format=json&bytes=b` as three sets: `property`/`value` (documents, store
/// size, shards, replicas, refresh interval), the mapping fields by dotted path with their type,
/// analyzer, `index` and `doc_values`, and the aliases with their filter and routing. A call that
/// failed passes `Value::Null`; its figures read `n/a`. An alias over several indices reads the
/// settings of the first and lists a field once.
pub fn details_sets(
    settings: &Value,
    mapping: &Value,
    aliases: &Value,
    stats: &Value,
) -> Vec<ResultSet> {
    vec![
        summary_set(settings, stats),
        fields_set(mapping),
        aliases_set(aliases),
    ]
}

fn meta(name: &str) -> ColumnMeta {
    ColumnMeta {
        name: name.to_owned(),
        type_name: "keyword".to_owned(),
    }
}

fn set_of(columns: &[&str], rows: &[Vec<String>]) -> ResultSet {
    let mut set = ResultSet::new(columns.iter().map(|name| meta(name)).collect());
    for row in rows {
        for cell in row {
            let _ = set.push_cell(|out| {
                out.push_str(cell);
                true
            });
        }
    }
    set
}

/// A JSON scalar as text, whether the cluster sent it as a string or a number.
fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// `bytes` as `1.5 MiB`; below a KiB the count itself.
fn human_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1} {}", UNITS[unit - 1])
}

fn summary_set(settings: &Value, stats: &Value) -> ResultSet {
    let flat = settings
        .as_object()
        .and_then(|indices| indices.values().next())
        .map(|index| &index["settings"]);
    let setting = |key: &str, default: &str| {
        flat.and_then(|flat| scalar(&flat[key]))
            .unwrap_or_else(|| default.to_owned())
    };
    let row = stats.as_array().and_then(|rows| rows.first());
    let docs = row
        .and_then(|row| scalar(&row["docs.count"]))
        .unwrap_or_else(|| UNKNOWN.to_owned());
    let size = row
        .and_then(|row| scalar(&row["store.size"]))
        .and_then(|bytes| bytes.parse().ok())
        .map_or_else(|| UNKNOWN.to_owned(), human_size);
    let rows = [
        ("Documents", docs),
        ("Store size", size),
        ("Primary shards", setting("index.number_of_shards", UNKNOWN)),
        ("Replicas", setting("index.number_of_replicas", UNKNOWN)),
        (
            "Refresh interval",
            setting("index.refresh_interval", DEFAULT_REFRESH),
        ),
    ]
    .map(|(property, value)| vec![property.to_owned(), value]);
    set_of(&["property", "value"], &rows)
}

fn fields_set(mapping: &Value) -> ResultSet {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for index in mapping.as_object().into_iter().flat_map(|m| m.values()) {
        collect_fields(&index["mappings"]["properties"], "", &mut rows);
    }
    rows.sort_by(|a, b| a[0].cmp(&b[0]));
    rows.dedup_by(|later, first| later[0] == first[0]);
    set_of(&["field", "type", "analyzer", "index", "doc_values"], &rows)
}

/// Every field under `properties` with a mapping type, by dotted path: objects are walked into and
/// multi-fields (`name.keyword`) are rows of their own.
fn collect_fields(properties: &Value, prefix: &str, rows: &mut Vec<Vec<String>>) {
    let Some(fields) = properties.as_object() else {
        return;
    };
    for (name, field) in fields {
        let path = format!("{prefix}{name}");
        if let Some(kind) = field["type"].as_str() {
            let flag = |key: &str, default: bool| {
                scalar(&field[key]).unwrap_or_else(|| default.to_string())
            };
            let doc_values = !matches!(
                kind,
                "text" | "match_only_text" | "annotated_text" | "binary"
            );
            rows.push(vec![
                path.clone(),
                kind.to_owned(),
                scalar(&field["analyzer"]).unwrap_or_default(),
                flag("index", true),
                flag("doc_values", doc_values),
            ]);
        }
        let nested = format!("{path}.");
        collect_fields(&field["properties"], &nested, rows);
        collect_fields(&field["fields"], &nested, rows);
    }
}

fn aliases_set(aliases: &Value) -> ResultSet {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (index, entry) in aliases.as_object().into_iter().flatten() {
        for (alias, body) in entry["aliases"].as_object().into_iter().flatten() {
            let filter = match &body["filter"] {
                Value::Null => String::new(),
                filter => filter.to_string(),
            };
            let routing = scalar(&body["routing"])
                .or_else(|| scalar(&body["index_routing"]))
                .unwrap_or_default();
            rows.push(vec![alias.clone(), index.clone(), filter, routing]);
        }
    }
    rows.sort();
    set_of(&["alias", "index", "filter", "routing"], &rows)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn cells(set: &ResultSet) -> Vec<Vec<String>> {
        (0..set.row_count())
            .map(|row| {
                (0..set.columns().len())
                    .map(|col| set.cell(row, col).unwrap_or("").to_owned())
                    .collect()
            })
            .collect()
    }

    // A multi-field, an object child or the child of a `nested` field shown by its leaf name instead of
    // its dotted path; text claiming doc values it does not have.
    #[test]
    fn nested_and_multi_fields_show_with_dotted_paths() {
        let mapping = json!({"shop-orders": {"mappings": {"properties": {
            "customer": {"properties": {"name": {
                "type": "text", "analyzer": "standard",
                "fields": {"raw": {"type": "keyword"}}
            }}},
            "lines": {"type": "nested", "properties": {"sku": {"type": "keyword"}}},
            "total": {"type": "double", "index": false, "doc_values": false}
        }}}});
        let sets = details_sets(&Value::Null, &mapping, &Value::Null, &Value::Null);
        assert_eq!(
            cells(&sets[1]),
            vec![
                vec!["customer.name", "text", "standard", "true", "false"],
                vec!["customer.name.raw", "keyword", "", "true", "true"],
                vec!["lines", "nested", "", "true", "true"],
                vec!["lines.sku", "keyword", "", "true", "true"],
                vec!["total", "double", "", "false", "false"],
            ]
        );
    }

    // An alias over several indices listing a shared field twice, or out of order.
    #[test]
    fn a_field_of_several_indices_is_listed_once_in_order() {
        let mapping = json!({
            "orders-2": {"mappings": {"properties": {"total": {"type": "double"}, "a": {"type": "keyword"}}}},
            "orders-1": {"mappings": {"properties": {"total": {"type": "double"}}}}
        });
        let sets = details_sets(&Value::Null, &mapping, &Value::Null, &Value::Null);
        let names: Vec<String> = cells(&sets[1])
            .into_iter()
            .map(|row| row[0].clone())
            .collect();
        assert_eq!(names, ["a", "total"]);
    }

    // A store size left as raw bytes, a unit boundary off by one, or an unreadable size shown as a number.
    #[test]
    fn sizes_are_human_readable_and_unknown_figures_read_n_a() {
        let stats = json!([{"docs.count": "42", "store.size": "1572864"}]);
        let sets = details_sets(&Value::Null, &Value::Null, &Value::Null, &stats);
        assert_eq!(
            cells(&sets[0])[..2],
            [["Documents", "42"], ["Store size", "1.5 MiB"]]
        );
        let sizes = [0, 1023, 1024, 1_048_576, u64::MAX].map(human_size);
        assert_eq!(
            sizes,
            ["0 B", "1023 B", "1.0 KiB", "1.0 MiB", "16384.0 PiB"]
        );
        let unreadable = json!([{"store.size": "lots"}]);
        for stats in [Value::Null, unreadable] {
            let sets = details_sets(&Value::Null, &Value::Null, &Value::Null, &stats);
            assert_eq!(cells(&sets[0])[1], ["Store size", "n/a"]);
        }
    }

    // Shards and replicas read from the first index, an explicit refresh interval shown as set and an
    // absent one as the cluster default.
    #[test]
    fn settings_show_shards_replicas_and_the_refresh_interval() {
        let settings = json!({"shop-orders": {"settings": {
            "index.number_of_shards": "3", "index.number_of_replicas": "1"
        }}});
        let sets = details_sets(&settings, &Value::Null, &Value::Null, &Value::Null);
        assert_eq!(
            cells(&sets[0])[2..],
            [
                ["Primary shards", "3"],
                ["Replicas", "1"],
                ["Refresh interval", "1s (default)"]
            ]
        );
        let settings = json!({"shop-orders": {"settings": {"index.refresh_interval": "-1"}}});
        let sets = details_sets(&settings, &Value::Null, &Value::Null, &Value::Null);
        assert_eq!(cells(&sets[0])[4], ["Refresh interval", "-1"]);
    }

    // An alias filter dropped from the table, or an index without aliases failing the set.
    #[test]
    fn aliases_list_their_filter_and_routing() {
        let aliases = json!({"shop-orders": {"aliases": {
            "open-orders": {"filter": {"term": {"status": "open"}}, "index_routing": "1"},
            "orders": {}
        }}});
        let sets = details_sets(&Value::Null, &Value::Null, &aliases, &Value::Null);
        assert_eq!(
            cells(&sets[2]),
            vec![
                vec![
                    "open-orders",
                    "shop-orders",
                    r#"{"term":{"status":"open"}}"#,
                    "1"
                ],
                vec!["orders", "shop-orders", "", ""],
            ]
        );
        let none = details_sets(
            &Value::Null,
            &Value::Null,
            &json!({"i": {"aliases": {}}}),
            &Value::Null,
        );
        assert_eq!(none[2].row_count(), 0);
    }
}
