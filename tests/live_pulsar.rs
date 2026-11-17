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
    /// The partitions the topic is split over; 0 for one the broker keeps whole.
    partitions: u32,
}

impl TestTopic {
    fn new(config: &PulsarConfig, test: &str, partitions: u32) -> Self {
        let topic = Self {
            agent: Agent::config_builder()
                .http_status_as_error(false)
                .build()
                .new_agent(),
            config: config.clone(),
            path: format!("persistent/public/default/osprey-test-{test}"),
            partitions,
        };
        topic.call("DELETE", "", None);
        if partitions == 0 {
            // A whole topic is created by the metadata call itself: there is no count to put.
            let status = topic.call("PUT", "", None);
            assert_eq!(status, 204, "creating {}", topic.path);
            return topic;
        }
        // A 4.x broker takes the partition count as the body itself, not as a field of an object.
        let status = topic.call("PUT", "/partitions", Some(&partitions.to_string()));
        assert_eq!(status, 204, "creating {}", topic.path);
        topic
    }

    /// Gives the topic a subscription, by the one broker call that makes a cursor appear: the peek
    /// of a subscription that does not exist yet creates it. Osprey itself never peeks.
    fn subscribe(&self, cursor: &str) {
        for at in self.readable() {
            let peeked = self.call_at(
                &at,
                "GET",
                &format!("/subscription/{cursor}/position/1"),
                None,
            );
            assert!(peeked == 200 || peeked == 404, "peeking {cursor}: {peeked}");
            let listed = self.call_at(&at, "GET", "/subscriptions", None);
            assert_eq!(listed, 200, "the cursors of {at}");
        }
    }

    /// The topics the broker reads this one under: itself when it is whole, one per part when it
    /// is split - a partitioned topic is only read partition by partition.
    fn readable(&self) -> Vec<String> {
        if self.partitions == 0 {
            return vec![self.path.clone()];
        }
        (0..self.partitions)
            .map(|part| format!("{}-partition-{part}", self.path))
            .collect()
    }

    /// Puts `count` messages on the topic by the broker's own produce endpoint, which is not an
    /// admin path and is never reached by Osprey: a backlog is only there once messages were sent.
    fn publish(&self, count: u32) {
        let path = self.path.clone();
        self.publish_to(&path, count);
    }

    /// Puts `count` messages on a topic of the broker's own naming: the whole topic, or one of its
    /// parts, so a test knows what each part holds.
    fn publish_to(&self, path: &str, count: u32) {
        let body = format!(
            "{{\"messages\":[{}]}}",
            vec![r#"{"payload":"bXNn"}"#; count as usize].join(",")
        );
        let status = self.post(&format!("/topics/{path}"), &body);
        assert_eq!(status, 200, "publishing to {path}");
    }

    /// Puts `payloads` on the topic exactly as the broker will hold them: a test that greps a
    /// payload or reads it as JSON names the bytes it wants back.
    fn publish_payloads(&self, payloads: &[&str]) {
        let body = format!(
            "{{\"messages\":[{}]}}",
            payloads
                .iter()
                .map(|payload| format!(
                    "{{\"payload\":{}}}",
                    serde_json::to_string(payload).expect("a payload that is text")
                ))
                .collect::<Vec<_>>()
                .join(",")
        );
        let path = self.path.clone();
        let status = self.post(&format!("/topics/{path}"), &body);
        assert_eq!(status, 200, "publishing to {path}");
    }

    /// Puts `count` messages on the topic, each with a partition key of its own: the broker spreads
    /// them over the parts of a topic it split, which is how a test knows every part holds some.
    fn publish_spread(&self, count: u32) {
        let body = format!(
            "{{\"messages\":[{}]}}",
            (0..count)
                .map(|n| format!(r#"{{"payload":"bXNn","partitionKey":"osprey-{n}"}}"#))
                .collect::<Vec<_>>()
                .join(",")
        );
        let path = self.path.clone();
        let status = self.post(&format!("/topics/{path}"), &body);
        assert_eq!(status, 200, "publishing to {path}");
    }

    /// The topic as the object tree names it: without the `persistent/` an admin path starts with.
    fn topic(&self) -> String {
        self.path.trim_start_matches("persistent/").to_owned()
    }

    /// Gives the topic a schema by the broker's own admin call: Osprey only reads schemas, so a test
    /// that wants one puts it on the broker itself. The definition goes under `schema`, the field a
    /// 4.x broker reads it from, and the schema endpoint names the topic without its `persistent/`.
    fn upload_schema(&self, kind: &str, definition: &str) {
        let body = format!(
            "{{\"type\":{:?},\"schema\":{}}}",
            kind,
            serde_json::to_string(definition).expect("a definition that is text")
        );
        let mut builder = ureq::http::Request::builder().method("POST").uri(format!(
            "{}/admin/v2/schemas/{}/schema",
            self.config.base_url,
            self.topic()
        ));
        if self.config.service_account() {
            let token = osprey::pulsar::token::mint(&self.agent, &self.config)
                .expect("a token to call with");
            builder = builder.header("Authorization", token.header());
        }
        let response = self
            .agent
            .run(
                builder
                    .header("Content-Type", "application/json")
                    .body(body)
                    .expect("a request"),
            )
            .expect("an answer from the broker");
        let status = response.status().as_u16();
        let answer = response
            .into_body()
            .with_config()
            .limit(4096)
            .read_to_string()
            .unwrap_or_default();
        assert_eq!(
            status, 200,
            "giving {} a {kind} schema: {answer}",
            self.path
        );
    }

    /// Sends one `METHOD /admin/v2/<path><suffix>` request and returns its status.
    fn call(&self, method: &str, suffix: &str, body: Option<&str>) -> u16 {
        let path = self.path.clone();
        self.call_at(&path, method, suffix, body)
    }

    /// Sends one `METHOD /admin/v2/<path><suffix>` request against `path` and returns its status.
    fn call_at(&self, path: &str, method: &str, suffix: &str, body: Option<&str>) -> u16 {
        let mut builder = ureq::http::Request::builder().method(method).uri(format!(
            "{}/admin/v2/{}{suffix}",
            self.config.base_url, path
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

    /// Sends one `POST <url>` of the broker's own API, outside the admin paths, and returns its
    /// status.
    fn post(&self, url: &str, body: &str) -> u16 {
        let mut builder = ureq::http::Request::builder()
            .method("POST")
            .uri(format!("{}{url}", self.config.base_url));
        if self.config.service_account() {
            let token = osprey::pulsar::token::mint(&self.agent, &self.config)
                .expect("a token to call with");
            builder = builder.header("Authorization", token.header());
        }
        let response = self.agent.run(
            builder
                .header("Content-Type", "application/json")
                .body(body.to_owned())
                .unwrap(),
        );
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
    let topic = TestTopic::new(&config, "shape", 1);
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

/// The topic tree driven against the real broker: what it lists is what the broker holds, and what
/// it paints is what the listing said.
mod tree_walk {
    use super::*;
    use osprey::pulsar::tree::TopicNode;
    use osprey::ui::icons;
    use osprey::ui::topic_tree::{TopicTree, TopicTreeAction};

    /// What one frame of the tree did: the actions it set off, and the text it painted where.
    struct Drawn {
        actions: Vec<TopicTreeAction>,
        painted: Vec<(String, egui::Rect)>,
    }

    impl Drawn {
        /// The text the tree painted this frame, in the order it painted it.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// True when some row contains `wanted`.
        fn has(&self, wanted: &str) -> bool {
            self.painted.iter().any(|(text, _)| text.contains(wanted))
        }

        /// The centre of the expand caret on the row of `wanted`.
        fn caret_of(&self, wanted: &str) -> egui::Pos2 {
            let row = self
                .painted
                .iter()
                .find(|(text, _)| text.contains(wanted))
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
                .1;
            self.painted
                .iter()
                .find(|(text, rect)| {
                    text == icons::CARET_RIGHT && (rect.center().y - row.center().y).abs() < 4.0
                })
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("{wanted} has a caret: {:?}", self.texts()))
        }

        /// The nodes this frame asked the broker about, with the id each went out under.
        fn asks(&self) -> Vec<(u64, TopicNode)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TopicTreeAction::Send(PulsarCommand::List { request_id, node }) => {
                        Some((*request_id, node.clone()))
                    }
                    TopicTreeAction::Send(_) | TopicTreeAction::Open(_) => None,
                })
                .collect()
        }
    }

    /// A context that draws at once: no animation to wait for.
    fn ctx_without_animation() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.global_style_mut(|style| style.animation_time = 0.0);
        ctx
    }

    /// One frame of the tree in `ctx`, with `events` as its only input.
    fn frame(tree: &mut TopicTree, ctx: &egui::Context, events: Vec<egui::Event>) -> Drawn {
        let mut actions = Vec::new();
        let mut roots: Vec<PulsarCommand> = Vec::new();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(520.0, 900.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                actions = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        roots.extend(tree.request(""));
                        tree.show(ui)
                    })
                    .inner
            },
        );
        let painted = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    clipped.shape.visual_bounding_rect(),
                )),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        actions.extend(roots.into_iter().map(TopicTreeAction::Send));
        Drawn { actions, painted }
    }

    /// A press and a release of the primary button at `pos`.
    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        let pressed = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        vec![pressed(true), pressed(false)]
    }

    /// Draws a frame, answers every ask it set off with the worker, and returns the next frame.
    fn step(
        tree: &mut TopicTree,
        worker: &PulsarHandle,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let asked = frame(tree, ctx, events);
        for (request_id, node) in asked.asks() {
            worker
                .commands
                .send(PulsarCommand::List {
                    request_id,
                    node: node.clone(),
                })
                .expect("the ask reaches the thread");
            let event = loop {
                let event = worker
                    .events
                    .recv_timeout(ANSWER_WITHIN)
                    .expect("an answer from the broker");
                if matches!(
                    event,
                    Event::PulsarListed { .. } | Event::PulsarListFailed { .. }
                ) {
                    break event;
                }
            };
            match &event {
                Event::PulsarListed { node: answered, .. } => assert_eq!(answered, &node),
                Event::PulsarListFailed { message, .. } => panic!("{node:?}: {message}"),
                _ => unreachable!(),
            }
            assert!(tree.apply(&event), "the tree awaits the answer of {node:?}");
        }
        frame(tree, ctx, Vec::new())
    }

    // the tree of a live broker walks tenant, namespace, topic and cursor, and paints what the
    // broker itself says: the partition count of a partitioned topic, the backlog of a cursor.
    #[test]
    #[ignore]
    fn the_tree_lists_the_topics_and_cursors_the_broker_holds() {
        let Some(config) = live_broker() else { return };
        let _orders = TestTopic::new(&config, "orders", 3);
        let audit = TestTopic::new(&config, "audit", 1);
        audit.subscribe("s1");
        let (worker, _) = connected(&config);

        let ctx = ctx_without_animation();
        let mut tree = TopicTree::new();

        let drawn = step(&mut tree, &worker, &ctx, Vec::new());
        assert!(
            drawn.has("public"),
            "the broker's tenants: {:?}",
            drawn.texts()
        );

        let drawn = step(&mut tree, &worker, &ctx, click_at(drawn.caret_of("public")));
        assert!(
            drawn.has("default"),
            "the namespaces of public: {:?}",
            drawn.texts()
        );

        let drawn = step(
            &mut tree,
            &worker,
            &ctx,
            click_at(drawn.caret_of("default")),
        );
        assert!(
            drawn.has("orders"),
            "the topics of public/default: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.has("audit"),
            "the topics of public/default: {:?}",
            drawn.texts()
        );

        let drawn = step(
            &mut tree,
            &worker,
            &ctx,
            click_at(drawn.caret_of("osprey-test-orders")),
        );
        assert!(
            drawn.texts().iter().any(|t| t.contains("3 parts")),
            "a partitioned topic says how many parts it has: {:?}",
            drawn.texts()
        );

        let drawn = step(
            &mut tree,
            &worker,
            &ctx,
            click_at(drawn.caret_of("osprey-test-audit")),
        );
        assert!(
            drawn.has("s1"),
            "the cursor of the topic: {:?}",
            drawn.texts()
        );
        assert!(
            drawn
                .texts()
                .iter()
                .any(|t| t.contains("backlog") && t.contains("consumers 0")),
            "the cursor's backlog and consumers: {:?}",
            drawn.texts()
        );
    }
}

// The topic page against the real broker: one stats read for the topic, the figures the broker sums
// for itself, and the page painted out of them.
mod topic_page {
    use super::*;
    use osprey::pulsar::messages::{Ask, DEFAULT_MESSAGES, Filter};
    use osprey::pulsar::schema::Schema;
    use osprey::pulsar::tree::TopicStats;
    use osprey::ui::icons;
    use osprey::ui::tabs::TopicTab;
    use osprey::ui::topic_view::{self, Decoded, TopicPage};

    /// The figures the page reads for `topic`: the one stats command the app sends, answered by the
    /// broker.
    pub(super) fn page_stats(worker: &PulsarHandle, topic: &str, partitioned: bool) -> TopicStats {
        worker
            .commands
            .send(PulsarCommand::Stats {
                query_id: 1,
                topic: topic.to_owned(),
                partitioned,
            })
            .expect("the ask reaches the thread");
        loop {
            let event = worker
                .events
                .recv_timeout(ANSWER_WITHIN)
                .expect("an answer from the broker");
            match event {
                Event::PulsarStats { stats, .. } => return stats,
                Event::QueryFailed { message, .. } => panic!("{topic}: {message}"),
                _ => {}
            }
        }
    }

    /// The text one frame of the page of `tab` paints.
    pub(super) fn painted(tab: &TopicTab) -> Vec<String> {
        let ctx = egui::Context::default();
        let mut tab = tab.clone();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            topic_view::show(ui, &mut tab, false);
        });
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// The page of `topic` as the app would open it on the broker's figures.
    pub(super) fn tab(topic: &str, partitioned: bool, stats: TopicStats) -> TopicTab {
        TopicTab {
            topic: topic.to_owned(),
            partitioned,
            page: TopicPage::Overview,
            stats: Some(stats),
            ask: Ask::default(),
            count: DEFAULT_MESSAGES,
            from: "2026-11-17 07:00:00".to_owned(),
            grep: String::new(),
            messages: Vec::new(),
            selected: None,
            filter: Filter::default(),
            schema: Schema::default(),
            decoded: Decoded::default(),
        }
    }

    // a whole topic's page lists the cursor the test made and the backlog the test published, and
    // marks the cursor that has messages waiting and nobody reading them.
    #[test]
    #[ignore]
    fn the_topic_page_lists_its_cursor_and_marks_the_one_nobody_reads() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "page", 0);
        topic.subscribe("s1");
        topic.publish(5);
        let (worker, _) = connected(&config);

        let stats = page_stats(&worker, &topic.topic(), false);
        assert_eq!(stats.partitions, 0, "the broker keeps this topic whole");
        assert!(stats.read_at > 0, "the page dates its figures");
        let cursor = stats
            .subscriptions
            .iter()
            .find(|held| held.name == "s1")
            .unwrap_or_else(|| panic!("s1 is a subscription: {:?}", stats.subscriptions));
        assert_eq!(cursor.backlog, 5, "the messages the test published");
        assert_eq!(cursor.consumers, 0, "nobody reads them");
        assert!(
            stats.subscriptions.iter().all(|held| !held.kind.is_empty()),
            "the broker names each cursor's type: {:?}",
            stats.subscriptions
        );

        let drawn = painted(&tab(&topic.topic(), false, stats));
        for wanted in ["s1", "0", "5"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not in the page: {drawn:?}"
            );
        }
        assert!(
            drawn.iter().any(|text| text == icons::WARNING),
            "a backlog nobody reads is marked: {drawn:?}"
        );
    }

    // a topic split over three partitions shows three partitions and the figures of all three at
    // once: nine messages published to the topic, and one read of it answers nine.
    #[test]
    #[ignore]
    fn a_partitioned_topic_page_shows_its_parts_and_their_sum() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "parts", 3);
        topic.subscribe("s1");
        topic.publish(9);
        let (worker, _) = connected(&config);

        let stats = page_stats(&worker, &topic.topic(), true);
        assert_eq!(stats.partitions, 3, "one entry per partition");
        assert_eq!(
            stats.backlog, 9,
            "what waits in all three parts, not in the one the broker answers first"
        );

        let drawn = painted(&tab(&topic.topic(), true, stats));
        assert!(
            drawn.iter().any(|text| text == "3 partitions"),
            "the page names the partition count: {drawn:?}"
        );
    }
}

// A topic's messages, walked off the broker itself: what a walk returns, in what order, where it
// stops, and what a stopped walk keeps.
mod topic_messages {
    use super::*;
    use osprey::pulsar::messages::{Ask, Message};
    use std::sync::atomic::Ordering;

    /// The payload the broker keeps for a message the test publishes: the produce endpoint stores
    /// the text it is given, so this is what a walk reads back.
    const PAYLOAD: &str = "bXNn";

    /// Walks `topic` with `ask` and returns the messages it read, in the order they arrived, with
    /// the event the walk ended on.
    pub(super) fn walk(
        worker: &PulsarHandle,
        topic: &str,
        partitioned: bool,
        ask: Ask,
    ) -> (Vec<Message>, Event) {
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: topic.to_owned(),
                partitioned,
                ask,
            })
            .unwrap();
        let mut messages = Vec::new();
        loop {
            let event = worker
                .events
                .recv_timeout(ANSWER_WITHIN)
                .expect("an answer");
            match event {
                Event::PulsarMessage { message, .. } => messages.push(message),
                Event::QueryDone { .. } | Event::QueryFailed { .. } => return (messages, event),
                other => panic!("a walk sends its messages and its end: {other:?}"),
            }
        }
    }

    /// The ids a walk read, in the order it read them.
    pub(super) fn ids(messages: &[Message]) -> Vec<String> {
        messages.iter().map(|message| message.id.clone()).collect()
    }

    /// Whether `ids` rise from one to the next.
    fn rising(ids: &[String]) -> bool {
        ids.windows(2).all(|pair| {
            let left: Vec<u64> = pair[0]
                .split(':')
                .filter_map(|part| part.parse().ok())
                .collect();
            let right: Vec<u64> = pair[1]
                .split(':')
                .filter_map(|part| part.parse().ok())
                .collect();
            left.len() == 2 && right.len() == 2 && (left[0], left[1]) < (right[0], right[1])
        })
    }

    // The newest messages of a topic are the last ones written to it, newest first: a walk that
    // starts at the newest position and counts on gives the page the messages the user just sent.
    #[test]
    #[ignore]
    fn the_latest_messages_of_a_topic_come_newest_first() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-latest", 0);
        topic.publish(5);
        let (worker, _) = connected(&config);

        let (all, end) = walk(&worker, &topic.topic(), false, Ask::Earliest(10));
        assert!(
            matches!(end, Event::QueryDone { total_rows: 5, .. }),
            "the whole topic: {end:?}"
        );
        assert!(rising(&ids(&all)), "oldest first: {:?}", ids(&all));

        let (latest, end) = walk(&worker, &topic.topic(), false, Ask::Latest(3));
        assert!(
            matches!(end, Event::QueryDone { total_rows: 3, .. }),
            "{end:?}"
        );
        assert_eq!(
            ids(&latest),
            [all[4].id.clone(), all[3].id.clone(), all[2].id.clone()],
            "the three newest, newest first"
        );
        for message in &latest {
            assert_eq!(
                String::from_utf8_lossy(&message.payload),
                PAYLOAD,
                "the payload comes off the wire: {message:?}"
            );
            assert!(
                message.published_at > 0,
                "the broker names when: {message:?}"
            );
        }
    }

    // A walk asked for more messages than the topic holds ends where the topic ends: a broker that
    // answers a position before the first message with an error is the end of the walk, and a page
    // that shows it as a failed read tells the user nothing read when everything there was read.
    #[test]
    #[ignore]
    fn a_walk_of_more_messages_than_the_topic_holds_ends_with_what_it_holds() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-short", 0);
        topic.publish(2);
        let (worker, _) = connected(&config);

        let (messages, end) = walk(&worker, &topic.topic(), false, Ask::Latest(10));
        assert_eq!(ids(&messages).len(), 2, "{end:?}");
        assert!(
            matches!(end, Event::QueryDone { total_rows: 2, .. }),
            "the end of the topic is not a failure: {end:?}"
        );
    }

    // A read from a time starts at the first message published at or after that time: a walk that
    // started at the oldest message of the topic would read a day of traffic to reach the minute the
    // user typed.
    #[test]
    #[ignore]
    fn a_walk_from_a_time_starts_at_the_message_at_that_time() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-from", 0);
        topic.publish(2);
        std::thread::sleep(Duration::from_millis(100));
        let at = chrono::Utc::now().timestamp_millis();
        topic.publish(3);
        let (worker, _) = connected(&config);

        let (before, _) = walk(&worker, &topic.topic(), false, Ask::Earliest(10));
        let (messages, end) = walk(&worker, &topic.topic(), false, Ask::From { at, count: 10 });
        assert!(
            matches!(end, Event::QueryDone { total_rows: 3, .. }),
            "{end:?}"
        );
        assert_eq!(
            ids(&messages),
            ids(&before[2..]),
            "the messages published after {at}, oldest first"
        );
        assert!(rising(&ids(&messages)), "{:?}", ids(&messages));
    }

    // A topic split over partitions holds no messages of its own: a walk of its name reads a topic
    // the broker answers with nothing, so it asks how many parts there are and reads each of them —
    // a part holding no messages ends that part's walk without failing the read of the whole topic.
    #[test]
    #[ignore]
    fn a_partitioned_topic_is_walked_over_its_parts() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-parts", 2);
        topic.publish_spread(6);
        let (worker, _) = connected(&config);

        let (messages, end) = walk(&worker, &topic.topic(), true, Ask::Earliest(2));
        assert!(matches!(end, Event::QueryDone { .. }), "{end:?}");

        let mut from_parts = Vec::new();
        for part in topic.readable() {
            let (held, part_end) = walk(
                &worker,
                part.trim_start_matches("persistent/"),
                false,
                Ask::Earliest(2),
            );
            assert!(
                matches!(part_end, Event::QueryDone { .. }),
                "reading {part} on its own: {part_end:?}"
            );
            from_parts.extend(held);
        }
        assert!(
            !from_parts.is_empty(),
            "the broker kept none of the messages the test published"
        );
        let mut walked = ids(&messages);
        walked.sort();
        let mut parts = ids(&from_parts);
        parts.sort();
        assert_eq!(
            walked, parts,
            "a walk of the topic reads what each of its parts holds"
        );
    }

    // Stop is honoured between two requests of a walk: the messages already read stay on the page
    // and the walk asks for no more — a walk that runs to its end after the user pressed Stop keeps
    // the page busy long after they gave up.
    #[test]
    #[ignore]
    fn stopping_a_walk_keeps_the_messages_already_read() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-stop", 0);
        topic.publish(40);
        let (worker, _) = connected(&config);
        worker
            .commands
            .send(PulsarCommand::Messages {
                query_id: 1,
                topic: topic.topic(),
                partitioned: false,
                ask: Ask::Latest(40),
            })
            .unwrap();

        let first = worker
            .events
            .recv_timeout(ANSWER_WITHIN)
            .expect("an answer");
        assert!(
            matches!(first, Event::PulsarMessage { .. }),
            "the first message of the walk: {first:?}"
        );
        worker.cancel.store(true, Ordering::Relaxed);

        let mut read = 1;
        let end = loop {
            let event = worker
                .events
                .recv_timeout(ANSWER_WITHIN)
                .expect("an answer");
            match event {
                Event::PulsarMessage { .. } => read += 1,
                Event::QueryDone { .. } | Event::QueryFailed { .. } => break event,
                other => panic!("a walk sends its messages and its end: {other:?}"),
            }
        };
        assert!(
            matches!(&end, Event::QueryFailed { message, .. } if message.contains("cancel")),
            "the walk stopped: {end:?}"
        );
        assert!(read < 40, "the walk stopped after {read} of 40 messages");
    }
}

// The page of a topic painted out of what a walk read off the broker: the newest messages first,
// the payload of the one picked as the JSON it is, and the grep box keeping one message.
mod topic_message_page {
    use super::topic_messages::walk;
    use super::topic_page::{page_stats, painted, tab};
    use super::*;
    use osprey::pulsar::messages::Ask;
    use osprey::ui::topic_view::TopicPage;

    // Five JSON messages go on the topic; the page reads the three newest and paints them newest
    // first, the payload of the one picked as a JSON tree, and the grep box keeps only the message
    // whose payload holds the text — a page that lists what the broker did not send, or greps the
    // message id instead of the payload, is a page a developer cannot trust.
    #[test]
    #[ignore]
    fn the_page_shows_the_newest_messages_and_grep_keeps_the_one_holding_it() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "messages-page", 0);
        topic.publish_payloads(&[
            r#"{"agreement":"agreement-40"}"#,
            r#"{"agreement":"agreement-41"}"#,
            r#"{"agreement":"agreement-42"}"#,
            r#"{"agreement":"agreement-43"}"#,
            r#"{"agreement":"agreement-44"}"#,
        ]);
        let (worker, _) = connected(&config);
        let name = topic.topic();

        let (messages, end) = walk(&worker, &name, false, Ask::Latest(3));
        assert!(
            matches!(end, Event::QueryDone { total_rows: 3, .. }),
            "{end:?}"
        );
        let payloads: Vec<String> = messages
            .iter()
            .map(|message| String::from_utf8_lossy(&message.payload).into_owned())
            .collect();
        assert_eq!(
            payloads,
            [
                r#"{"agreement":"agreement-44"}"#,
                r#"{"agreement":"agreement-43"}"#,
                r#"{"agreement":"agreement-42"}"#,
            ],
            "the three newest, newest first"
        );

        let mut page = tab(&name, false, page_stats(&worker, &name, false));
        page.page = TopicPage::Messages;
        page.messages = messages;
        page.selected = Some(0);
        let drawn = painted(&page);
        assert!(
            drawn.iter().any(|shown| shown == "agreement:"),
            "the payload of the picked message is drawn as a JSON tree: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|shown| shown == "\"agreement-44\""),
            "the tree names the value of the picked message: {drawn:?}"
        );

        page.grep = "agreement-42".to_owned();
        let drawn = painted(&page);
        let matched = page.messages[2].id.clone();
        assert!(
            drawn.contains(&matched),
            "the row of the message whose payload holds it stays: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|shown| shown == "\"agreement-42\""),
            "and the payload beside the list is that message's: {drawn:?}"
        );
        for message in page.messages.iter().filter(|held| held.id != matched) {
            assert!(
                !drawn.contains(&message.id),
                "the row of {} is gone under the grep: {drawn:?}",
                message.id
            );
        }
    }
}

// The schema of a topic, read off a broker the test gave one: what the Schema tab shows, what the
// messages of such a topic read as, and what a topic the broker holds no schema for answers.
mod topic_schema {
    use super::topic_page::{page_stats, painted, tab};
    use super::*;
    use osprey::pulsar::schema::{Schema, SchemaKind, TopicSchema};
    use osprey::ui::topic_view::TopicPage;

    /// The definition the test gives a topic: a JSON Schema for an object with one string field.
    const AGREEMENT: &str = r#"{"type":"object","properties":{"agreement":{"type":"string"}}}"#;

    /// The schema the worker reads for `topic`: the one command the page sends, answered by the
    /// broker.
    fn read_schema(worker: &PulsarHandle, topic: &str) -> Option<TopicSchema> {
        worker
            .commands
            .send(PulsarCommand::Schema {
                topic: topic.to_owned(),
            })
            .expect("the ask reaches the thread");
        loop {
            match worker
                .events
                .recv_timeout(ANSWER_WITHIN)
                .expect("an answer from the broker")
            {
                Event::PulsarSchema { schema, .. } => return schema,
                Event::PulsarSchemaFailed { message, .. } => panic!("{topic}: {message}"),
                _ => {}
            }
        }
    }

    // A topic the test gave a JSON schema: the read comes back with the kind and the definition the
    // broker holds, and the Schema tab shows them — a page that never asks for the schema, or asks a
    // path the broker refuses, shows a topic with no schema at all. The broker will not take messages
    // onto a topic that already carries an uploaded schema (its REST producer wants to add a STRING
    // schema of its own), so the payloads of a schema'd topic are shown by the unit tests.
    #[test]
    #[ignore]
    fn a_topic_with_a_json_schema_shows_its_kind_and_its_definition() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "schema", 0);
        topic.upload_schema("JSON", AGREEMENT);
        let (worker, _) = connected(&config);
        let name = topic.topic();

        let schema =
            read_schema(&worker, &name).expect("the broker holds the schema the test gave");
        assert_eq!(schema.topic, name);
        assert_eq!(schema.kind, SchemaKind::Json);
        assert!(
            schema.definition.contains("\"agreement\": {"),
            "the definition is put on lines: {}",
            schema.definition
        );

        let definition = schema.definition.clone();
        let mut page = tab(&name, false, page_stats(&worker, &name, false));
        page.page = TopicPage::Schema;
        page.schema = Schema::Held(schema);
        let drawn = painted(&page);
        for wanted in ["type", "JSON", "version", "0"] {
            assert!(
                drawn.iter().any(|shown| shown == wanted),
                "{wanted} is not on the Schema tab: {drawn:?}"
            );
        }
        assert!(
            drawn.iter().any(|shown| shown == &definition),
            "the Schema tab draws the definition the broker holds: {drawn:?}"
        );
    }

    // A topic the broker holds no schema for answers the read with a refusal: the page has to take
    // that as a topic without a schema and keep its payloads, not fail the read.
    #[test]
    #[ignore]
    fn a_topic_without_a_schema_is_answered_and_not_refused() {
        let Some(config) = live_broker() else { return };
        let topic = TestTopic::new(&config, "no-schema", 0);
        let (worker, _) = connected(&config);

        assert_eq!(
            read_schema(&worker, &topic.topic()),
            None,
            "the broker holds no schema for a topic the test just made"
        );
    }
}
