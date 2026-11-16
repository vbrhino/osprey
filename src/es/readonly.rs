//! The Elasticsearch read-only gate: a request reaches the cluster only when its method and endpoint
//! are on the list of reads.

use crate::engine::event::Refused;
use crate::es::console::{EsRequest, Method};

/// Endpoints that only read with GET, HEAD or POST; an entry ending in `/` takes the part after it,
/// as `_explain/1`.
const READ_ANY: &[&str] = &[
    "_analyze",
    "_count",
    "_explain/",
    "_field_caps",
    "_mget",
    "_msearch",
    "_msearch/template",
    "_mtermvectors",
    "_query",
    "_rank_eval",
    "_render/template",
    "_search",
    "_search/template",
    "_sql",
    "_sql/translate",
    "_terms_enum",
    "_termvectors",
    "_termvectors/",
    "_validate/query",
];

/// Endpoints that only read with GET or HEAD, matched as a whole endpoint.
const READ_BY_GET_OR_HEAD: &[&str] = &["_security/_authenticate"];

/// Endpoint segments that only read with GET or HEAD, whatever follows them.
const READ_FAMILY: &[&str] = &[
    "_alias",
    "_aliases",
    "_cat",
    "_cluster",
    "_component_template",
    "_data_stream",
    "_doc",
    "_health_report",
    "_index_template",
    "_ingest",
    "_license",
    "_mapping",
    "_nodes",
    "_recovery",
    "_remote",
    "_resolve",
    "_segments",
    "_settings",
    "_shard_stores",
    "_snapshot",
    "_source",
    "_stats",
    "_tasks",
    "_template",
    "_xpack",
];

/// Query parameters and `_sql`/`_query` body keys that make the cluster store or refresh something.
const STATE_PARAMETERS: &[&str] = &[
    "refresh",
    "keep_on_completion",
    "keep_alive",
    "wait_for_completion_timeout",
];

/// Ok when `req` only reads; Elasticsearch has no rollback, so anything else is refused.
pub fn check_read_only(req: &EsRequest) -> Result<(), Refused> {
    let (raw_path, query) = match req.path.split_once('?') {
        Some((path, query)) => (path, query),
        None => (req.path.as_str(), ""),
    };
    let Some(decoded) = percent_decode(raw_path) else {
        return Err(refused(
            req.method,
            raw_path,
            "has a path that cannot be decoded",
        ));
    };
    let segments = path_segments(&decoded);
    let path = path_of(&segments);
    if !matches!(req.method, Method::Get | Method::Head | Method::Post) {
        return Err(refused(req.method, &path, "can change data"));
    }
    if segments.contains(&"..") {
        return Err(refused(
            req.method,
            &path,
            "with a .. segment leaves the base URL",
        ));
    }
    if has_parameter(query, "scroll") {
        return Err(refused(
            req.method,
            &path,
            "with scroll keeps a context on the server",
        ));
    }
    if let Some(name) = STATE_PARAMETERS
        .iter()
        .find(|name| has_parameter(query, name))
    {
        return Err(refused(
            req.method,
            &path,
            &format!("with {name} changes or keeps state on the server"),
        ));
    }
    let index_end = usize::from(segments.first() == Some(&"_all"));
    let Some(at) = segments[index_end..]
        .iter()
        .position(|segment| segment.starts_with('_'))
        .map(|offset| offset + index_end)
    else {
        return match req.method {
            Method::Get | Method::Head => Ok(()),
            _ => Err(refused(req.method, &path, "is read with GET or HEAD")),
        };
    };
    let endpoint = segments[at..].join("/");
    if matches!(endpoint.as_str(), "_sql" | "_query") {
        check_body(req, &path, &endpoint)?;
    }
    if READ_ANY.iter().any(|entry| covers(&endpoint, entry)) {
        return Ok(());
    }
    let reads_with_get_or_head = READ_BY_GET_OR_HEAD
        .iter()
        .any(|entry| covers(&endpoint, entry))
        || READ_FAMILY.contains(&segments[at]);
    if reads_with_get_or_head {
        return match req.method {
            Method::Get | Method::Head => Ok(()),
            _ => Err(refused(req.method, &path, "is read with GET or HEAD")),
        };
    }
    Err(refused(req.method, &path, "is not on the read-only list"))
}

/// A refusal naming the method and the endpoint it judged.
fn refused(method: Method, path: &str, why: &str) -> Refused {
    Refused(format!("{} {path} {why}", method_name(method)))
}

/// The method as a request line writes it.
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

/// Whether `endpoint` is `entry`: an entry ending in `/` also takes what follows it.
fn covers(endpoint: &str, entry: &str) -> bool {
    endpoint == entry || (entry.ends_with('/') && endpoint.starts_with(entry))
}

/// The path as the gate judges it: `//` collapsed, a trailing `/` dropped, the root as `/`.
fn path_of(segments: &[&str]) -> String {
    format!("/{}", segments.join("/"))
}

/// The path split into segments, empty ones gone.
fn path_segments(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Whether the query string carries the parameter `wanted`, however its name is encoded.
fn has_parameter(query: &str, wanted: &str) -> bool {
    query.split('&').any(|pair| {
        let name = pair.split('=').next().unwrap_or_default();
        percent_decode(name).is_some_and(|name| name == wanted)
    })
}

/// Ok when the JSON body of a `_sql` or `_query` request names no state-making key and, for `_sql`,
/// no cursor; a body that is not a JSON object cannot be judged and is refused.
fn check_body(req: &EsRequest, path: &str, endpoint: &str) -> Result<(), Refused> {
    let Some(body) = req.body.as_deref().filter(|body| !body.trim().is_empty()) else {
        return Ok(());
    };
    let Ok(serde_json::Value::Object(keys)) = serde_json::from_str::<serde_json::Value>(body)
    else {
        return Err(refused(
            req.method,
            path,
            "has a body that is not a JSON object",
        ));
    };
    let state_key = STATE_PARAMETERS
        .iter()
        .copied()
        .chain((endpoint == "_sql").then_some("cursor"))
        .find(|name| keys.contains_key(*name));
    match state_key {
        Some(name) => Err(refused(
            req.method,
            path,
            &format!("with {name} in the body changes or keeps state on the server"),
        )),
        None => Ok(()),
    }
}

/// `text` with every `%XX` replaced; None when an escape is not hex or the result is not UTF-8.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let high = hex_value(*bytes.get(at + 1)?)?;
            let low = hex_value(*bytes.get(at + 2)?)?;
            decoded.push(high * 16 + low);
            at += 3;
        } else {
            decoded.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// The value of a hex digit.
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::check_read_only;
    use crate::es::console::{EsRequest, Method};

    // Removing an endpoint from READ_ANY refuses a read the user needs, so every entry is named here.
    #[test]
    fn every_endpoint_of_the_get_head_post_list_reads_with_all_three_methods() {
        for endpoint in [
            "_analyze",
            "_count",
            "_explain/1",
            "_field_caps",
            "_mget",
            "_msearch",
            "_msearch/template",
            "_mtermvectors",
            "_query",
            "_rank_eval",
            "_render/template",
            "_search",
            "_search/template",
            "_sql",
            "_sql/translate",
            "_terms_enum",
            "_termvectors",
            "_termvectors/1",
            "_validate/query",
        ] {
            for indices in ["", "/orders", "/orders,customers", "/shop-*"] {
                for method in [Method::Get, Method::Head, Method::Post] {
                    let path = format!("{indices}/{endpoint}");
                    assert!(
                        check_read_only(&request(method, &path)).is_ok(),
                        "{method:?} {path} must be allowed"
                    );
                }
            }
        }
    }

    // Removing an entry from READ_FAMILY or READ_BY_GET_OR_HEAD, or reading the tree with POST,
    // breaks the index tree and the catalog.
    #[test]
    fn every_get_or_head_only_endpoint_reads_with_get_and_head() {
        for endpoint in [
            "_alias/orders",
            "_aliases",
            "_cat/indices",
            "_cluster/health",
            "_component_template/logs",
            "_data_stream/logs",
            "_doc/1",
            "_health_report",
            "_index_template/logs",
            "_ingest/pipeline",
            "_license",
            "_mapping",
            "_nodes",
            "_recovery",
            "_remote/clusters",
            "_resolve/index/*",
            "_segments",
            "_settings",
            "_shard_stores",
            "_snapshot/backup",
            "_source/1",
            "_stats",
            "_tasks",
            "_template/logs",
            "_xpack",
            "_security/_authenticate",
        ] {
            for indices in ["", "/orders", "/shop-*"] {
                for method in [Method::Get, Method::Head] {
                    let path = format!("{indices}/{endpoint}");
                    assert!(
                        check_read_only(&request(method, &path)).is_ok(),
                        "{method:?} {path} must be allowed"
                    );
                }
            }
        }
        for path in ["/", "/orders", "/orders/", "/_cat/indices?v"] {
            for method in [Method::Get, Method::Head] {
                assert!(
                    check_read_only(&request(method, path)).is_ok(),
                    "{method:?} {path} must be allowed"
                );
            }
        }
    }

    // A list keyed on GET/HEAD/POST only would let a PUT through on an endpoint that is on the list.
    #[test]
    fn a_method_that_is_not_get_head_or_post_changes_data() {
        for path in [
            "/orders/_search",
            "/orders/_doc/1",
            "/_snapshot/backup",
            "/orders",
            "/",
        ] {
            for method in [Method::Put, Method::Delete, Method::Patch] {
                assert_eq!(
                    refusal(method, path),
                    format!(
                        "read-only connection: {} {path} can change data",
                        name(method)
                    )
                );
            }
        }
    }

    // Matching an entry as a prefix would read `_search/scroll` through `_search` and `_sql/close`
    // through `_sql`; these endpoints are writes or server-side state.
    #[test]
    fn an_endpoint_outside_the_lists_is_refused() {
        for (method, path, endpoint) in [
            (Method::Post, "/_bulk", "_bulk"),
            (Method::Post, "/orders/_update_by_query", "_update_by_query"),
            (Method::Post, "/orders/_delete_by_query", "_delete_by_query"),
            (Method::Post, "/_reindex", "_reindex"),
            (Method::Post, "/orders/_update/1", "_update/1"),
            (Method::Get, "/orders/_flush", "_flush"),
            (Method::Post, "/_refresh", "_refresh"),
            (Method::Post, "/_cache/clear", "_cache/clear"),
            (Method::Post, "/orders/_forcemerge", "_forcemerge"),
            (Method::Post, "/orders/_close", "_close"),
            (Method::Post, "/orders/_open", "_open"),
            (Method::Post, "/orders/_rollover", "_rollover"),
            (Method::Post, "/_async_search", "_async_search"),
            (Method::Post, "/orders/_pit", "_pit"),
            (Method::Post, "/_search/scroll", "_search/scroll"),
            (Method::Post, "/_sql/close", "_sql/close"),
            (Method::Post, "/_query/async", "_query/async"),
            (Method::Post, "/orders/_create/1", "_create/1"),
            (Method::Post, "/_scripts/my_query", "_scripts/my_query"),
        ] {
            assert_eq!(
                refusal(method, path),
                format!(
                    "read-only connection: {} {path} is not on the read-only list",
                    name(method)
                ),
                "{path} must be refused as {endpoint}"
            );
        }
    }

    // `_doc` and `_mapping` read with GET but write with POST: one method list for both lets
    // `POST /orders/_doc` index a document.
    #[test]
    fn a_post_on_an_endpoint_that_reads_with_get_or_head_is_refused() {
        for path in [
            "/orders/_doc",
            "/orders/_doc/1",
            "/orders/_mapping",
            "/orders/_source/1",
            "/_cat/indices",
            "/orders",
        ] {
            assert_eq!(
                refusal(Method::Post, path),
                format!("read-only connection: POST {path} is read with GET or HEAD")
            );
        }
    }

    // A scroll context is state the server keeps after the response: the parameter has to go, and its
    // name can arrive percent-encoded.
    #[test]
    fn a_scroll_parameter_keeps_a_context_on_the_server() {
        for (path, endpoint) in [
            ("/orders/_search?scroll=1m", "/orders/_search"),
            ("/_search?format=json&scroll=1m", "/_search"),
            ("/_search?scr%6Fll=1m", "/_search"),
            ("/_search?scroll", "/_search"),
        ] {
            assert_eq!(
                refusal(Method::Get, path),
                format!(
                    "read-only connection: GET {endpoint} with scroll keeps a context on the server"
                ),
                "{path} must be refused"
            );
        }
        assert!(check_read_only(&request(Method::Post, "/_search?format=txt")).is_ok());
        assert!(check_read_only(&request(Method::Get, "/_search?scrolls=1m")).is_ok());
    }

    // Percent-decoding happens before the path is split into segments: `/%5Fbulk` is `_bulk`.
    #[test]
    fn an_encoded_endpoint_is_judged_as_the_endpoint_it_hides() {
        assert_eq!(
            refusal(Method::Get, "/orders/%5Fbulk"),
            "read-only connection: GET /orders/_bulk is not on the read-only list"
        );
        assert!(check_read_only(&request(Method::Post, "/orders/%5Fsearch")).is_ok());
    }

    // An undecodable escape would otherwise be sent as written, hiding what the path really asks for.
    #[test]
    fn a_path_that_cannot_be_decoded_is_refused() {
        for path in ["/orders/%zz", "/orders/%5", "/orders/%c3%28"] {
            assert_eq!(
                refusal(Method::Get, path),
                format!("read-only connection: GET {path} has a path that cannot be decoded")
            );
        }
    }

    // `//` is the same path to Elasticsearch: without collapsing, a pasted `//orders//_search` is
    // refused, and without the `..` guard a path can leave the base URL.
    #[test]
    fn a_path_is_normalised_before_the_endpoint_is_taken_from_it() {
        for path in ["//orders//_search", "/orders//_search", "//", "/orders//"] {
            assert!(
                check_read_only(&request(Method::Get, path)).is_ok(),
                "{path} must be allowed"
            );
        }
        for (path, normalised) in [
            ("/../_bulk", "/../_bulk"),
            ("/orders/%2e%2e/_search", "/orders/../_search"),
            ("/..", "/.."),
        ] {
            assert_eq!(
                refusal(Method::Get, path),
                format!(
                    "read-only connection: GET {normalised} with a .. segment leaves the base URL"
                ),
                "{path} must be refused"
            );
        }
    }

    // The endpoint starts at the first segment beginning with `_`: everything before it is an index
    // name, pattern or comma list, and everything after it belongs to the endpoint.
    #[test]
    fn the_index_part_is_free_and_the_endpoint_starts_at_its_first_underscore() {
        assert!(check_read_only(&request(Method::Post, "/orders,customers/_count")).is_ok());
        assert!(check_read_only(&request(Method::Post, "/shop-*/_search")).is_ok());
        assert!(check_read_only(&request(Method::Post, "/_sql?format=txt")).is_ok());
        assert_eq!(
            refusal(Method::Post, "/orders/_search/scroll"),
            "read-only connection: POST /orders/_search/scroll is not on the read-only list"
        );
    }

    // `_all` starts with `_` but names every index: judging it as the endpoint refuses reads on all indices.
    #[test]
    fn a_leading_all_is_an_index_name_not_an_endpoint() {
        for (method, path) in [
            (Method::Get, "/_all/_search"),
            (Method::Post, "/_all/_count"),
            (Method::Get, "/_all/_mapping"),
            (Method::Get, "/_all"),
        ] {
            assert!(
                check_read_only(&request(method, path)).is_ok(),
                "{method:?} {path} must be allowed"
            );
        }
        for (method, path, why) in [
            (Method::Post, "/_all/_bulk", "is not on the read-only list"),
            (
                Method::Post,
                "/_all/_update_by_query",
                "is not on the read-only list",
            ),
            (Method::Delete, "/_all", "can change data"),
            (Method::Post, "/_all", "is read with GET or HEAD"),
        ] {
            assert_eq!(
                refusal(method, path),
                format!("read-only connection: {} {path} {why}", name(method))
            );
        }
    }

    // A `_sql` or `_query` body key that makes the server store a result or refresh must be refused
    // like its query-string twin; `cursor` pages through a result the server kept.
    #[test]
    fn a_state_making_body_key_of_sql_or_query_is_refused() {
        for (path, key) in [
            ("/_sql", "refresh"),
            ("/_sql", "keep_on_completion"),
            ("/_sql", "keep_alive"),
            ("/_sql", "wait_for_completion_timeout"),
            ("/_sql", "cursor"),
            ("/_query", "refresh"),
            ("/_query", "keep_on_completion"),
            ("/_query", "keep_alive"),
            ("/_query", "wait_for_completion_timeout"),
        ] {
            let body = format!("{{\"query\": \"SELECT 1\", \"{key}\": \"1m\"}}");
            let req = EsRequest {
                method: Method::Post,
                path: path.to_owned(),
                body: Some(body),
            };
            assert_eq!(
                check_read_only(&req)
                    .expect_err("the gate must refuse this request")
                    .to_string(),
                format!(
                    "read-only connection: POST {path} with {key} in the body changes or keeps state on the server"
                )
            );
        }
        let plain = EsRequest {
            method: Method::Post,
            path: "/_sql?format=txt".to_owned(),
            body: Some("{\"query\": \"SELECT 1\", \"fetch_size\": 10}".to_owned()),
        };
        assert!(check_read_only(&plain).is_ok());
        let cursor_in_query = EsRequest {
            method: Method::Post,
            path: "/_query".to_owned(),
            body: Some("{\"query\": \"FROM a\", \"cursor\": 1}".to_owned()),
        };
        assert!(check_read_only(&cursor_in_query).is_ok());
    }

    // A body that cannot be parsed could hide a state key from the gate.
    #[test]
    fn a_sql_body_that_is_not_a_json_object_is_refused() {
        for body in ["SELECT 1", "[1]", "{\"query\":"] {
            let req = EsRequest {
                method: Method::Post,
                path: "/_sql".to_owned(),
                body: Some(body.to_owned()),
            };
            assert_eq!(
                check_read_only(&req)
                    .expect_err("the gate must refuse this request")
                    .to_string(),
                "read-only connection: POST /_sql has a body that is not a JSON object"
            );
        }
    }

    // A state parameter in the query string stores or refreshes whatever endpoint it rides on, and its
    // name can arrive percent-encoded.
    #[test]
    fn a_state_making_query_parameter_is_refused() {
        for (path, name) in [
            ("/_sql?refresh=true", "refresh"),
            ("/orders/_doc/1?refresh=true", "refresh"),
            ("/orders/_mget?refresh", "refresh"),
            ("/_sql?keep_on_completion=true", "keep_on_completion"),
            ("/_query?keep_alive=1d", "keep_alive"),
            (
                "/_sql?wait_for_completion_timeout=1s",
                "wait_for_completion_timeout",
            ),
            ("/_sql?format=txt&%72efresh=true", "refresh"),
        ] {
            let endpoint = path.split('?').next().unwrap_or_default();
            assert_eq!(
                refusal(Method::Post, path),
                format!(
                    "read-only connection: POST {endpoint} with {name} changes or keeps state on the server"
                ),
                "{path} must be refused"
            );
        }
        assert!(check_read_only(&request(Method::Post, "/_sql?refreshed=1")).is_ok());
    }

    fn request(method: Method, path: &str) -> EsRequest {
        EsRequest {
            method,
            path: path.to_owned(),
            body: None,
        }
    }

    fn refusal(method: Method, path: &str) -> String {
        check_read_only(&request(method, path))
            .expect_err("the gate must refuse this request")
            .to_string()
    }

    fn name(method: Method) -> &'static str {
        match method {
            Method::Get => "GET",
            Method::Head => "HEAD",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
        }
    }
}
