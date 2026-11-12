//! The search profile: `"profile": true` added to `_search` requests, and the profile section of a
//! response as a tree per shard with time and percent.

use serde_json::{Map, Value};

use crate::es::console::{EsRequest, Method, parse_console};
use crate::model::result::{ColumnMeta, ResultSet};

/// The text shown instead of a tree when the response has no profile section.
const NO_PROFILE: &str =
    "No profile in the response: the request was not a search with \"profile\": true.";

/// `script` with `"profile": true` set in the body of every `_search` request; the text of a script
/// that does not parse, and of a request whose body is not a JSON object, stays as it is.
pub(crate) fn with_profile(script: &str) -> String {
    let Ok(requests) = parse_console(script) else {
        return script.to_owned();
    };
    let mut out = String::with_capacity(script.len() + 32);
    for req in &requests {
        out.push_str(method_name(req.method));
        out.push(' ');
        out.push_str(&req.path);
        out.push('\n');
        if let Some(body) = profiled(req) {
            out.push_str(&body);
            out.push('\n');
        }
    }
    out
}

/// The body of `req` with profiling on: the body as written unless `req` is a search with a JSON
/// object (or no) body.
fn profiled(req: &EsRequest) -> Option<String> {
    if !is_search(&req.path) {
        return req.body.clone();
    }
    let mut fields = match req.body.as_deref() {
        None => Map::new(),
        Some(text) => match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(fields)) => fields,
            _ => return req.body.clone(),
        },
    };
    fields.insert("profile".to_owned(), Value::Bool(true));
    Some(Value::Object(fields).to_string())
}

/// Whether `req` is a search that asks for its profile in its body.
pub(crate) fn asks_profile(req: &EsRequest) -> bool {
    is_search(&req.path)
        && req
            .body
            .as_deref()
            .and_then(|body| serde_json::from_str::<Value>(body).ok())
            .is_some_and(|body| body.get("profile") == Some(&Value::Bool(true)))
}

/// Whether `path` addresses `_search`, ignoring the query string.
fn is_search(path: &str) -> bool {
    path.split('?')
        .next()
        .unwrap_or_default()
        .trim_end_matches('/')
        .ends_with("/_search")
}

/// The console word of a method.
fn method_name(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Head => "HEAD",
        Method::Post => "POST",
        Method::Put => "PUT",
        Method::Delete => "DELETE",
        Method::Patch => "PATCH",
    }
}

/// The profile section of a search response as one row per query node: shard, the node's type
/// indented by its depth, its description, its time in ms and its share of the shard's root nodes.
/// A response without that section gives the one-row `message` set.
pub(crate) fn profile_set(body: &Value) -> ResultSet {
    let Some(shards) = body
        .pointer("/profile/shards")
        .and_then(Value::as_array)
        .filter(|shards| !shards.is_empty())
    else {
        return message_set();
    };
    let mut set = ResultSet::new(vec![
        column("shard", "keyword"),
        column("query", "keyword"),
        column("description", "keyword"),
        column("time_ms", "double"),
        column("percent", "double"),
    ]);
    for shard in shards {
        let id = shard.get("id").and_then(Value::as_str).unwrap_or_default();
        let roots = shard
            .get("searches")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|search| search.get("query").and_then(Value::as_array))
            .flatten()
            .collect::<Vec<_>>();
        let total: u64 = roots.iter().map(|node| nanos(node)).sum();
        for root in roots {
            push_node(&mut set, id, root, 0, total);
        }
    }
    set
}

/// The one-row `message` set that says the response has no profile.
fn message_set() -> ResultSet {
    let mut set = ResultSet::new(vec![column("message", "keyword")]);
    let _ = set.push_cell(|out| {
        out.push_str(NO_PROFILE);
        true
    });
    set
}

/// Appends the row of `node` and then those of its children, one level deeper.
fn push_node(set: &mut ResultSet, shard: &str, node: &Value, depth: usize, total: u64) {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or_default();
    let description = node
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let time = nanos(node);
    let percent = if total == 0 {
        0.0
    } else {
        time as f64 * 100.0 / total as f64
    };
    for text in [
        shard.to_owned(),
        format!("{}{kind}", "  ".repeat(depth)),
        description.to_owned(),
        format!("{:.3}", time as f64 / 1_000_000.0),
        format!("{percent:.1}"),
    ] {
        let _ = set.push_cell(|out| {
            out.push_str(&text);
            true
        });
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        push_node(set, shard, child, depth + 1, total);
    }
}

/// The `time_in_nanos` of a profile node; 0 when it has none.
fn nanos(node: &Value) -> u64 {
    node.get("time_in_nanos")
        .and_then(Value::as_u64)
        .unwrap_or_default()
}

/// A column of the profile set.
fn column(name: &str, type_name: &str) -> ColumnMeta {
    ColumnMeta {
        name: name.to_owned(),
        type_name: type_name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A search response the way Elasticsearch 8 profiles `bool` with a `must` and a `filter` clause.
    fn bool_profile() -> Value {
        json!({"hits": {"hits": []}, "profile": {"shards": [{
            "id": "[n1][orders][0]",
            "searches": [{"query": [{
                "type": "BooleanQuery",
                "description": "+status:paid #region:eu",
                "time_in_nanos": 4_000_000,
                "children": [
                    {"type": "TermQuery", "description": "status:paid", "time_in_nanos": 1_000_000},
                    {"type": "TermQuery", "description": "region:eu", "time_in_nanos": 3_000_000}
                ]
            }]}]
        }]}})
    }

    // Acceptance: a bool query with two clauses shows the root and both clauses, each with its time and
    // its share of the shard's total; a flat list would lose which clause belongs to which parent.
    #[test]
    fn a_bool_query_shows_both_clauses_with_time_and_percent() {
        let set = profile_set(&bool_profile());
        assert_eq!(set.row_count(), 3);
        assert_eq!(set.cell(0, 1), Some("BooleanQuery"));
        assert_eq!(set.cell(0, 3), Some("4.000"));
        assert_eq!(set.cell(0, 4), Some("100.0"));
        assert_eq!(set.cell(1, 1), Some("  TermQuery"));
        assert_eq!(set.cell(1, 2), Some("status:paid"));
        assert_eq!(set.cell(1, 3), Some("1.000"));
        assert_eq!(set.cell(1, 4), Some("25.0"));
        assert_eq!(set.cell(2, 2), Some("region:eu"));
        assert_eq!(set.cell(2, 4), Some("75.0"));
        assert_eq!(set.cell(2, 0), Some("[n1][orders][0]"));
    }

    // Acceptance: a response without a profile section gives a message, not an empty grid; so does an
    // empty shard list.
    #[test]
    fn a_response_without_a_profile_section_is_a_message() {
        for body in [
            json!({"hits": {"hits": []}}),
            json!({"profile": {"shards": []}}),
        ] {
            let set = profile_set(&body);
            assert_eq!(set.columns()[0].name, "message");
            assert_eq!(set.cell(0, 0), Some(NO_PROFILE));
        }
    }

    // Percent is of the shard's own roots over all its searches, not of one root or of all shards; a shard
    // with no time gives 0.0, not NaN; depth keeps indenting below the first child level.
    #[test]
    fn percent_is_per_shard_and_depth_indents() {
        let node =
            |nanos| json!({"type": "TermQuery", "description": "a:b", "time_in_nanos": nanos});
        let deep = json!({"type": "A", "time_in_nanos": 4_000, "children": [
            {"type": "B", "time_in_nanos": 1, "children": [{"type": "C", "time_in_nanos": 1}]}
        ]});
        let body = json!({"profile": {"shards": [
            {"id": "s0", "searches": [{"query": [node(1_000)]}, {"query": [node(3_000)]}]},
            {"id": "s1", "searches": [{"query": [node(9_000)]}]},
            {"id": "s2", "searches": [{"query": [node(0)]}]},
            {"id": "s3", "searches": [{"query": [deep]}]}
        ]}});
        let set = profile_set(&body);
        assert_eq!(set.cell(0, 4), Some("25.0"));
        assert_eq!(set.cell(1, 4), Some("75.0"));
        assert_eq!(set.cell(2, 4), Some("100.0"));
        assert_eq!(set.cell(3, 4), Some("0.0"));
        assert_eq!(set.cell(6, 1), Some("    C"));
    }

    // Only `"profile": true` on a search asks for the tree: false, a string or a non-search path would
    // add an unwanted message set to a normal search.
    #[test]
    fn only_true_on_a_search_asks_for_the_profile() {
        let req = |path: &str, body: &str| EsRequest {
            method: Method::Post,
            path: path.to_owned(),
            body: Some(body.to_owned()),
        };
        assert!(asks_profile(&req("/a/_search", "{\"profile\":true}")));
        assert!(!asks_profile(&req("/a/_search", "{\"profile\":false}")));
        assert!(!asks_profile(&req("/a/_search", "{\"profile\":\"true\"}")));
        assert!(!asks_profile(&req("/a/_count", "{\"profile\":true}")));
    }

    // A script that does not parse goes out as typed, and an existing `"profile": false` is overridden.
    #[test]
    fn with_profile_keeps_unparsable_text_and_overrides_false() {
        assert_eq!(with_profile("oops\nGET /a"), "oops\nGET /a");
        let sent = parse_console(&with_profile("GET /a/_search\n{\"profile\":false}")).unwrap();
        assert_eq!(sent[0].body.as_deref(), Some("{\"profile\":true}"));
    }

    // The toggle adds the flag to the sent search and leaves other requests and non-object bodies alone:
    // a profile flag in `_bulk` or in a body that is not JSON would fail a request that was fine.
    #[test]
    fn with_profile_sets_the_flag_on_searches_only() {
        let script = "GET /orders/_search\n{\"query\":{\"match_all\":{}}}\nPOST /_bulk\n{\"index\":{}}\nGET /a/_search\n[1]";
        let sent = parse_console(&with_profile(script)).unwrap();
        let body: Value = serde_json::from_str(sent[0].body.as_deref().unwrap()).unwrap();
        assert_eq!(body["profile"], true);
        assert_eq!(body["query"], json!({"match_all": {}}));
        assert_eq!(sent[1].body.as_deref(), Some("{\"index\":{}}"));
        assert_eq!(sent[2].body.as_deref(), Some("[1]"));
        assert!(asks_profile(&sent[0]));
        assert!(!asks_profile(&sent[1]));
    }

    // A search without a body is profiled too, and a query string on the path does not hide `_search`.
    #[test]
    fn a_search_without_body_and_with_query_string_gets_the_flag() {
        let sent = parse_console(&with_profile("GET /orders/_search?size=1")).unwrap();
        assert_eq!(sent[0].path, "/orders/_search?size=1");
        assert_eq!(sent[0].body.as_deref(), Some("{\"profile\":true}"));
    }
}
