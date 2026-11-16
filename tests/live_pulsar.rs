//! Live tests against a Pulsar broker named entirely by the environment: run with
//! `PULSAR_TEST_URL=http://127.0.0.1:18080` in front of `cargo test --test live_pulsar -- --ignored`.
//! The URL is refused unless it points at this machine: these tests are for a broker of your own
//! (`docker run -d --name mssql-ui-pulsar -p 18080:8080 apachepulsar/pulsar:4.0.4 bin/pulsar
//! standalone`), never for a company one, and they never knock on an `*.acerta.io` host.

use std::time::Duration;

use osprey::conn::config::ConnConfig;
use osprey::db::protocol::Event;
use osprey::pulsar::protocol::{PulsarCommand, PulsarConfig};
use osprey::pulsar::worker::{PulsarHandle, spawn};
use osprey::store::profiles::Kind;
use ureq::Agent;

/// How long the broker may take for one command.
const ANSWER_WITHIN: Duration = Duration::from_secs(30);

/// The broker the environment names, or `None` when it names none: the test then skips. Refused
/// when it is not this machine, which is how these tests stay off a company cluster.
fn live_broker() -> Option<PulsarConfig> {
    let url = std::env::var("PULSAR_TEST_URL").ok()?;
    let config = PulsarConfig::from_conn(&ConnConfig {
        host: url.clone(),
        read_only: true,
        ..ConnConfig::default()
    });
    assert!(
        loopback(&config.base_url),
        "PULSAR_TEST_URL names {url}: these tests only run against a broker on this machine"
    );
    Some(config)
}

/// Whether `url` addresses this machine, and no company host among them.
fn loopback(url: &str) -> bool {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or_default()
        .split('/')
        .next()
        .unwrap_or_default()
        .to_owned();
    // An IPv6 address keeps its colons only inside brackets.
    let name = match host.strip_prefix('[') {
        Some(bracketed) => bracketed.split(']').next().unwrap_or_default().to_owned(),
        None => host.split(':').next().unwrap_or_default().to_owned(),
    };
    matches!(name.as_str(), "127.0.0.1" | "localhost" | "::1")
        && !host.to_lowercase().contains(".acerta.io")
}

// The guard that keeps these tests off a company broker runs without a broker: a URL that is not this
// machine is refused before a socket opens, an `*.acerta.io` host with it.
#[test]
fn only_a_loopback_url_is_accepted() {
    for url in [
        "http://127.0.0.1:18080",
        "http://localhost:8080",
        "http://[::1]:8080",
    ] {
        assert!(loopback(url), "{url}");
    }
    for url in [
        "http://pulsar.example.test:8080",
        "http://pulsar-proxy.prd.acerta.io",
        "http://10.0.0.5:8080",
        "http://[fd00::5]:8080",
        "not a url",
    ] {
        assert!(!loopback(url), "{url}");
    }
}

/// One topic of one test, created on construction and deleted on drop, by direct HTTP calls that
/// bypass the worker under test: the broker these tests run on is a scratch broker of your own.
struct TestTopic {
    agent: Agent,
    config: PulsarConfig,
    /// The topic as the admin API names it in a path.
    path: String,
}

impl TestTopic {
    fn new(config: &PulsarConfig, test: &str) -> Self {
        let topic = Self {
            agent: Agent::config_builder()
                .http_status_as_error(false)
                .build()
                .new_agent(),
            config: config.clone(),
            path: format!("persistent/public/default/osprey-test-{test}"),
        };
        topic.call("DELETE", "", None);
        // A 4.x broker takes the partition count as the body itself, not as a field of an object.
        let status = topic.call("PUT", "/partitions", Some("1"));
        assert_eq!(status, 204, "creating {}", topic.path);
        topic
    }

    /// Sends one `METHOD /admin/v2/<path><suffix>` request and returns its status.
    fn call(&self, method: &str, suffix: &str, body: Option<&str>) -> u16 {
        let mut builder = ureq::http::Request::builder().method(method).uri(format!(
            "{}/admin/v2/{}{suffix}",
            self.config.base_url, self.path
        ));
        if self.config.service_account() {
            let token = osprey::pulsar::token::mint(&self.agent, &self.config)
                .expect("a token to call with");
            builder = builder.header("Authorization", token.header());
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
}

impl Drop for TestTopic {
    fn drop(&mut self) {
        self.call("DELETE", "/partitions", None);
        self.call("DELETE", "", None);
    }
}

/// A worker connected to the broker, and the banner it reported.
fn connected(config: &PulsarConfig) -> (PulsarHandle, String) {
    let worker = spawn(|| {});
    worker
        .commands
        .send(PulsarCommand::Connect(config.clone()))
        .unwrap();
    let banner = match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
        Event::Connected { server } => server,
        other => panic!("connecting failed: {other:?}"),
    };
    assert!(matches!(
        worker.events.recv_timeout(ANSWER_WITHIN).unwrap(),
        Event::ContextChanged(_)
    ));
    (worker, banner)
}

/// Runs `script` as one query and returns its events, which end in `QueryDone` or `QueryFailed`.
fn run(worker: &PulsarHandle, script: &str) -> Vec<Event> {
    worker
        .commands
        .send(PulsarCommand::Execute {
            query_id: 1,
            script: script.to_owned(),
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

/// The cells of `script`'s answer, row by row; panics when the broker or the gate refused it.
fn rows_of(worker: &PulsarHandle, script: &str) -> Vec<Vec<String>> {
    let events = run(worker, script);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::QueryFailed { .. })),
        "{script}: {events:?}"
    );
    let Some(Event::Rows { rows, .. }) =
        events.into_iter().find(|e| matches!(e, Event::Rows { .. }))
    else {
        return Vec::new();
    };
    (0..rows.row_count())
        .map(|row| {
            (0..rows.columns().len())
                .map(|column| rows.cell(row, column).unwrap_or_default().to_owned())
                .collect()
        })
        .collect()
}

/// The first column of `script`'s answer.
fn first_column(worker: &PulsarHandle, script: &str) -> Vec<String> {
    rows_of(worker, script)
        .into_iter()
        .map(|row| row.first().cloned().unwrap_or_default())
        .collect()
}

// The status bar has to show the broker's version, not a bare engine name.
#[test]
#[ignore]
fn connect_shows_the_broker_version() {
    let Some(config) = live_broker() else { return };
    let (_worker, banner) = connected(&config);
    let version = banner.strip_prefix("Pulsar ").expect("a Pulsar banner");
    let major = version.split('.').next().unwrap_or_default();
    assert!(
        !major.is_empty() && major.chars().all(|c| c.is_ascii_digit()) && version.contains('.'),
        "{banner}: a version, not a hostname"
    );
}

// A query on the allow list comes back as one row per entry of the broker's answer.
#[test]
#[ignore]
fn a_query_lists_the_tenants_and_namespaces() {
    let Some(config) = live_broker() else { return };
    let (worker, _) = connected(&config);
    let tenants = first_column(&worker, "GET /admin/v2/tenants");
    assert!(tenants.contains(&"public".to_owned()), "{tenants:?}");

    let namespaces = first_column(&worker, "GET /admin/v2/namespaces/public");
    assert!(
        namespaces.iter().any(|name| name == "public/default"),
        "{namespaces:?}"
    );
}

// A write is refused before a byte of it reaches the broker: the broker answers the same read
// afterwards as before.
#[test]
#[ignore]
fn a_write_is_refused_before_it_reaches_the_broker() {
    let Some(config) = live_broker() else { return };
    let (worker, _) = connected(&config);
    let read = "GET /admin/v2/namespaces/public/default/permissions";
    let before = rows_of(&worker, read);
    let events = run(
        &worker,
        "PUT /admin/v2/namespaces/public/default/permissions",
    );
    assert!(
        matches!(&events[..], [Event::QueryFailed { message, .. }]
            if message.starts_with("read-only connection")),
        "{events:?}"
    );
    assert_eq!(
        rows_of(&worker, read),
        before,
        "the permissions are unchanged"
    );
}

// A path, a version or a query parameter off the allow list never reaches the broker, and says why
// it was refused.
#[test]
#[ignore]
fn everything_off_the_allow_list_is_refused() {
    let Some(config) = live_broker() else { return };
    let (worker, _) = connected(&config);
    for script in [
        "GET /admin/v2/clusters",
        "GET /admin/v3/tenants",
        "GET /admin/v2/persistent/public/default/subscription",
        "GET /admin/v2/persistent/public/default?authoritative=true",
        "GET /admin/v2/persistent/public/default?getPreciseBacklog=true",
        "GET /admin/v2/persistent/public/default?checkAllowAutoCreation=true",
        "GET /admin/v2/namespaces/public/default/policies/policies",
        "GET /lookup/v2/topic/persistent/public/default/anything",
    ] {
        let events = run(&worker, script);
        assert!(
            matches!(&events[..], [Event::QueryFailed { message, .. }]
                if message.starts_with("read-only connection")),
            "{script}: {events:?}"
        );
    }
}

// A topic list comes back as one row per topic, and a topic's metadata and stats as leaf rows.
#[test]
#[ignore]
fn a_topic_list_and_its_stats_are_shaped_into_rows() {
    let Some(config) = live_broker() else { return };
    let topic = TestTopic::new(&config, "shape");
    let (worker, _) = connected(&config);

    // A partitioned topic is listed as its partitions, with the broker's own `persistent://` scheme.
    let topics = first_column(&worker, "GET /admin/v2/persistent/public/default");
    assert!(
        topics.iter().any(|name| name.contains("osprey-test-shape")),
        "{topics:?}"
    );

    let metadata = rows_of(&worker, &format!("GET /admin/v2/{}/partitions", topic.path));
    assert!(
        metadata
            .iter()
            .any(|row| row[0] == "partitions" && row[1] == "1"),
        "{metadata:?}"
    );

    // Stats and subscriptions are asked of the partition the broker lists: a partitioned topic's own
    // name has no stats of its own.
    let partition = topics
        .iter()
        .find(|name| name.contains("osprey-test-shape"))
        .expect("the test topic is listed")
        .trim_start_matches("persistent://")
        .to_owned();
    let stats = rows_of(
        &worker,
        &format!("GET /admin/v2/persistent/{partition}/stats"),
    );
    assert!(
        stats.iter().any(|row| row[0] == "msgRateIn")
            && stats.iter().any(|row| row[0] == "ownerBroker"),
        "{stats:?}"
    );

    // The subscription list of a topic nobody subscribed to answers empty, not as a failed query.
    let events = run(
        &worker,
        &format!("GET /admin/v2/persistent/{partition}/subscriptions"),
    );
    assert!(
        matches!(events.last(), Some(Event::QueryDone { .. })),
        "{events:?}"
    );
}

// Test connection to a broker shows its version.
#[test]
#[ignore]
fn test_connection_shows_the_version() {
    use osprey::conn::probe::test_connection;

    let url = std::env::var("PULSAR_TEST_URL").unwrap_or_default();
    if url.is_empty() {
        return;
    }
    assert!(loopback(&url), "PULSAR_TEST_URL names {url}");
    let line = test_connection(
        Kind::Pulsar,
        &ConnConfig {
            host: url,
            read_only: true,
            ..ConnConfig::default()
        },
    )
    .expect("the test broker answers");
    assert!(line.starts_with("Connected: Pulsar "), "{line}");
}

/// A service account that can mint a token for this broker, or `None` when the environment names
/// none. Its issuer is held to the same loopback rule as the broker itself.
fn live_service_account() -> Option<PulsarConfig> {
    let mut config = live_broker()?;
    let issuer = std::env::var("PULSAR_TEST_ISSUER").ok()?;
    assert!(
        loopback(&issuer),
        "PULSAR_TEST_ISSUER names {issuer}: these tests only mint at an issuer on this machine"
    );
    config.issuer_url = issuer;
    config.client_id = std::env::var("PULSAR_TEST_CLIENT_ID").ok()?;
    config.client_secret = std::env::var("PULSAR_TEST_CLIENT_SECRET").ok()?;
    let audience = std::env::var("PULSAR_TEST_AUDIENCE").unwrap_or_default();
    if !audience.is_empty() {
        config.audience = audience;
    }
    Some(config)
}

// Against a broker that wants a token, a service account gets in and an anonymous profile is
// refused as unauthenticated — never as a keychain problem. Skipped when no issuer is named.
#[test]
#[ignore]
fn a_service_account_mints_at_the_issuer_and_gets_in() {
    let Some(config) = live_service_account() else {
        return;
    };
    let (worker, banner) = connected(&config);
    assert!(banner.starts_with("Pulsar "), "{banner}");
    let tenants = first_column(&worker, "GET /admin/v2/tenants");
    assert!(!tenants.is_empty(), "the minted token listed nothing");

    let mut anonymous = config;
    anonymous.issuer_url.clear();
    let worker = spawn(|| {});
    worker
        .commands
        .send(PulsarCommand::Connect(anonymous))
        .unwrap();
    match worker.events.recv_timeout(ANSWER_WITHIN).unwrap() {
        Event::Connected { .. } => {}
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
