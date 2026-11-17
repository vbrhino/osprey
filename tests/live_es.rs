//! Live tests against an Elasticsearch cluster named entirely by the environment: run with
//! `ES_TEST_HOST=<host> ES_TEST_PORT=<port> ES_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live_es -- --ignored` (user `elastic`). Every test creates and deletes its own
//! index `osprey-test-<name>`, so the port has to name a scratch cluster, never the default one.

use std::time::Duration;

use osprey::conn::config::ConnConfig;
use osprey::db::catalog::Item;
use osprey::db::protocol::Event;
use osprey::es::protocol::{EsCommand, EsConfig};
use osprey::es::worker::{EsHandle, spawn};
use ureq::Agent;
use ureq::http;

/// How long the cluster may take for one command.
const ANSWER_WITHIN: Duration = Duration::from_secs(30);
/// The port Elasticsearch listens on by default: these tests write, so they never run against it.
const DEFAULT_PORT: u16 = 9200;

/// The scratch cluster's settings, or `None` when the environment names none: the test then skips.
fn live_server() -> Option<EsConfig> {
    let host = std::env::var("ES_TEST_HOST").ok()?;
    let port = std::env::var("ES_TEST_PORT")
        .ok()?
        .parse::<u16>()
        .expect("ES_TEST_PORT is not a port");
    let password = std::env::var("ES_TEST_PASSWORD").ok()?;
    assert_ne!(
        port, DEFAULT_PORT,
        "ES_TEST_PORT names the default Elasticsearch port, which is not a scratch cluster"
    );
    Some(EsConfig::from_conn(&ConnConfig {
        host,
        port,
        user: "elastic".to_owned(),
        password,
        ..ConnConfig::default()
    }))
}

/// One index of one test, created with `docs` on construction and deleted on drop, by direct HTTP
/// calls that bypass the worker under test.
struct TestIndex {
    agent: Agent,
    config: EsConfig,
    name: String,
}

impl TestIndex {
    fn new(config: &EsConfig, test: &str, docs: &[&str]) -> Self {
        let index = Self {
            agent: Agent::config_builder()
                .http_status_as_error(false)
                .build()
                .new_agent(),
            config: config.clone(),
            name: format!("osprey-test-{test}"),
        };
        index.call(http::Method::DELETE, "", None);
        let status = index.call(
            http::Method::PUT,
            "",
            Some(
                r#"{"settings":{"number_of_replicas":0},"mappings":{"properties":{"name":{"type":"keyword"},"total":{"type":"double"},
                    "customer":{"properties":{"city":{"type":"text"}}}}}}"#,
            ),
        );
        assert_eq!(status, 200, "creating {}", index.name);
        for doc in docs {
            let status = index.call(http::Method::POST, "/_doc?refresh=true", Some(doc));
            assert_eq!(status, 201, "indexing into {}", index.name);
        }
        index
    }

    /// The index name as one URL path segment, non-ASCII bytes as `%XX`.
    fn segment(&self) -> String {
        self.name
            .bytes()
            .map(|byte| {
                if byte.is_ascii() {
                    char::from(byte).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect()
    }

    /// Sends one request to `/<index><suffix>` and returns its status.
    fn call(&self, method: http::Method, suffix: &str, body: Option<&str>) -> u16 {
        let mut builder = http::Request::builder().method(method).uri(format!(
            "{}/{}{suffix}",
            self.config.base_url,
            self.segment()
        ));
        if let Some(auth) = &self.config.auth {
            builder = builder.header("Authorization", auth);
        }
        let response = match body {
            Some(body) => self.agent.run(
                builder
                    .header("Content-Type", "application/json")
                    .body(body.to_owned())
                    .unwrap(),
            ),
            None => self.agent.run(builder.body(()).unwrap()),
        };
        response.unwrap().status().as_u16()
    }

    /// The number of documents in the index, after a refresh.
    fn count(&self) -> u64 {
        self.call(http::Method::POST, "/_refresh", None);
        let mut builder = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!(
                "{}/{}/_count",
                self.config.base_url,
                self.segment()
            ));
        if let Some(auth) = &self.config.auth {
            builder = builder.header("Authorization", auth);
        }
        let body = self
            .agent
            .run(builder.body(()).unwrap())
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap();
        let value: serde_json::Value = serde_json::from_str(&body).unwrap();
        value["count"].as_u64().unwrap()
    }
}

impl Drop for TestIndex {
    fn drop(&mut self) {
        self.call(http::Method::DELETE, "", None);
    }
}

/// A worker connected to the cluster, and the server line it reported.
fn connected(config: &EsConfig) -> (EsHandle, String) {
    let worker = spawn(|| {});
    worker
        .commands
        .send(EsCommand::Connect(config.clone()))
        .unwrap();
    let server = match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
        Event::Connected { server } => server,
        other => panic!("connecting failed: {other:?}"),
    };
    assert!(matches!(
        worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
        Event::ContextChanged(_)
    ));
    (worker, server)
}

/// Runs `script` as one query and returns its events, which end in `QueryDone` or `QueryFailed`.
fn run(worker: &EsHandle, script: &str, allow_write: bool) -> Vec<Event> {
    worker
        .commands
        .send(EsCommand::Execute {
            query_id: 1,
            script: script.to_owned(),
            allow_write,
        })
        .unwrap();
    let mut events = Vec::new();
    loop {
        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        let done = matches!(event, Event::QueryDone { .. } | Event::QueryFailed { .. });
        events.push(event);
        if done {
            return events;
        }
    }
}

/// The items of the next list answer.
fn listed(worker: &EsHandle) -> Vec<Item> {
    match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
        Event::EsListed { items, .. } => items,
        other => panic!("listing failed: {other:?}"),
    }
}

// A cluster without security must answer a profile without credentials; one with security must
// refuse it with an authentication error, never a keychain one.
#[test]
#[ignore]
fn a_profile_without_credentials_lists_indices_or_is_refused_as_unauthenticated() {
    if live_server().is_none() {
        return;
    }
    let none = EsConfig::from_conn(&ConnConfig {
        host: std::env::var("ES_TEST_HOST").unwrap(),
        port: std::env::var("ES_TEST_PORT").unwrap().parse().unwrap(),
        ..ConnConfig::default()
    });
    let worker = spawn(|| {});
    worker.commands.send(EsCommand::Connect(none)).unwrap();
    match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
        Event::Connected { .. } => {
            assert!(matches!(
                worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
                Event::ContextChanged(_)
            ));
            let events = run(&worker, "GET /_cat/indices", false);
            assert!(
                events.iter().any(|e| matches!(e, Event::Rows { .. })),
                "{events:?}"
            );
        }
        Event::ConnectFailed { message } => {
            let lowered = message.to_lowercase();
            assert!(
                lowered.contains("401") || lowered.contains("authentication"),
                "{message}"
            );
            assert!(!lowered.contains("keychain"), "{message}");
        }
        other => panic!("unexpected: {other:?}"),
    }
}

// The status bar has to show the product and the version the cluster reports, not a bare name.
#[test]
#[ignore]
fn connect_shows_the_version() {
    let Some(config) = live_server() else { return };
    let _index = TestIndex::new(&config, "connect", &[]);
    let (_worker, server) = connected(&config);
    let version = server.strip_prefix("Elasticsearch ").unwrap();
    assert!(version.chars().next().unwrap().is_ascii_digit(), "{server}");
}

// A search must come back as its hits, `_id` included: without it a row names no document.
#[test]
#[ignore]
fn a_search_returns_its_hits_with_id() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(
        &config,
        "search",
        &[
            r#"{"name":"alpha","total":1.5}"#,
            r#"{"name":"beta","total":2}"#,
        ],
    );
    let (worker, _) = connected(&config);
    let events = run(
        &worker,
        &format!(
            "GET /{}/_search\n{{\"query\":{{\"term\":{{\"name\":\"beta\"}}}}}}",
            index.name
        ),
        false,
    );
    let Some(Event::Rows { rows, .. }) = events.iter().find(|e| matches!(e, Event::Rows { .. }))
    else {
        panic!("no rows: {events:?}");
    };
    let id_column = rows
        .columns()
        .iter()
        .position(|column| column.name == "_id")
        .expect("an _id column");
    assert_eq!(rows.row_count(), 1);
    assert!(!rows.cell(0, id_column).unwrap().is_empty());
    assert!(matches!(
        events.last().unwrap(),
        Event::QueryDone { total_rows: 1, .. }
    ));
}

// A read-only profile must refuse a DELETE before it is sent: the index still exists afterwards.
#[test]
#[ignore]
fn read_only_refuses_delete_of_the_index() {
    let Some(mut config) = live_server() else {
        return;
    };
    let index = TestIndex::new(&config, "readonly", &[r#"{"name":"alpha"}"#]);
    config.read_only = true;
    let (worker, _) = connected(&config);
    let events = run(&worker, &format!("DELETE /{}", index.name), false);
    assert!(matches!(&events[..], [Event::QueryFailed { message, .. }]
        if message.starts_with("read-only connection")));
    assert_eq!(index.call(http::Method::HEAD, "", None), 200);
}

// The single-use override lets exactly the write it was given through on a read-only profile.
#[test]
#[ignore]
fn allow_write_lets_one_post_through() {
    let Some(mut config) = live_server() else {
        return;
    };
    let index = TestIndex::new(&config, "allow-write", &[]);
    config.read_only = true;
    let (worker, _) = connected(&config);
    let events = run(
        &worker,
        &format!("POST /{}/_doc\n{{\"name\":\"gamma\"}}", index.name),
        true,
    );
    assert!(
        matches!(events.last().unwrap(), Event::QueryDone { .. }),
        "{events:?}"
    );
    assert_eq!(index.count(), 1);
}

// The index tree lists the test index as an index with its document count.
#[test]
#[ignore]
fn list_indices_lists_the_test_index() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(&config, "list", &[r#"{"name":"alpha"}"#]);
    let (worker, _) = connected(&config);
    worker
        .commands
        .send(EsCommand::ListIndices { request_id: 1 })
        .unwrap();
    let items = listed(&worker);
    let item = items
        .iter()
        .find(|item| item.name == index.name)
        .expect("the test index is listed");
    assert!(
        item.detail.starts_with("index · 1 docs · "),
        "{}",
        item.detail
    );
    assert!(items.iter().all(|item| !item.name.starts_with('.')));
}

// A Cyrillic index name must reach the cluster as UTF-8 percent-encoding; sent raw it is mojibake.
#[test]
#[ignore]
fn a_non_ascii_index_name_reaches_the_cluster_intact() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(&config, "индекс", &[r#"{"name":"alpha"}"#]);
    let (worker, _) = connected(&config);
    let events = run(&worker, &format!("GET /{}/_search", index.name), false);
    assert!(
        matches!(events.last(), Some(Event::QueryDone { total_rows, .. }) if *total_rows == 1),
        "{events:?}"
    );
}

// Expanding an index lists its fields by dotted path with their mapping types.
#[test]
#[ignore]
fn list_fields_lists_the_fields_with_types() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(&config, "fields", &[]);
    let (worker, _) = connected(&config);
    worker
        .commands
        .send(EsCommand::ListFields {
            request_id: 1,
            index: index.name.clone(),
        })
        .unwrap();
    let fields: Vec<(String, String)> = listed(&worker)
        .into_iter()
        .map(|item| (item.name, item.detail))
        .collect();
    assert_eq!(
        fields,
        [
            ("customer.city".to_owned(), "text".to_owned()),
            ("name".to_owned(), "keyword".to_owned()),
            ("total".to_owned(), "double".to_owned()),
        ]
    );
}

#[test]
#[ignore]
fn health_has_status_disk_and_heap() {
    let Some(config) = live_server() else { return };
    let (worker, _) = connected(&config);
    worker.commands.send(EsCommand::Health).unwrap();
    let Event::Health(health) = worker.events.recv_timeout(ANSWER_WITHIN).unwrap() else {
        panic!("expected Health");
    };
    for label in ["Status", "Disk", "Heap"] {
        assert!(
            health.items.iter().any(|item| item.label == label),
            "{label}"
        );
    }
}

/// The first result set of every request of the bundled diagnostic `title`, run on a read-only
/// profile: its column names and its row count.
fn diagnostic_sets(title: &str) -> Vec<(Vec<String>, usize, String)> {
    let Some(mut config) = live_server() else {
        return Vec::new();
    };
    config.read_only = true;
    let _index = TestIndex::new(&config, "diagnostics", &[r#"{"name":"a","total":1}"#]);
    let (worker, _) = connected(&config);
    let script = osprey::diag::load(osprey::engine::Kind::Elastic, None)
        .into_iter()
        .find(|d| d.title == title)
        .unwrap_or_else(|| panic!("no diagnostic {title}"))
        .text;
    let mut sets: Vec<(Vec<String>, usize, String)> = Vec::new();
    for event in run(&worker, &script, false) {
        match event {
            Event::ResultStarted { columns, .. } => {
                sets.push((
                    columns.iter().map(|c| c.name.to_string()).collect(),
                    0,
                    String::new(),
                ));
            }
            Event::Rows { rows, .. } => {
                let (_, count, text) = sets.last_mut().unwrap();
                *count += rows.row_count();
                for row in 0..rows.row_count() {
                    for col in 0..rows.columns().len() {
                        text.push_str(rows.cell(row, col).unwrap_or_default());
                        text.push('\n');
                    }
                }
            }
            Event::QueryFailed { message, .. } => panic!("{title}: {message}"),
            _ => {}
        }
    }
    sets
}

// Shards come with their state, one row per shard of the test index at least.
#[test]
#[ignore]
fn the_shards_diagnostic_lists_shards_with_state() {
    let sets = diagnostic_sets("Shards");
    if let Some((columns, rows, _)) = sets.first() {
        assert!(columns.iter().any(|c| c == "state"), "{columns:?}");
        assert!(*rows > 0);
    }
}

// Indices come with stats, and the second set carries the three settings the card names.
#[test]
#[ignore]
fn the_indices_diagnostic_lists_stats_and_settings() {
    let sets = diagnostic_sets("Indices");
    if sets.is_empty() {
        return;
    }
    assert_eq!(sets.len(), 2, "{sets:?}");
    assert!(sets[0].0.iter().any(|c| c == "docs.count"), "{sets:?}");
    assert!(sets[0].1 > 0);
    for setting in ["number_of_shards", "number_of_replicas", "refresh_interval"] {
        assert!(sets[1].2.contains(setting), "{setting}: {sets:?}");
    }
}

// Nodes come with heap and disk columns.
#[test]
#[ignore]
fn the_nodes_diagnostic_lists_heap_and_disk() {
    let sets = diagnostic_sets("Nodes");
    if let Some((columns, rows, _)) = sets.first() {
        for column in ["heap.percent", "disk.used_percent"] {
            assert!(columns.iter().any(|c| c == column), "{column}: {columns:?}");
        }
        assert!(*rows > 0);
    }
}

// On a green cluster (every test index has no replica) the explain 400 becomes one message row
// through the worker, not a failed query.
#[test]
#[ignore]
fn explain_on_a_green_cluster_is_one_message_row() {
    let sets = diagnostic_sets("Allocation explain");
    if !sets.is_empty() {
        assert_eq!(sets.len(), 1);
        assert_eq!(sets[0].0, ["message"]);
        assert_eq!(sets[0].1, 1);
    }
}

// The details of an index come back on a read-only profile: documents, a human-readable store
// size, shards, the replica count the index was created with, dotted object paths and its alias.
#[test]
#[ignore]
fn index_details_work_on_a_read_only_profile() {
    let Some(mut config) = live_server() else {
        return;
    };
    let index = TestIndex::new(&config, "details", &[r#"{"name":"a","total":1.5}"#]);
    assert_eq!(index.count(), 1);
    let alias = format!("{}-alias", index.name);
    assert_eq!(
        index.call(http::Method::PUT, &format!("/_alias/{alias}"), None),
        200
    );
    config.read_only = true;
    let (worker, _) = connected(&config);
    worker
        .commands
        .send(EsCommand::IndexDetails {
            query_id: 5,
            index: index.name.clone(),
        })
        .unwrap();
    let mut sets = Vec::new();
    loop {
        match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
            Event::Rows { rows, .. } => sets.push(rows),
            Event::QueryDone { .. } => break,
            Event::ResultStarted { .. } => {}
            other => panic!("details failed: {other:?}"),
        }
    }
    let cell = |set: usize, row: usize, col: usize| sets[set].cell(row, col).map(str::to_owned);
    assert_eq!(cell(0, 0, 1).as_deref(), Some("1"), "documents");
    assert_eq!(cell(0, 1, 0).as_deref(), Some("Store size"));
    assert_eq!(cell(0, 2, 1).as_deref(), Some("1"), "primary shards");
    assert_eq!(cell(2, 0, 0), Some(alias), "alias");
    assert!(
        cell(0, 1, 1).is_some_and(|size| size.ends_with("B")),
        "human-readable size"
    );
    assert_eq!(cell(0, 3, 1).as_deref(), Some("0"), "replicas");
    let fields: Vec<String> = (0..sets[1].row_count())
        .filter_map(|row| cell(1, row, 0))
        .collect();
    assert_eq!(fields, ["customer.city", "name", "total"]);
}

// Test connection to a cluster shows its version and its cluster name.
#[test]
#[ignore]
fn test_connection_shows_the_version_and_the_cluster() {
    use osprey::conn::probe::test_connection;
    use osprey::store::profiles::Kind;

    if live_server().is_none() {
        return;
    }
    let line = test_connection(
        Kind::Elastic,
        &ConnConfig {
            host: std::env::var("ES_TEST_HOST").unwrap(),
            port: std::env::var("ES_TEST_PORT").unwrap().parse().unwrap(),
            user: "elastic".to_owned(),
            password: std::env::var("ES_TEST_PASSWORD").unwrap(),
            ..ConnConfig::default()
        },
    )
    .expect("the test cluster answers");
    assert!(line.starts_with("Connected: Elasticsearch "), "{line}");
    assert!(line.contains(", cluster "), "{line}");
}

/// The hits set of searching `index` for `text` through the index tab's request.
fn searched(worker: &EsHandle, index: &str, text: &str) -> osprey::model::result::ResultSet {
    let mut query = osprey::es::index_query::IndexQuery::new(index);
    query.search = text.to_owned();
    let script = query
        .console(&std::collections::BTreeMap::new())
        .expect("a search request");
    let events = run(worker, &script, false);
    match events.into_iter().find(|e| matches!(e, Event::Rows { .. })) {
        Some(Event::Rows { rows, .. }) => rows,
        other => panic!("no rows: {other:?}"),
    }
}

/// The first line of the `match` cell of row 0, markers kept.
fn first_marked_match(rows: &osprey::model::result::ResultSet) -> String {
    assert_eq!(rows.columns()[0].name, "match");
    let cell = rows.cell(0, 0).expect("the hit has a match");
    cell.lines().next().unwrap_or_default().to_owned()
}

/// The first line of the `match` cell of row 0, markers taken out.
fn first_match(rows: &osprey::model::result::ResultSet) -> String {
    first_marked_match(rows).replace(['\u{E000}', '\u{E001}'], "")
}

// A hit that matched only in a field the grid has no column for must still say which field matched.
#[test]
#[ignore]
fn a_match_in_a_field_without_a_column_is_named() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(&config, "match-hidden", &[]);
    index.call(http::Method::DELETE, "", None);
    let status = index.call(
        http::Method::PUT,
        "",
        Some(
            r#"{"settings":{"number_of_replicas":0},"mappings":{"_source":{"excludes":["secret"]},
                "properties":{"name":{"type":"keyword"},"secret":{"type":"text","store":true}}}}"#,
        ),
    );
    assert_eq!(status, 200);
    let status = index.call(
        http::Method::POST,
        "/_doc?refresh=true",
        Some(r#"{"name":"alpha","secret":"the walrus hides here"}"#),
    );
    assert_eq!(status, 201);
    let (worker, _) = connected(&config);

    let rows = searched(&worker, &index.name, "walrus");
    assert_eq!(rows.row_count(), 1);
    assert!(rows.columns().iter().all(|column| column.name != "secret"));
    assert_eq!(first_match(&rows), "secret: the walrus hides here");
}

// A term after the first line of a value is cut from the cell; the match fragment must show it.
#[test]
#[ignore]
fn a_match_after_the_first_line_shows_in_the_fragment() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(
        &config,
        "match-lines",
        &[r#"{"name":"alpha","customer":{"city":"first line\nsecond line names zebra"}}"#],
    );
    let (worker, _) = connected(&config);

    let rows = searched(&worker, &index.name, "zebra");
    assert_eq!(rows.row_count(), 1);
    let line = first_match(&rows);
    assert!(line.starts_with("customer.city: "), "{line}");
    assert!(line.contains("zebra"), "{line}");
}

// ES drops control characters used as highlight tags on a keyword field: the match must survive there.
#[test]
#[ignore]
fn a_match_on_a_keyword_field_is_marked() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(&config, "match-keyword", &[]);
    index.call(http::Method::DELETE, "", None);
    let status = index.call(
        http::Method::PUT,
        "",
        Some(
            r#"{"settings":{"number_of_replicas":0},"mappings":{"properties":{"city":{"type":"keyword"}}}}"#,
        ),
    );
    assert_eq!(status, 200);
    let status = index.call(
        http::Method::POST,
        "/_doc?refresh=true",
        Some(r#"{"city":"Gent"}"#),
    );
    assert_eq!(status, 201);
    let (worker, _) = connected(&config);

    let rows = searched(&worker, &index.name, "Gent");
    assert_eq!(rows.row_count(), 1);
    assert_eq!(first_marked_match(&rows), "city: \u{E000}Gent\u{E001}");
}

// A text field loses the pre tag when it is a control character: the marked range must be the word.
#[test]
#[ignore]
fn a_match_on_a_text_field_marks_exactly_the_word() {
    let Some(config) = live_server() else { return };
    let index = TestIndex::new(
        &config,
        "match-text",
        &[r#"{"customer":{"city":"Klant 1"}}"#],
    );
    let (worker, _) = connected(&config);

    let rows = searched(&worker, &index.name, "Klant");
    assert_eq!(rows.row_count(), 1);
    assert_eq!(
        first_marked_match(&rows),
        "customer.city: \u{E000}Klant\u{E001} 1"
    );
}

/// The fixture index `examples/seed_fixtures.rs` loads: 20 000 orders with a nested `lines` field,
/// one alias `shop-orders` over it.
const FIXTURE: &str = "shop-orders-2026";

/// The column names of a set, in the order the grid draws them.
fn columns(rows: &osprey::model::result::ResultSet) -> Vec<String> {
    rows.columns()
        .iter()
        .map(|column| column.name.clone())
        .collect()
}

// browsing an index has to show the document's own fields: every hit comes from one index and a
// match_all scores them all the same, so `_index` and `_score` are columns that say nothing, and the
// id that names a document comes last.
#[test]
#[ignore]
fn browsing_the_fixture_index_shows_the_document_fields() {
    let Some(config) = live_server() else { return };
    let (worker, _) = connected(&config);

    let rows = searched(&worker, FIXTURE, "");
    assert_eq!(
        rows.row_count(),
        1000,
        "{FIXTURE} answers {} rows: seed it with `cargo run --example seed_fixtures`",
        rows.row_count()
    );
    let names = columns(&rows);
    for silent in ["_index", "_score"] {
        assert!(
            !names.iter().any(|name| name == silent),
            "{silent} says nothing over one index: {names:?}"
        );
    }
    assert_eq!(names.last().map(String::as_str), Some("_id"), "{names:?}");
    let lines = names
        .iter()
        .position(|name| name == "lines")
        .expect("the nested lines column");
    assert!(
        rows.cell(0, lines)
            .is_some_and(|text| text.starts_with('[')),
        "the set keeps the raw JSON of the nested array"
    );
}

// the document pane reads a hit back out of the flat columns a real cluster answers with: the
// nested `lines` array and the typed numbers have to come back as the `_source` they were.
#[test]
#[ignore]
fn the_fixture_hit_reads_back_as_its_document() {
    let Some(config) = live_server() else { return };
    let (worker, _) = connected(&config);

    let rows = searched(&worker, FIXTURE, "");
    let document = osprey::ui::doc_view::Document::of(&rows, 0).expect("the first hit");
    assert!(
        !document.id().is_empty(),
        "the pane titles itself with the hit's id"
    );
    let source: serde_json::Value =
        serde_json::from_str(&document.json()).expect("the copy is JSON");
    for field in ["created", "customer_id", "status", "total"] {
        assert!(
            source.get(field).is_some(),
            "{field} of the order: {source}"
        );
    }
    assert!(
        source["customer_id"].is_number(),
        "an integer field stays a number: {source}"
    );
    let lines = source["lines"]
        .as_array()
        .expect("the nested lines of the fixture");
    assert!(!lines.is_empty(), "{source}");
    for line in lines {
        assert!(
            line.get("sku").is_some_and(|sku| sku.is_string())
                && line.get("qty").is_some_and(|qty| qty.is_number()),
            "a line keeps its own keys: {line}"
        );
    }
}

// a search with a full-text clause ranks its hits, so the score it ranked on has to be a column, and
// an alias over one index answers every hit from the index behind it: `_index` still says nothing.
#[test]
#[ignore]
fn searching_the_fixture_index_shows_the_score_and_keeps_the_index_out() {
    let Some(config) = live_server() else { return };
    let (worker, _) = connected(&config);

    let names = columns(&searched(&worker, FIXTURE, "paid"));
    assert!(names.iter().any(|name| name == "_score"), "{names:?}");
    assert!(!names.iter().any(|name| name == "_index"), "{names:?}");

    let names = columns(&searched(&worker, "shop-orders*", "paid"));
    assert!(names.iter().any(|name| name == "_score"), "{names:?}");
    assert!(!names.iter().any(|name| name == "_index"), "{names:?}");
}

// hits that come from two indexes have to say which one each came from: over one index the column is
// hidden as saying nothing, and this is the only place the answer of a real cluster decides it.
#[test]
#[ignore]
fn hits_from_two_indexes_show_the_index_each_came_from() {
    let Some(config) = live_server() else { return };
    let (worker, _) = connected(&config);

    let one = TestIndex::new(&config, "span-one", &[r#"{"name":"alpha"}"#]);
    let other = TestIndex::new(&config, "span-two", &[r#"{"name":"beta"}"#]);
    let rows = searched(&worker, &format!("{},{}", one.name, other.name), "");
    let names = columns(&rows);
    assert_eq!(names[0], "_index", "{names:?}");
    assert_eq!(names.last().map(String::as_str), Some("_id"), "{names:?}");
    let indexes: Vec<String> = (0..rows.row_count())
        .map(|row| rows.cell(row, 0).unwrap_or_default().to_owned())
        .collect();
    assert!(indexes.contains(&one.name), "{indexes:?}");
    assert!(indexes.contains(&other.name), "{indexes:?}");
}
