//! Live tests against an Elasticsearch cluster named entirely by the environment: run with
//! `ES_TEST_HOST=<host> ES_TEST_PORT=<port> ES_TEST_PASSWORD=<pw>` in front of
//! `cargo test --test live_es -- --ignored` (user `elastic`). Every test creates and deletes its own
//! index `mssql-ui-test-<name>`, so the port has to name a scratch cluster, never the default one.

use std::time::Duration;

use mssql_ui::conn::config::ConnConfig;
use mssql_ui::db::catalog::Item;
use mssql_ui::db::protocol::Event;
use mssql_ui::es::protocol::{EsCommand, EsConfig};
use mssql_ui::es::worker::{EsHandle, spawn};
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
            name: format!("mssql-ui-test-{test}"),
        };
        index.call(http::Method::DELETE, "", None);
        let status = index.call(
            http::Method::PUT,
            "",
            Some(
                r#"{"mappings":{"properties":{"name":{"type":"keyword"},"total":{"type":"double"},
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

// The bundled diagnostics run on a read-only profile as they are, and the explain of a cluster
// without unassigned shards is one message row, not a failed query.
#[test]
#[ignore]
fn the_bundled_diagnostics_run_on_a_read_only_profile() {
    let Some(mut config) = live_server() else {
        return;
    };
    config.read_only = true;
    let _index = TestIndex::new(&config, "diagnostics", &[r#"{"name":"a","total":1}"#]);
    let (worker, _) = connected(&config);
    for diagnostic in mssql_ui::diag::load(mssql_ui::engine::Kind::Elastic, None) {
        let events = run(&worker, &diagnostic.text, false);
        let last = events.last().unwrap();
        assert!(
            matches!(last, Event::QueryDone { total_rows, .. } if *total_rows > 0),
            "{}: {last:?}",
            diagnostic.title
        );
    }
}
