//! The Elasticsearch thread: reaching the cluster, enforcing read-only, running the console requests of
//! a script one after the other, shaping every response into result sets, stopping a query the UI
//! cancels, and listing the indices and fields of the index tree.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use serde_json::Value;
use ureq::Agent;
use ureq::http::{self, Response};
use ureq::tls::TlsConfig;

use crate::conn::config::{ConnConfig, DbKey};
use crate::engine::event::Event;
use crate::engine::event::Item;
use crate::engine::health::Health;
use crate::engine::{Handle, Uplink};
use crate::es::console::{Method, parse_console};
use crate::es::details::details_sets;
use crate::es::health::assess;
use crate::es::protocol::{EsCommand, EsConfig};
use crate::es::readonly::check_read_only;
use crate::es::reply::{no_unassigned_shards, shape};

/// How long one request may take, connect to last byte, before it fails.
const TIMEOUT: Duration = Duration::from_secs(30);
/// The largest response body read; a bigger one would take the UI's memory.
const BODY_LIMIT: u64 = 64 * 1024 * 1024;
/// What the UI is told about a response over [`BODY_LIMIT`].
const TOO_LARGE: &str =
    "response larger than 64 MiB; narrow the request (size, _source, filter_path)";
/// Bytes of a non-JSON error body the message quotes.
const ERROR_EXCERPT: usize = 300;
/// What the UI is told about a query it cancelled itself.
const CANCELLED: &str = "cancelled";
/// What the UI is told about a command with no cluster to run on.
const NOT_CONNECTED: &str = "not connected";
/// The cluster status, node count and unassigned shards.
const CLUSTER_HEALTH: &str = "/_cluster/health";
/// The disk use per node, sizes in bytes.
const CAT_ALLOCATION: &str = "/_cat/allocation?format=json&bytes=b";
/// The JVM heap use per node.
const NODES_JVM: &str = "/_nodes/stats/jvm";
/// The index tree's list of indices.
const CAT_INDICES: &str = "/_cat/indices?format=json&h=index,health,docs.count&s=index";
/// The index tree's list of aliases.
const CAT_ALIASES: &str = "/_cat/aliases?format=json&h=alias,index&s=alias";

/// The channels to the engine thread; see [`Handle`].
pub type EsHandle = Handle<EsCommand>;

/// Starts the Elasticsearch thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> EsHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let handle_cancel = Arc::clone(&cancel);
    std::thread::spawn(move || run(cmd_rx, evt_tx, cancel, notify));
    Handle {
        commands,
        events,
        cancel: handle_cancel,
    }
}

/// Owns the cluster settings until the UI goes away, handling one command at a time.
fn run(
    cmd_rx: Receiver<EsCommand>,
    evt_tx: Sender<Event>,
    cancel: Arc<AtomicBool>,
    notify: impl Fn() + Send + 'static,
) {
    let mut cluster = None;
    while let Ok(cmd) = cmd_rx.recv() {
        let uplink = Uplink {
            events: &evt_tx,
            notify: &notify,
            cancel: &cancel,
        };
        if !handle(cmd, &mut cluster, uplink) {
            break;
        }
    }
}

/// A cluster that answered: the HTTP agent with its pooled connections and the settings it was reached
/// with. Its credentials never leave this struct and are never formatted.
struct Cluster {
    agent: Agent,
    config: EsConfig,
    timeout: Duration,
}

impl Cluster {
    /// A cluster reached with these settings, each request given `timeout`.
    fn new(config: EsConfig, timeout: Duration) -> Self {
        Self {
            agent: agent(&config, timeout),
            config,
            timeout,
        }
    }
}

/// One HTTP answer: its status and its body as read, within [`BODY_LIMIT`].
struct Answer {
    status: u16,
    body: String,
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
fn handle(cmd: EsCommand, cluster: &mut Option<Cluster>, uplink: Uplink<'_>) -> bool {
    match cmd {
        // A connect replaces the cluster it follows, so a failed one leaves nothing behind that the
        // UI, which was told it failed, could still run a command on.
        EsCommand::Connect(config) => {
            *cluster = None;
            let open = Cluster::new(config, TIMEOUT);
            let server = match server_version(&open) {
                Ok(server) => server,
                Err(message) => return uplink.send(Event::ConnectFailed { message }),
            };
            if !uplink.send(Event::Connected { server }) {
                return false;
            }
            let key = DbKey {
                server_name: open.config.base_url.clone(),
                database: open.config.default_index.clone(),
            };
            *cluster = Some(open);
            uplink.send(Event::ContextChanged(key))
        }
        EsCommand::Execute {
            query_id,
            script,
            allow_write,
        } => {
            // A flag set for a query that already ended, or for none at all, may not eat this one.
            uplink.cancel.store(false, Ordering::Relaxed);
            match cluster.as_ref() {
                None => uplink.send(Event::QueryFailed {
                    query_id,
                    message: NOT_CONNECTED.to_owned(),
                }),
                Some(open) => execute(open, query_id, &script, allow_write, uplink),
            }
        }
        EsCommand::ListIndices { request_id } => {
            let answer = match cluster.as_ref() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => list_indices(open),
            };
            uplink.send(listed(request_id, None, answer))
        }
        EsCommand::ListFields { request_id, index } => {
            let answer = match cluster.as_ref() {
                None => Err(NOT_CONNECTED.to_owned()),
                Some(open) => list_fields(open, &index),
            };
            uplink.send(listed(request_id, Some(index), answer))
        }
        EsCommand::IndexDetails { query_id, index } => match cluster.as_ref() {
            None => uplink.send(Event::QueryFailed {
                query_id,
                message: NOT_CONNECTED.to_owned(),
            }),
            Some(open) => index_details(open, query_id, &index, uplink),
        },
        EsCommand::Health => uplink.send(match cluster.as_ref() {
            None => Event::HealthFailed(NOT_CONNECTED.to_owned()),
            Some(open) => match read_health(open) {
                Ok(health) => Event::Health(health),
                Err(message) => Event::HealthFailed(message),
            },
        }),
        EsCommand::Disconnect => {
            *cluster = None;
            uplink.send(Event::Disconnected)
        }
        EsCommand::Shutdown => false,
    }
}

/// The HTTP agent for these settings: one budget per request, statuses read as answers, the
/// certificate check off when the profile trusts any certificate.
fn agent(config: &EsConfig, timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .tls_config(
            TlsConfig::builder()
                .disable_verification(config.insecure)
                .build(),
        )
        .build()
        .new_agent()
}

/// Asks the cluster these settings reach for `GET /` once and returns its product, version and
/// cluster name; it runs nothing else.
pub(crate) fn test_connect(cfg: &ConnConfig) -> Result<String, String> {
    test_connect_within(EsConfig::from_conn(cfg), TIMEOUT)
}

/// [`test_connect`] with each request given `timeout`.
fn test_connect_within(config: EsConfig, timeout: Duration) -> Result<String, String> {
    let open = Cluster::new(config, timeout);
    let body = root(&open)?;
    let server = version_text(&body);
    Ok(match body["cluster_name"].as_str() {
        Some(name) if !name.is_empty() => format!("{server}, cluster {name}"),
        _ => server,
    })
}

/// The body of `GET /`, the request that tells a wrong password or a wrong address from a cluster
/// that answers.
fn root(open: &Cluster) -> Result<Value, String> {
    let answer = send(open, http::Method::GET, "/", None)?;
    success_json(&answer)
}

/// `Elasticsearch <version>` (or `OpenSearch <version>`) from `GET /`, the request that tells a wrong
/// password or a wrong address from a cluster that answers.
fn server_version(open: &Cluster) -> Result<String, String> {
    Ok(version_text(&root(open)?))
}

/// `Elasticsearch <version>` (or `OpenSearch <version>`) from the body of `GET /`.
fn version_text(body: &Value) -> String {
    let version = &body["version"];
    let product = match version["distribution"].as_str() {
        Some("opensearch") => "OpenSearch",
        _ => "Elasticsearch",
    };
    match version["number"].as_str() {
        Some(number) => format!("{product} {number}"),
        None => product.to_owned(),
    }
}

/// Runs every request of one script, each response shaped into its result sets, and reports how the
/// query ended; false means the UI dropped its receiver. A script the parser refuses, a request the
/// gate refuses, or a request that fails ends the query: Elasticsearch has no rollback, so what came
/// before it stands and what comes after it never goes out.
fn execute(
    open: &Cluster,
    query_id: u64,
    script: &str,
    allow_write: bool,
    uplink: Uplink<'_>,
) -> bool {
    let started = Instant::now();
    let guarded = open.config.read_only && !allow_write;
    let mut set_index = 0;
    let mut total_rows = 0;

    let outcome = (|| -> Result<bool, String> {
        for req in parse_console(script)? {
            if uplink.cancel.load(Ordering::Relaxed) {
                return Err(CANCELLED.to_owned());
            }
            // Refused before a single byte of the request goes out: there is no backstop behind the gate.
            if guarded {
                check_read_only(&req).map_err(|refused| refused.to_string())?;
            }
            let answer = send(
                open,
                method_of(req.method),
                &cat_as_json(&req.path),
                req.body
                    .as_deref()
                    .map(|body| (body, content_type(&req.path))),
            )?;
            let sets = match no_unassigned_shards(&req.path, answer.status, &answer.body) {
                Some(set) => vec![set],
                None => shape(&req, &success_json(&answer)?),
            };
            for set in sets {
                total_rows += set.row_count() as u64;
                if !uplink.send(Event::ResultStarted {
                    query_id,
                    set_index,
                    columns: set.columns().to_vec(),
                }) || !uplink.send(Event::Rows {
                    query_id,
                    set_index,
                    rows: set,
                }) {
                    return Ok(false);
                }
                set_index += 1;
            }
        }
        Ok(true)
    })();

    match outcome {
        Ok(false) => false,
        Ok(true) => uplink.send(Event::QueryDone {
            query_id,
            elapsed: started.elapsed(),
            total_rows,
        }),
        Err(message) => uplink.send(Event::QueryFailed { query_id, message }),
    }
}

/// The four calls that describe `index`, shaped into the sets of query `query_id`. A call that
/// fails leaves its figures `n/a`; only when all four fail is the first failure the answer. GETs
/// only, so a read-only profile asks them freely.
fn index_details(open: &Cluster, query_id: u64, index: &str, uplink: Uplink<'_>) -> bool {
    let started = Instant::now();
    let name = encode_index(index);
    let call =
        |path: String| send(open, http::Method::GET, &path, None).and_then(|a| success_json(&a));
    let answers = [
        format!("/{name}/_settings?flat_settings=true"),
        format!("/{name}/_mapping"),
        format!("/{name}/_alias"),
        format!("/_cat/indices/{name}?format=json&bytes=b&h=docs.count,store.size"),
    ]
    .map(call);
    if let [Err(message), Err(_), Err(_), Err(_)] = &answers {
        return uplink.send(Event::QueryFailed {
            query_id,
            message: message.clone(),
        });
    }
    let [settings, mapping, aliases, stats] = answers.map(|a| a.unwrap_or(Value::Null));
    let mut total_rows = 0;
    for (set_index, set) in details_sets(&settings, &mapping, &aliases, &stats)
        .into_iter()
        .enumerate()
    {
        total_rows += set.row_count() as u64;
        if !uplink.send(Event::ResultStarted {
            query_id,
            set_index,
            columns: set.columns().to_vec(),
        }) || !uplink.send(Event::Rows {
            query_id,
            set_index,
            rows: set,
        }) {
            return false;
        }
    }
    uplink.send(Event::QueryDone {
        query_id,
        elapsed: started.elapsed(),
        total_rows,
    })
}

/// The three health calls, judged; a call that fails leaves its figures `n/a`, and only when all
/// three fail is the first failure the answer.
fn read_health(open: &Cluster) -> Result<Health, String> {
    let call =
        |path: &str| send(open, http::Method::GET, path, None).and_then(|a| success_json(&a));
    let answers = [CLUSTER_HEALTH, CAT_ALLOCATION, NODES_JVM].map(call);
    if let [Err(message), Err(_), Err(_)] = &answers {
        return Err(message.clone());
    }
    let [health, allocation, nodes] = answers.map(|a| a.unwrap_or(Value::Null));
    Ok(assess(&health, &allocation, &nodes))
}

/// The indices, then the aliases, of the cluster, as the index tree lists them; names starting with
/// `.` are the cluster's own and stay hidden.
fn list_indices(open: &Cluster) -> Result<Vec<Item>, String> {
    let indices = success_json(&send(open, http::Method::GET, CAT_INDICES, None)?)?;
    let aliases = success_json(&send(open, http::Method::GET, CAT_ALIASES, None)?)?;
    let mut items: Vec<Item> = Vec::new();
    let listed: Vec<(String, &Value)> = rows(&indices)
        .filter_map(|row| Some((visible(&row["index"])?, row)))
        .collect();
    let mut counted = top_level_docs(open, listed.len());
    for (name, row) in listed {
        let docs = counted
            .remove(&name)
            .unwrap_or_else(|| text(&row["docs.count"]));
        items.push(Item {
            detail: format!("index · {docs} docs · {}", text(&row["health"])),
            name,
        });
    }
    // An alias over several indices comes back once per index; the tree shows it once.
    let mut by_alias: Vec<(String, Vec<String>)> = Vec::new();
    for row in rows(&aliases) {
        let Some(alias) = visible(&row["alias"]) else {
            continue;
        };
        let index = text(&row["index"]);
        match by_alias.iter_mut().find(|(name, _)| *name == alias) {
            Some((_, targets)) => targets.push(index),
            None => by_alias.push((alias, vec![index])),
        }
    }
    items.extend(by_alias.into_iter().map(|(name, targets)| Item {
        detail: format!("alias → {}", targets.join(", ")),
        name,
    }));
    Ok(items)
}

/// The documents per index as a search counts them, nested documents left out, for at most `limit`
/// indices in one call; empty when the cluster does not answer, so the tree falls back to the Lucene
/// count `_cat/indices` listed.
fn top_level_docs(open: &Cluster, limit: usize) -> HashMap<String, String> {
    if limit == 0 {
        return HashMap::new();
    }
    let body = format!(
        r#"{{"size":0,"track_total_hits":false,"aggs":{{"i":{{"terms":{{"field":"_index","size":{limit}}}}}}}}}"#
    );
    let answer = send(
        open,
        http::Method::POST,
        "/*,-.*/_search?ignore_unavailable=true",
        Some((&body, "application/json")),
    )
    .and_then(|answer| success_json(&answer));
    let Ok(answer) = answer else {
        return HashMap::new();
    };
    answer["aggregations"]["i"]["buckets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|bucket| {
            Some((
                bucket["key"].as_str()?.to_owned(),
                text(&bucket["doc_count"]),
            ))
        })
        .collect()
}

/// The fields of one index or alias by dotted path, with their mapping type; an alias over several
/// indices lists a field once, with the type of the first index that has it.
fn list_fields(open: &Cluster, index: &str) -> Result<Vec<Item>, String> {
    let path = format!("/{}/_mapping", encode_index(index));
    let body = success_json(&send(open, http::Method::GET, &path, None)?)?;
    let mut items: Vec<Item> = Vec::new();
    if let Some(indices) = body.as_object() {
        for mapping in indices.values() {
            collect_fields(&mapping["mappings"]["properties"], "", &mut items);
        }
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items.dedup_by(|later, first| later.name == first.name);
    Ok(items)
}

/// Every field under `properties` with a mapping type, by dotted path; objects are walked into, and
/// multi-fields (`name.keyword`) are fields of their own.
fn collect_fields(properties: &Value, prefix: &str, items: &mut Vec<Item>) {
    let Some(fields) = properties.as_object() else {
        return;
    };
    for (name, field) in fields {
        let path = format!("{prefix}{name}");
        if let Some(kind) = field["type"].as_str() {
            items.push(Item {
                name: path.clone(),
                detail: kind.to_owned(),
            });
        }
        let nested = format!("{path}.");
        collect_fields(&field["properties"], &nested, items);
        collect_fields(&field["fields"], &nested, items);
    }
}

/// The answer to a list request as the event the index tree reads.
fn listed(request_id: u64, index: Option<String>, answer: Result<Vec<Item>, String>) -> Event {
    match answer {
        Ok(items) => Event::EsListed {
            request_id,
            index,
            items,
        },
        Err(message) => Event::EsListFailed {
            request_id,
            index,
            message,
        },
    }
}

/// The objects of a `_cat` JSON array.
fn rows(body: &Value) -> impl Iterator<Item = &Value> {
    body.as_array().into_iter().flatten()
}

/// A name the tree shows: present and not one of the cluster's own `.` names.
fn visible(name: &Value) -> Option<String> {
    name.as_str()
        .filter(|name| !name.starts_with('.'))
        .map(str::to_owned)
}

/// A `_cat` column as text, whether the cluster sent it as a string or a number.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Sends one request and reads its body; a body over [`BODY_LIMIT`] is refused, any transport failure
/// worded for the user.
fn send(
    open: &Cluster,
    method: http::Method,
    path: &str,
    body: Option<(&str, &str)>,
) -> Result<Answer, String> {
    let mut builder = http::Request::builder().method(method).uri(format!(
        "{}{}",
        open.config.base_url,
        encode_non_ascii(path)
    ));
    if let Some(auth) = &open.config.auth {
        builder = builder.header("Authorization", auth);
    }
    let sent = match body {
        Some((body, content_type)) => {
            let request = builder
                .header("Content-Type", content_type)
                .body(ndjson_terminated(body, content_type))
                .map_err(|error| error.to_string())?;
            open.agent.run(request)
        }
        None => {
            let request = builder.body(()).map_err(|error| error.to_string())?;
            open.agent.run(request)
        }
    };
    let mut response: Response<ureq::Body> = sent.map_err(|error| match error {
        ureq::Error::Timeout(_) => format!(
            "No answer from {} within {} s",
            open.config.base_url,
            open.timeout.as_secs()
        ),
        other => other.to_string(),
    })?;
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .with_config()
        .limit(BODY_LIMIT)
        .read_to_string()
        .map_err(|error| match error {
            ureq::Error::BodyExceedsLimit(_) => TOO_LARGE.to_owned(),
            other => other.to_string(),
        })?;
    Ok(Answer { status, body })
}

/// The body of a 2xx answer as JSON (an empty body is `null`, text that is not JSON a string);
/// any other status as the message the user reads: `error.type: error.reason`, else the status and
/// the start of the body.
fn success_json(answer: &Answer) -> Result<Value, String> {
    let parsed: Option<Value> = serde_json::from_str(&answer.body).ok();
    if (200..300).contains(&answer.status) {
        return Ok(match parsed {
            Some(value) => value,
            None if answer.body.trim().is_empty() => Value::Null,
            None => Value::String(answer.body.clone()),
        });
    }
    if let Some(error) = parsed.as_ref().map(|body| &body["error"]) {
        if let (Some(kind), Some(reason)) = (error["type"].as_str(), error["reason"].as_str()) {
            return Err(format!("{kind}: {reason}"));
        }
        if let Some(text) = error.as_str() {
            return Err(format!("{}: {text}", answer.status));
        }
    }
    let mut end = answer.body.len().min(ERROR_EXCERPT);
    while !answer.body.is_char_boundary(end) {
        end -= 1;
    }
    Err(format!("{}: {}", answer.status, &answer.body[..end]))
}

/// The HTTP method of a console method.
fn method_of(method: Method) -> http::Method {
    match method {
        Method::Get => http::Method::GET,
        Method::Head => http::Method::HEAD,
        Method::Post => http::Method::POST,
        Method::Put => http::Method::PUT,
        Method::Delete => http::Method::DELETE,
        Method::Patch => http::Method::PATCH,
    }
}

/// The first path segment that starts with `_`: the endpoint, as index names cannot start with `_`.
fn endpoint(path: &str) -> &str {
    let path = path.split('?').next().unwrap_or_default();
    path.split('/')
        .find(|segment| segment.starts_with('_'))
        .unwrap_or_default()
}

/// A `_cat` path with `format=json` added when it names no format, so the grid gets rows, not a text table.
fn cat_as_json(path: &str) -> String {
    if endpoint(path) != "_cat" {
        return path.to_owned();
    }
    let has_format = path.split_once('?').is_some_and(|(_, query)| {
        query
            .split('&')
            .any(|pair| pair.split('=').next() == Some("format"))
    });
    match (has_format, path.contains('?')) {
        (true, _) => path.to_owned(),
        (false, true) => format!("{path}&format=json"),
        (false, false) => format!("{path}?format=json"),
    }
}

/// The content type a body is sent as: NDJSON for the endpoints that read one JSON object per line.
fn content_type(path: &str) -> &'static str {
    match endpoint(path) {
        "_msearch" | "_bulk" => "application/x-ndjson",
        _ => "application/json",
    }
}

/// An NDJSON body ends in a newline, or Elasticsearch refuses its last line; JSON goes as written.
fn ndjson_terminated(body: &str, content_type: &str) -> String {
    if content_type == "application/x-ndjson" && !body.ends_with('\n') {
        format!("{body}\n")
    } else {
        body.to_owned()
    }
}

/// The path with every non-ASCII byte as `%XX`, so a Cyrillic index name reaches the cluster as UTF-8.
pub(crate) fn encode_non_ascii(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii() {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// An index or alias name as one path segment: everything outside the characters index names use
/// unescaped as `%XX`.
fn encode_index(index: &str) -> String {
    let mut out = String::with_capacity(index.len());
    for byte in index.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'+' | b',' | b'*') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::health::Level;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc::RecvTimeoutError;

    /// How long the Elasticsearch thread may take to answer a command that needs no cluster.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    /// A one-shot HTTP server on a free loopback port answering every request with `status` and `body`;
    /// the requests it read come back over the returned channel.
    fn fake_cluster(answers: Vec<(u16, String)>) -> (EsConfig, Receiver<String>) {
        fake_cluster_holding(answers, None)
    }

    /// [`fake_cluster`] that, with `hold` as `(n, release)`, reports request `n` and then waits for
    /// `release` before it answers it.
    fn fake_cluster_holding(
        answers: Vec<(u16, String)>,
        hold: Option<(usize, Receiver<()>)>,
    ) -> (EsConfig, Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (seen_tx, seen) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for (number, (status, body)) in answers.into_iter().enumerate() {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let n = stream.read(&mut buf).unwrap();
                    request.extend_from_slice(&buf[..n]);
                    let text = String::from_utf8_lossy(&request);
                    if let Some(head_end) = text.find("\r\n\r\n") {
                        let length = text[..head_end]
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap())
                            })
                            .unwrap_or(0);
                        if request.len() >= head_end + 4 + length {
                            break;
                        }
                    }
                    if n == 0 {
                        break;
                    }
                }
                seen_tx
                    .send(String::from_utf8_lossy(&request).into_owned())
                    .unwrap();
                if let Some((held, release)) = &hold
                    && *held == number
                {
                    release.recv().unwrap();
                }
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                // A client that stops reading part way (the body limit) closes the socket under us.
                let _ = stream
                    .write_all(head.as_bytes())
                    .and_then(|()| stream.write_all(body.as_bytes()));
            }
        });
        let config = EsConfig {
            base_url: format!("http://127.0.0.1:{port}"),
            auth: Some("ApiKey secret".to_owned()),
            ..EsConfig::default()
        };
        (config, seen)
    }

    /// The events of one command until the one `last` accepts.
    fn events_until(worker: &EsHandle, last: impl Fn(&Event) -> bool) -> Vec<Event> {
        let mut events = Vec::new();
        loop {
            let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
            let done = last(&event);
            events.push(event);
            if done {
                return events;
            }
        }
    }

    fn ended(event: &Event) -> bool {
        matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. })
    }

    /// A worker connected to a fake cluster that first answers `GET /`, then `answers`.
    fn connected(answers: Vec<(u16, &str)>) -> (EsHandle, Receiver<String>) {
        let mut all = vec![(200, r#"{"version":{"number":"9.5.3"}}"#.to_owned())];
        all.extend(answers.into_iter().map(|(s, b)| (s, b.to_owned())));
        let (config, seen) = fake_cluster(all);
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        seen.recv_timeout(ANSWER_WITHIN).unwrap();
        (worker, seen)
    }

    // One refused call (a login without the monitor privilege) must blank its own figures, not fail the
    // whole health; the three GETs go out in the order the figures need.
    #[test]
    fn health_turns_a_failing_call_into_an_na_item() {
        let (worker, seen) = connected(vec![
            (
                200,
                r#"{"status":"yellow","number_of_nodes":1,"unassigned_shards":2}"#,
            ),
            (
                403,
                r#"{"error":{"type":"security_exception","reason":"no"},"status":403}"#,
            ),
            (
                200,
                r#"{"nodes":{"n":{"jvm":{"mem":{"heap_used_percent":80}}}}}"#,
            ),
        ]);
        worker.commands.send(EsCommand::Health).unwrap();

        let Event::Health(health) = worker.events.recv_timeout(ANSWER_WITHIN).unwrap() else {
            panic!("expected Health");
        };
        let levels: Vec<_> = health
            .items
            .iter()
            .map(|i| (i.label.as_str(), i.level))
            .collect();
        assert!(levels.contains(&("Status", Level::Warn)));
        assert!(levels.contains(&("Disk", Level::Unknown)));
        assert!(levels.contains(&("Heap", Level::Warn)));
        let paths: Vec<String> = (0..3)
            .map(|_| seen.recv_timeout(ANSWER_WITHIN).unwrap())
            .map(|r| r.lines().next().unwrap().to_owned())
            .collect();
        assert!(paths[0].starts_with("GET /_cluster/health "));
        assert!(paths[1].starts_with("GET /_cat/allocation?format=json&bytes=b "));
        assert!(paths[2].starts_with("GET /_nodes/stats/jvm "));
    }

    // The status bar names product and version, OpenSearch included, and the context is the base URL
    // with the default index: history is filed under it.
    #[test]
    fn connect_names_the_version_and_the_context() {
        let (mut config, seen) = fake_cluster(vec![(
            200,
            r#"{"version":{"number":"2.19.0","distribution":"opensearch"}}"#.to_owned(),
        )]);
        config.default_index = "orders".to_owned();
        let base = config.base_url.clone();
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();

        let events = events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        assert!(matches!(&events[0], Event::Connected { server } if server == "OpenSearch 2.19.0"));
        assert!(matches!(&events[1], Event::ContextChanged(key)
            if key.server_name == base && key.database == "orders"));
        let request = seen.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(request.starts_with("GET / "));
        assert!(
            request.contains("authorization: ApiKey secret")
                || request.contains("Authorization: ApiKey secret")
        );
    }

    // A refused login answers GET / with 401: that must be a ConnectFailed with the cluster's reason,
    // not a connection whose every query fails.
    #[test]
    fn connect_refused_by_the_cluster_reports_its_reason() {
        let (config, _seen) = fake_cluster(vec![(
            401,
            r#"{"error":{"type":"security_exception","reason":"unable to authenticate"},"status":401}"#
                .to_owned(),
        )]);
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::ConnectFailed { message } if message == "security_exception: unable to authenticate"
        ));
    }

    // A refused TCP connection has to reach the UI as a worded ConnectFailed, not be swallowed.
    #[test]
    fn connect_to_a_closed_port_reports_connect_failed() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(EsCommand::Connect(EsConfig {
                base_url: "http://127.0.0.1:1".to_owned(),
                ..EsConfig::default()
            }))
            .unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::ConnectFailed { message } if !message.is_empty()
        ));
    }

    // Every request's response becomes its own sets, numbered on across requests, and QueryDone
    // counts the rows of all of them; a `_cat` request without format gets format=json or the grid
    // receives a text table.
    #[test]
    fn execute_shapes_every_response_and_counts_all_rows() {
        let (worker, seen) = connected(vec![
            (200, r#"[{"index":"a"},{"index":"b"}]"#),
            (200, r#"{"hits":{"hits":[{"_id":"1","_source":{"n":1}}]}}"#),
        ]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 3,
                script: "GET _cat/indices?v\nGET /orders/_search\n{\"size\": 1}".to_owned(),
                allow_write: false,
            })
            .unwrap();

        let events = events_until(&worker, ended);
        let sets: Vec<usize> = events
            .iter()
            .filter_map(|e| match e {
                Event::ResultStarted { set_index, .. } => Some(*set_index),
                _ => None,
            })
            .collect();
        assert_eq!(sets, [0, 1]);
        assert!(matches!(
            events.last().unwrap(),
            Event::QueryDone {
                query_id: 3,
                total_rows: 3,
                ..
            }
        ));
        assert!(
            seen.recv()
                .unwrap()
                .starts_with("GET /_cat/indices?v&format=json ")
        );
        let search = seen.recv().unwrap();
        assert!(
            search
                .to_ascii_lowercase()
                .contains("content-type: application/json")
        );
        assert!(search.ends_with("{\"size\": 1}"));
    }

    // `_msearch` and `_bulk` read one JSON object per line; sent as JSON, or without the closing
    // newline, Elasticsearch refuses them.
    #[test]
    fn ndjson_endpoints_get_their_content_type_and_a_closing_newline() {
        let (worker, seen) = connected(vec![(200, r#"{"responses":[]}"#)]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 1,
                script: "POST /_msearch\n{}\n{\"query\":{\"match_all\":{}}}".to_owned(),
                allow_write: false,
            })
            .unwrap();
        events_until(&worker, ended);
        let request = seen.recv().unwrap();
        assert!(
            request
                .to_ascii_lowercase()
                .contains("content-type: application/x-ndjson")
        );
        assert!(request.ends_with("{\"query\":{\"match_all\":{}}}\n"));
    }

    // A read-only profile must refuse a write before it is sent, and stop there: the request after it
    // must not go out either.
    #[test]
    fn read_only_refuses_a_write_and_skips_the_rest() {
        let (mut config, seen) = fake_cluster(vec![
            (200, r#"{"version":{"number":"9"}}"#.to_owned()),
            (200, "{}".to_owned()),
        ]);
        config.read_only = true;
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        seen.recv_timeout(ANSWER_WITHIN).unwrap();

        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 2,
                script: "DELETE /orders\nGET /_search".to_owned(),
                allow_write: false,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert_eq!(events.len(), 1);
        assert!(
            matches!(&events[0], Event::QueryFailed { query_id: 2, message }
            if message.starts_with("read-only connection"))
        );
        assert!(matches!(
            seen.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // The single-use override must send the write on a read-only profile: a gate that ignores
    // allow_write leaves the user no way to run the write they confirmed.
    #[test]
    fn allow_write_sends_a_write_on_a_read_only_profile() {
        let (mut config, seen) = fake_cluster(vec![
            (200, r#"{"version":{"number":"9"}}"#.to_owned()),
            (200, r#"{"acknowledged":true}"#.to_owned()),
        ]);
        config.read_only = true;
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        seen.recv_timeout(ANSWER_WITHIN).unwrap();

        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 2,
                script: "DELETE /orders".to_owned(),
                allow_write: true,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(
            matches!(events.last().unwrap(), Event::QueryDone { query_id: 2, .. }),
            "{events:?}"
        );
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .unwrap()
                .starts_with("DELETE /orders ")
        );
    }

    // A cancel raised while a request is out must stop the script before the next request: a
    // cancelled script that keeps going sends the writes the user tried to stop.
    #[test]
    fn cancel_stops_the_script_before_the_next_request() {
        let (release_tx, release) = std::sync::mpsc::channel();
        let (config, seen) = fake_cluster_holding(
            vec![
                (200, r#"{"version":{"number":"9"}}"#.to_owned()),
                (200, r#"{"count":1}"#.to_owned()),
                (200, r#"{"count":2}"#.to_owned()),
            ],
            Some((1, release)),
        );
        let worker = spawn(|| {});
        worker.commands.send(EsCommand::Connect(config)).unwrap();
        events_until(&worker, |e| matches!(e, Event::ContextChanged(_)));
        seen.recv_timeout(ANSWER_WITHIN).unwrap();

        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 4,
                script: "GET /a/_count\nGET /b/_count".to_owned(),
                allow_write: false,
            })
            .unwrap();
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .unwrap()
                .starts_with("GET /a/_count ")
        );
        worker.cancel.store(true, Ordering::Relaxed);
        release_tx.send(()).unwrap();

        let events = events_until(&worker, ended);
        assert!(
            matches!(events.last().unwrap(), Event::QueryFailed { query_id: 4, message }
                if message == CANCELLED),
            "{events:?}"
        );
        assert!(matches!(
            seen.recv_timeout(Duration::from_millis(200)),
            Err(RecvTimeoutError::Timeout)
        ));
    }

    // A response over the limit must fail the query with its own message, not fill the UI's memory
    // or surface as a bare transport error.
    #[test]
    fn a_response_over_the_limit_fails_the_query() {
        let huge = "a".repeat(BODY_LIMIT as usize + 1);
        let (worker, _seen) = connected(vec![(200, huge.as_str())]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 7,
                script: "GET /_search".to_owned(),
                allow_write: false,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(
            matches!(&events[..], [Event::QueryFailed { query_id: 7, message }] if message == TOO_LARGE),
            "{events:?}"
        );
    }

    // `format=json` goes on a `_cat` path only when it names no format: a path without a query
    // string needs `?`, and a format the user chose must not get a second one.
    #[test]
    fn cat_paths_get_format_json_only_when_they_name_none() {
        let (worker, seen) = connected(vec![(200, "[]"), (200, "[]")]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 1,
                script: "GET _cat/health\nGET _cat/nodes?v&format=yaml".to_owned(),
                allow_write: false,
            })
            .unwrap();
        events_until(&worker, ended);
        assert!(
            seen.recv()
                .unwrap()
                .starts_with("GET /_cat/health?format=json ")
        );
        assert!(
            seen.recv()
                .unwrap()
                .starts_with("GET /_cat/nodes?v&format=yaml ")
        );
    }

    // A non-2xx answer fails the query with the cluster's own words, and nothing after it is sent.
    #[test]
    fn an_error_status_fails_the_query_with_type_and_reason() {
        let (worker, _seen) = connected(vec![(
            404,
            r#"{"error":{"type":"index_not_found_exception","reason":"no such index [x]"},"status":404}"#,
        )]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 5,
                script: "GET /x/_search\nGET /y/_search".to_owned(),
                allow_write: false,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(
            matches!(&events[..], [Event::QueryFailed { query_id: 5, message }]
            if message == "index_not_found_exception: no such index [x]")
        );
    }

    // The healthy cluster's 400 from allocation explain reaches the grid as one message row and the
    // query is done; wiring the check after `success_json` would make it a QueryFailed.
    #[test]
    fn explain_without_unassigned_shards_ends_the_query_with_a_message() {
        let (worker, seen) = connected(vec![(
            400,
            r#"{"error":{"type":"illegal_argument_exception","reason":"There are no unassigned shards in this cluster."},"status":400}"#,
        )]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 6,
                script: "GET /_cluster/allocation/explain".to_owned(),
                allow_write: false,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(
            matches!(&events[..], [
                Event::ResultStarted { set_index: 0, .. },
                Event::Rows { rows, .. },
                Event::QueryDone { total_rows: 1, .. },
            ] if rows.cell(0, 0) == Some("No unassigned shards: nothing to explain.")),
            "{events:?}"
        );
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .unwrap()
                .starts_with("GET /_cluster/allocation/explain ")
        );
    }

    // An error body that is not Elasticsearch's JSON (a proxy's HTML page) still has to say something:
    // the status and the start of the body, cut on a character boundary.
    #[test]
    fn an_error_without_json_quotes_status_and_body() {
        let page = format!("<html>{}</html>", "é".repeat(400));
        let (worker, _seen) = connected(vec![(502, page.as_str())]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 6,
                script: "GET /_search".to_owned(),
                allow_write: false,
            })
            .unwrap();
        let events = events_until(&worker, ended);
        assert!(matches!(&events[..], [Event::QueryFailed { message, .. }]
            if message.starts_with("502: <html>éé") && message.len() <= 5 + ERROR_EXCERPT));
    }

    // The index tree shows indices with docs and health, then aliases once each with their indices,
    // and never the cluster's own `.` indices. Its doc count is the `_count` of the index (12), not
    // the Lucene count of `_cat/indices` that includes nested documents (36).
    #[test]
    fn list_indices_hides_dot_names_and_groups_aliases() {
        let (worker, seen) = connected(vec![
            (
                200,
                r#"[{"index":".security","health":"green","docs.count":"9"},
                    {"index":"orders-1","health":"yellow","docs.count":"36"},
                    {"index":"orders-2","health":"green","docs.count":"8"}]"#,
            ),
            (
                200,
                r#"[{"alias":".kibana","index":".kibana_1"},
                    {"alias":"orders","index":"orders-1"},
                    {"alias":"orders","index":"orders-2"}]"#,
            ),
            (
                200,
                r#"{"aggregations":{"i":{"buckets":[{"key":"orders-1","doc_count":12},{"key":"orders-2","doc_count":4}]}}}"#,
            ),
        ]);
        worker
            .commands
            .send(EsCommand::ListIndices { request_id: 8 })
            .unwrap();
        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        let Event::EsListed {
            request_id: 8,
            index: None,
            items,
        } = event
        else {
            panic!("expected EsListed, got {event:?}");
        };
        assert_eq!(
            items,
            [
                Item {
                    name: "orders-1".to_owned(),
                    detail: "index · 12 docs · yellow".to_owned()
                },
                Item {
                    name: "orders-2".to_owned(),
                    detail: "index · 4 docs · green".to_owned()
                },
                Item {
                    name: "orders".to_owned(),
                    detail: "alias → orders-1, orders-2".to_owned()
                },
            ]
        );
        let counts: Vec<String> = seen
            .try_iter()
            .filter(|request| request.contains("_search"))
            .collect();
        assert_eq!(counts.len(), 1, "one count request, never one per index");
        let request = &counts[0];
        assert!(
            request.starts_with("POST /*,-.*/_search?ignore_unavailable=true HTTP/1.1"),
            "{request}"
        );
        assert!(
            request.contains(r#""size":2"#) && request.contains(r#""field":"_index""#),
            "the bucket size must cover every listed index: {request}"
        );
    }

    // With no index listed there is nothing to count: a size-0 terms aggregation must not go out.
    #[test]
    fn list_indices_sends_no_count_request_for_an_empty_cluster() {
        let (worker, seen) = connected(vec![(200, "[]"), (200, "[]")]);
        worker
            .commands
            .send(EsCommand::ListIndices { request_id: 7 })
            .unwrap();
        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(matches!(event, Event::EsListed { .. }), "{event:?}");
        assert!(seen.try_iter().all(|request| !request.contains("_search")));
    }

    // A Cyrillic path must go out as UTF-8 percent-encoding and an existing `%20` or query string must
    // stay untouched; raw bytes are mojibake and double-encoding breaks `%20`.
    #[test]
    fn non_ascii_path_bytes_are_percent_encoded_and_the_rest_is_kept() {
        let (worker, seen) = connected(vec![(200, "{}"), (200, "{}")]);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 1,
                script: "GET /индекс/_search\nGET /a%20b?x=1".to_owned(),
                allow_write: false,
            })
            .unwrap();
        events_until(&worker, ended);
        let lines: Vec<String> = seen
            .try_iter()
            .map(|request| request.lines().next().unwrap_or_default().to_owned())
            .collect();
        assert_eq!(
            lines,
            [
                "GET /%D0%B8%D0%BD%D0%B4%D0%B5%D0%BA%D1%81/_search HTTP/1.1",
                "GET /a%20b?x=1 HTTP/1.1",
            ]
        );
    }

    // A count the cluster refuses must not fail the listing: the Lucene count stays.
    #[test]
    fn list_indices_keeps_the_lucene_count_when_the_count_fails() {
        let (worker, _seen) = connected(vec![
            (
                200,
                r#"[{"index":"orders-1","health":"green","docs.count":"36"}]"#,
            ),
            (200, "[]"),
            (500, r#"{"error":"boom"}"#),
        ]);
        worker
            .commands
            .send(EsCommand::ListIndices { request_id: 9 })
            .unwrap();
        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        let Event::EsListed { items, .. } = event else {
            panic!("expected EsListed, got {event:?}");
        };
        assert_eq!(items[0].detail, "index · 36 docs · green");
    }

    // Fields come by dotted path through objects and multi-fields, typed, once each even when an alias
    // spans several indices.
    #[test]
    fn list_fields_walks_properties_and_merges_indices() {
        let (worker, seen) = connected(vec![(
            200,
            r#"{"orders-1":{"mappings":{"properties":{
                    "customer":{"properties":{"name":{"type":"text","fields":{"keyword":{"type":"keyword"}}}}},
                    "total":{"type":"double"}}}},
                "orders-2":{"mappings":{"properties":{"total":{"type":"double"}}}}}"#,
        )]);
        worker
            .commands
            .send(EsCommand::ListFields {
                request_id: 9,
                index: "orders".to_owned(),
            })
            .unwrap();
        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        let Event::EsListed {
            request_id: 9,
            index: Some(index),
            items,
        } = event
        else {
            panic!("expected EsListed, got {event:?}");
        };
        assert_eq!(index, "orders");
        let fields: Vec<(&str, &str)> = items
            .iter()
            .map(|item| (item.name.as_str(), item.detail.as_str()))
            .collect();
        assert_eq!(
            fields,
            [
                ("customer.name", "text"),
                ("customer.name.keyword", "keyword"),
                ("total", "double"),
            ]
        );
        assert!(
            seen.recv_timeout(ANSWER_WITHIN)
                .unwrap()
                .starts_with("GET /orders/_mapping ")
        );
    }

    /// The sets and the end of the details query `query_id`, and the requests the cluster saw.
    fn details_of(
        answers: Vec<(u16, &str)>,
        seen: &Receiver<String>,
        worker: &EsHandle,
    ) -> (Vec<Event>, Vec<String>) {
        worker
            .commands
            .send(EsCommand::IndexDetails {
                query_id: 4,
                index: "orders".to_owned(),
            })
            .unwrap();
        let events = events_until(worker, ended);
        let requests = (0..answers.len())
            .filter_map(|_| seen.recv_timeout(ANSWER_WITHIN).ok())
            .collect();
        (events, requests)
    }

    // One refused call (no privilege on `_cat`) must blank its own figures, not fail the details; all
    // four calls are GETs, so a read-only profile asks them freely.
    #[test]
    fn index_details_blank_a_failed_call_and_send_only_gets() {
        let answers = vec![
            (
                200,
                r#"{"orders":{"settings":{"index.number_of_shards":"2"}}}"#,
            ),
            (
                200,
                r#"{"orders":{"mappings":{"properties":{"total":{"type":"double"}}}}}"#,
            ),
            (200, r#"{"orders":{"aliases":{}}}"#),
            (
                403,
                r#"{"error":{"type":"security_exception","reason":"no"}}"#,
            ),
        ];
        let (worker, seen) = connected(answers.clone());

        let (events, requests) = details_of(answers, &seen, &worker);

        assert!(matches!(
            events.last(),
            Some(Event::QueryDone { query_id: 4, .. })
        ));
        let sets: Vec<&crate::model::result::ResultSet> = events
            .iter()
            .filter_map(|event| match event {
                Event::Rows { rows, .. } => Some(rows),
                _ => None,
            })
            .collect();
        assert_eq!(sets.len(), 3);
        assert_eq!(
            sets[0].cell(1, 1),
            Some("n/a"),
            "store size of the failed call"
        );
        assert_eq!(
            sets[0].cell(2, 1),
            Some("2"),
            "shards of a call that worked"
        );
        assert_eq!(sets[1].cell(0, 0), Some("total"));
        assert_eq!(requests.len(), 4);
        assert!(
            requests.iter().all(|request| request.starts_with("GET /")),
            "{requests:?}"
        );
    }

    // When every call fails the details fail with the first message instead of showing a table of n/a.
    #[test]
    fn index_details_fail_when_every_call_fails() {
        let refused = r#"{"error":{"type":"index_not_found_exception","reason":"no such index"}}"#;
        let answers = vec![(404, refused); 4];
        let (worker, seen) = connected(answers.clone());

        let (events, _) = details_of(answers, &seen, &worker);

        let Some(Event::QueryFailed {
            query_id: 4,
            message,
        }) = events.last()
        else {
            panic!("expected QueryFailed: {events:?}");
        };
        assert_eq!(message, "index_not_found_exception: no such index");
    }

    // The index tree matches the answer to the node it opened: without a cluster the index it asked
    // for still has to come back in the failure.
    #[test]
    fn list_fields_without_a_cluster_names_the_index() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(EsCommand::ListFields {
                request_id: 4,
                index: "orders".to_owned(),
            })
            .unwrap();
        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::EsListFailed { request_id: 4, index: Some(index), message }
                if index == "orders" && message == NOT_CONNECTED
        ));
    }

    // A cancel flag the UI set too early, or for a query that ended without looking at it, would
    // otherwise stop the next query before its first request goes out.
    #[test]
    fn execute_clears_the_cancel_flag_before_it_starts() {
        let worker = spawn(|| {});
        worker.cancel.store(true, Ordering::Relaxed);
        worker
            .commands
            .send(EsCommand::Execute {
                query_id: 1,
                script: "GET /_search".to_owned(),
                allow_write: false,
            })
            .unwrap();
        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
            Event::QueryFailed { query_id: 1, message } if message == NOT_CONNECTED
        ));
        assert!(!worker.cancel.load(Ordering::Relaxed));
    }

    // notify fires once per event: zero leaves the window unpainted, twice repaints it every frame.
    // And a command answered in the middle of the queue must not end the thread.
    #[test]
    fn notify_fires_once_per_event() {
        let notified = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&notified);
        let worker = spawn(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        for cmd in [
            EsCommand::Execute {
                query_id: 1,
                script: String::new(),
                allow_write: false,
            },
            EsCommand::ListIndices { request_id: 2 },
            EsCommand::Disconnect,
            EsCommand::Shutdown,
        ] {
            worker.commands.send(cmd).unwrap();
        }
        drop(worker.commands);

        let mut events = Vec::new();
        while let Ok(event) = worker.events.recv() {
            events.push(event);
        }
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0], Event::QueryFailed { query_id: 1, .. }));
        assert!(matches!(
            events[1],
            Event::EsListFailed {
                request_id: 2,
                index: None,
                ..
            }
        ));
        assert!(matches!(events[2], Event::Disconnected));
        assert_eq!(notified.load(Ordering::Relaxed), 3);
    }

    // A window that closes without Shutdown drops the sender; recv() fails and the thread must notice.
    #[test]
    fn dropping_the_commands_sender_ends_the_thread() {
        let worker = spawn(|| {});
        drop(worker.commands);
        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }

    // An OpenSearch cluster named Elasticsearch, or a version without a number, misleads the user
    // about what the test reached.
    #[test]
    fn the_version_text_names_the_product_and_number() {
        let version = |body: &str| version_text(&serde_json::from_str(body).unwrap());
        assert_eq!(
            version(r#"{"version":{"number":"8.13.0"}}"#),
            "Elasticsearch 8.13.0"
        );
        assert_eq!(
            version(r#"{"version":{"distribution":"opensearch","number":"2.11.0"}}"#),
            "OpenSearch 2.11.0"
        );
        assert_eq!(version(r#"{"version":{}}"#), "Elasticsearch");
    }

    // A cluster that accepts TCP and never answers must name the URL and the seconds waited, not
    // leak the raw transport error.
    #[test]
    fn a_silent_cluster_gets_the_no_answer_text() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let config = EsConfig {
            base_url: base_url.clone(),
            ..EsConfig::default()
        };
        let message = test_connect_within(config, Duration::from_secs(1)).unwrap_err();
        drop(listener);
        assert_eq!(message, format!("No answer from {base_url} within 1 s"));
    }
}
