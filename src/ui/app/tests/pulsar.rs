use super::*;
use crate::pulsar::messages::{Ask, Message};
use crate::pulsar::protocol::PulsarCommand;
use crate::pulsar::schema::{Schema, SchemaKind, TopicSchema};
use crate::pulsar::tree::{Subscription, TopicAnswer, TopicNode, TopicStats};
use crate::ui::topic_tree::TopicTreeAction;
use crate::ui::topic_view::TopicPage;
use egui_kittest::kittest::Queryable;

/// The Pulsar profile a test connects: a service account on a plain-HTTP proxy, browsing one tenant.
fn pulsar_profile(id: i64) -> Profile {
    Profile {
        id: Some(id),
        folder: String::new(),
        name: "broker".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: "http://pulsar-proxy.example.test".to_owned(),
            port: 80,
            database: None,
            user: "ce-pulsar-dashboard-service".to_owned(),
            password: String::new(),
            trust_cert: false,
            encrypt: false,
            read_only: true,
            auth: Auth::Password,
            tenant: Some("acerta".to_owned()),
            namespace: Some("ce-calendar".to_owned()),
            issuer_url: Some("https://t-signin.example.test/am/oauth2".to_owned()),
            audience: None,
        },
        kind: Kind::Pulsar,
        color: None,
    }
}

/// What a fake Pulsar thread answers with: the commands it was sent, the channel to answer on, and
/// the flag its thread watches for a cancel.
type PulsarEnds = (Receiver<PulsarCommand>, Sender<Event>, Arc<AtomicBool>);

/// The fake Pulsar threads an app spawns: one per Pulsar connection it opens.
#[derive(Default)]
struct PulsarWorkers(Arc<Mutex<VecDeque<PulsarEnds>>>);

impl PulsarWorkers {
    /// The ends of the connection the app opened last; None when it opened none.
    fn last(&self) -> Option<PulsarEnds> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// An app on a store of its own whose Pulsar connections each get a fake Pulsar thread of their own.
fn app_on_pulsar_workers() -> (App, PulsarWorkers) {
    let store = Store::open_in_memory().expect("in memory store");
    seed_stored_profile(&store);
    let workers = PulsarWorkers::default();
    let queue = Arc::clone(&workers.0);
    let spawn_pulsar: Box<dyn FnMut() -> PulsarHandle> = Box::new(move || {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((sent, events, Arc::clone(&cancel)));
        PulsarHandle {
            commands,
            events: received,
            cancel,
        }
    });
    let app = App::with_worker(
        Spawners {
            worker: dead_spawner(),
            kv: dead_kv_spawner(),
            es: dead_es_spawner(),
            pulsar: spawn_pulsar,
        },
        ai_without_a_thread(),
        Some(store),
        None,
        fake_keychain(),
    );
    (app, workers)
}

// A Pulsar profile that opens on the SQL thread never connects, and one whose client secret stays
// in the credential store mints no token: its broker shows nothing.
#[test]
fn a_pulsar_profile_opens_on_a_pulsar_thread_with_its_scope_and_secret() {
    let (mut app, workers) = app_on_pulsar_workers();
    seed_password(41, "client-secret");
    let profile = pulsar_profile(41);
    save_profile(&mut app, &profile);
    app.connect(profile);

    let (sent, _events, _cancel) = workers
        .last()
        .expect("a Pulsar thread for the Pulsar profile");
    let Ok(PulsarCommand::Connect(cfg)) = sent.try_recv() else {
        panic!("a Pulsar connection starts with Connect");
    };
    assert_eq!(cfg.base_url, "http://pulsar-proxy.example.test");
    assert_eq!(cfg.tenant, "acerta", "the tenant the profile browses");
    assert_eq!(cfg.namespace, "ce-calendar", "and its namespace");
    assert_eq!(
        cfg.issuer_url, "https://t-signin.example.test/am/oauth2",
        "where its token is minted"
    );
    assert_eq!(cfg.client_id, "ce-pulsar-dashboard-service");
    assert_eq!(
        cfg.client_secret, "client-secret",
        "the secret comes from the credential store"
    );
    assert_eq!(cfg.audience, "pulsar", "the audience left empty asks for");
}

// A broker browsed without a service account must connect on a machine whose keychain cannot be read,
// and must not carry the secret of an earlier profile: an issuer left over makes the thread mint a
// token for a broker that wants none.
#[test]
fn a_pulsar_profile_without_a_service_account_mints_nothing() {
    let (mut app, workers) = app_on_pulsar_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(4207);
    seed_password(4207, "stale");
    let mut profile = pulsar_profile(4207);
    profile.cfg.auth = Auth::None;
    save_profile(&mut app, &profile);
    app.session_passwords.insert(4207, "typed".to_owned());
    app.connect(profile);

    assert!(app.password_prompt.is_none(), "nothing is asked");
    assert!(app.profile_error.is_none(), "no keychain error is shown");
    let (sent, _events, _cancel) = workers.last().expect("the profile connects");
    let Ok(PulsarCommand::Connect(cfg)) = sent.try_recv() else {
        panic!("a Pulsar connection starts with Connect");
    };
    assert!(cfg.issuer_url.is_empty(), "no issuer, no minting");
    assert!(cfg.client_secret.is_empty(), "no secret reaches the thread");
}

// An audience the profile typed has to reach the minting: a broker refuses a token minted for the
// audience of another realm.
#[test]
fn a_pulsar_profile_audience_reaches_the_thread() {
    let (mut app, workers) = app_on_pulsar_workers();
    seed_password(43, "client-secret");
    let mut profile = pulsar_profile(43);
    profile.cfg.audience = Some("pulsar-tst".to_owned());
    save_profile(&mut app, &profile);
    app.connect(profile);

    let (sent, _events, _cancel) = workers.last().expect("the profile connects");
    let Ok(PulsarCommand::Connect(cfg)) = sent.try_recv() else {
        panic!("a Pulsar connection starts with Connect");
    };
    assert_eq!(cfg.audience, "pulsar-tst");
}

// Disconnect and cancel routed to another engine's handle are dropped: the broker stays connected and
// its query keeps running while the window says both stopped.
#[test]
fn disconnect_and_cancel_reach_the_pulsar_thread() {
    let (mut app, workers) = app_on_pulsar_workers();
    seed_password(44, "client-secret");
    let profile = pulsar_profile(44);
    save_profile(&mut app, &profile);
    app.connect(profile);
    let (sent, events, cancel) = workers.last().expect("the Pulsar thread of the connection");
    events
        .send(Event::Connected {
            server: "Pulsar 4.0.4".to_owned(),
        })
        .expect("the connected answer");
    events
        .send(Event::ContextChanged(DbKey {
            server_name: "http://pulsar-proxy.example.test".to_owned(),
            database: "acerta/ce-calendar".to_owned(),
        }))
        .expect("the scope answer");
    app.drain_events();

    app.run("GET /admin/v2/tenants".to_owned());
    assert!(
        sent.try_iter()
            .any(|command| matches!(command, PulsarCommand::Execute { .. })),
        "the query goes to the Pulsar thread"
    );
    app.request_cancel();
    assert!(
        cancel.load(Ordering::Relaxed),
        "the request is asked to stop"
    );

    app.disconnect_link(44);
    assert!(
        sent.try_iter()
            .any(|command| matches!(command, PulsarCommand::Disconnect)),
        "the Pulsar thread is asked to hang up"
    );
    assert!(app.link_index(44).is_none(), "the link is gone");
}

// A Pulsar profile's tree has to ask its own thread, rooted at the tenant and namespace the profile
// browses, and take the answer back into that tree: an ask that never leaves the app or an answer
// filed under another engine leaves the broker browsed by nobody.
#[test]
fn the_topic_tree_asks_its_thread_for_its_scope_and_lists_what_it_answers() {
    let (mut app, workers) = app_on_pulsar_workers();
    seed_password(45, "client-secret");
    let profile = pulsar_profile(45);
    save_profile(&mut app, &profile);
    app.connect(profile);
    let (sent, events, _cancel) = workers.last().expect("the Pulsar thread of the connection");
    events
        .send(Event::Connected {
            server: "Pulsar 4.0.4".to_owned(),
        })
        .expect("the connected answer");
    events
        .send(Event::ContextChanged(DbKey {
            server_name: "http://pulsar-proxy.example.test".to_owned(),
            database: "acerta/ce-calendar".to_owned(),
        }))
        .expect("the scope answer");
    app.drain_events();

    frame(&mut app, &egui::Context::default(), Vec::new());
    let Some(PulsarCommand::List { request_id, node }) = sent
        .try_iter()
        .find(|command| matches!(command, PulsarCommand::List { .. }))
    else {
        panic!("the topic tree asks its broker for its topics");
    };
    assert_eq!(
        node,
        TopicNode::Topics {
            tenant: "acerta".to_owned(),
            namespace: "ce-calendar".to_owned(),
        },
        "the tree roots at the scope the profile browses"
    );

    events
        .send(Event::PulsarListed {
            request_id,
            node,
            answer: TopicAnswer::Children(vec![Item {
                name: "calendar-timespend".to_owned(),
                detail: "partitioned".to_owned(),
            }]),
        })
        .expect("the listing answer");
    app.drain_events();

    let drawn = texts(|ui| app.show_panels(ui));
    assert!(
        drawn
            .iter()
            .any(|shown| shown.contains("calendar-timespend")),
        "the topic hangs under its profile: {drawn:?}"
    );
}
/// A Pulsar connection the app has opened, with the ends of its fake thread.
fn open_pulsar(app: &mut App, workers: &PulsarWorkers, id: i64) -> PulsarEnds {
    seed_password(id, "client-secret");
    let profile = pulsar_profile(id);
    save_profile(app, &profile);
    app.connect(profile);
    let ends = workers
        .last()
        .expect("a Pulsar thread for the Pulsar profile");
    ends.1
        .send(Event::Connected {
            server: "Pulsar 4.0.4".to_owned(),
        })
        .expect("the connected answer");
    ends.1
        .send(Event::ContextChanged(DbKey {
            server_name: "http://pulsar-proxy.example.test".to_owned(),
            database: "acerta/ce-calendar".to_owned(),
        }))
        .expect("the scope answer");
    app.drain_events();
    ends
}

/// The topics the tree of the open connection lists, as the broker answered them.
fn list_topics(
    app: &mut App,
    sent: &Receiver<PulsarCommand>,
    events: &Sender<Event>,
    topics: &[(&str, &str)],
) {
    frame(app, &egui::Context::default(), Vec::new());
    let Some(PulsarCommand::List { request_id, node }) = sent
        .try_iter()
        .find(|command| matches!(command, PulsarCommand::List { .. }))
    else {
        panic!("the topic tree asks its broker for its topics");
    };
    events
        .send(Event::PulsarListed {
            request_id,
            node,
            answer: TopicAnswer::Children(
                topics
                    .iter()
                    .map(|(name, detail)| Item {
                        name: (*name).to_owned(),
                        detail: (*detail).to_owned(),
                    })
                    .collect(),
            ),
        })
        .expect("the listing answer");
    app.drain_events();
}

/// Opens the page of `topic` the way the tree does: a click on its row.
fn open_topic(app: &mut App, profile_id: i64, topic: &str) {
    app.apply_tree_action(TreeAction::Tree {
        profile_id,
        ask: TreeAsk::Topics(TopicTreeAction::Open(topic.to_owned())),
    });
}

/// The stats reads that went out to the broker since the last look: what each asked for, and
/// whether it asked as a topic split over partitions.
fn stats_reads(sent: &Receiver<PulsarCommand>) -> Vec<(u64, String, bool)> {
    sent.try_iter()
        .filter_map(|command| match command {
            PulsarCommand::Stats {
                query_id,
                topic,
                partitioned,
            } => Some((query_id, topic, partitioned)),
            _ => None,
        })
        .collect()
}

/// The message reads that went out to the broker since the last look, each with what it asked for.
fn message_reads(sent: &Receiver<PulsarCommand>) -> Vec<(u64, String, Ask)> {
    sent.try_iter()
        .filter_map(|command| match command {
            PulsarCommand::Messages {
                query_id,
                topic,
                ask,
                ..
            } => Some((query_id, topic, ask)),
            _ => None,
        })
        .collect()
}

/// The schema reads that went out to the broker since the last look: the topic each asked for.
fn schema_reads(sent: &Receiver<PulsarCommand>) -> Vec<String> {
    sent.try_iter()
        .filter_map(|command| match command {
            PulsarCommand::Schema { topic } => Some(topic),
            _ => None,
        })
        .collect()
}

/// The schema of `topic` as the broker answered it.
fn topic_schema(topic: &str) -> TopicSchema {
    TopicSchema {
        topic: topic.to_owned(),
        kind: SchemaKind::Avro,
        version: 3,
        definition: "{\n  \"type\": \"record\"\n}".to_owned(),
    }
}

/// Ends the read that opened the page of a topic, on the broker's figures for it.
fn finish_the_opening_read(app: &mut App, events: &Sender<Event>, topic: &str) {
    let query_id = link(app).session.query_id;
    events
        .send(Event::PulsarStats {
            query_id,
            stats: figures(topic),
        })
        .expect("the topic's figures");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(20),
            total_rows: 0,
        })
        .expect("the end of the read");
    app.drain_events();
}

/// One message as the broker answered it: where it is kept, when it was published, and its payload.
fn message(id: &str, published_at: i64, payload: &str) -> Message {
    Message {
        id: id.to_owned(),
        published_at,
        key: String::new(),
        size: payload.len() as u64,
        payload: payload.as_bytes().to_owned(),
        properties: Vec::new(),
    }
}

/// The figures of a topic split over three partitions, one subscription of which reads nothing.
fn figures(topic: &str) -> TopicStats {
    TopicStats {
        topic: topic.to_owned(),
        partitions: 3,
        rate_in: 2.5,
        rate_out: 1.5,
        storage: 4096,
        backlog: 5,
        schema: Some("AVRO".to_owned()),
        subscriptions: vec![Subscription {
            name: "s1".to_owned(),
            kind: "Exclusive".to_owned(),
            consumers: 0,
            backlog: 5,
            rate_out: 0.0,
        }],
        read_at: 1_700_000_000_000,
    }
}

// A partitioned topic asked for partition by partition holds the broker thread for sums the broker
// hands out ready, a whole topic asked with `partitioned-stats` is a name the broker refuses, and a
// query parameter is a broker that acts on the topic it was only asked about.
#[test]
fn opening_a_topic_asks_one_stats_read_and_opening_it_again_one_more() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 46);
    list_topics(
        &mut app,
        &sent,
        &events,
        &[("calendar-timespend", "partitioned"), ("audit", "")],
    );

    open_topic(&mut app, 46, "acerta/ce-calendar/calendar-timespend");
    let reads = stats_reads(&sent);
    assert_eq!(
        reads.len(),
        1,
        "one stats read for the topic, not one per partition: {reads:?}"
    );
    assert_eq!(
        (reads[0].1.as_str(), reads[0].2),
        ("acerta/ce-calendar/calendar-timespend", true),
        "the tree knows the topic is split"
    );
    let line = app.tabs.active().editor.text.clone();
    assert_eq!(
        line,
        "GET /admin/v2/persistent/acerta/ce-calendar/calendar-timespend/partitioned-stats"
    );
    assert!(
        !line.contains('?'),
        "no query the broker could act on: {line}"
    );

    events
        .send(Event::QueryDone {
            query_id: link(&app).session.query_id,
            elapsed: Duration::from_millis(20),
            total_rows: 0,
        })
        .expect("the end of the read");
    app.drain_events();

    open_topic(&mut app, 46, "acerta/ce-calendar/calendar-timespend");
    assert_eq!(
        stats_reads(&sent).len(),
        1,
        "opening the topic again reads it once more"
    );
    events
        .send(Event::QueryDone {
            query_id: link(&app).session.query_id,
            elapsed: Duration::from_millis(20),
            total_rows: 0,
        })
        .expect("the end of the read");
    app.drain_events();

    open_topic(&mut app, 46, "acerta/ce-calendar/audit");
    let reads = stats_reads(&sent);
    assert_eq!(
        reads
            .last()
            .map(|(_, topic, partitioned)| (topic.as_str(), *partitioned)),
        Some(("acerta/ce-calendar/audit", false)),
        "a whole topic is asked for its own stats: {reads:?}"
    );
    assert_eq!(
        app.tabs.active().editor.text,
        "GET /admin/v2/persistent/acerta/ce-calendar/audit/stats"
    );
}

// A topic page that never asks for the schema shows no definition and reads its payloads as the bytes
// the broker holds, and a connection that asked for the definition of every topic it opened pays for
// the same one again on every open: the broker holds one per topic, so one read per topic serves
// every page of it until the connection ends.
#[test]
fn a_topic_schema_is_read_once_per_topic_per_connection() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 62);
    list_topics(
        &mut app,
        &sent,
        &events,
        &[("calendar-timespend", "partitioned"), ("audit", "")],
    );

    open_topic(&mut app, 62, "acerta/ce-calendar/calendar-timespend");
    assert_eq!(
        schema_reads(&sent),
        ["acerta/ce-calendar/calendar-timespend"],
        "the page asks for the schema of the topic it opened"
    );
    events
        .send(Event::PulsarSchema {
            topic: "acerta/ce-calendar/calendar-timespend".to_owned(),
            schema: Some(topic_schema("acerta/ce-calendar/calendar-timespend")),
        })
        .expect("the topic's schema");
    app.drain_events();
    assert!(
        matches!(
            app.tabs.active().topic_tab().map(|page| &page.schema),
            Some(Schema::Held(_))
        ),
        "the page holds the schema the broker answered"
    );

    open_topic(&mut app, 62, "acerta/ce-calendar/audit");
    assert_eq!(
        schema_reads(&sent),
        ["acerta/ce-calendar/audit"],
        "the next topic asks for its own schema, not the first one's again"
    );
    events
        .send(Event::PulsarSchema {
            topic: "acerta/ce-calendar/audit".to_owned(),
            schema: None,
        })
        .expect("a topic without a schema");
    app.drain_events();
    assert!(
        matches!(
            app.tabs.active().topic_tab().map(|page| &page.schema),
            Some(Schema::Absent)
        ),
        "a broker that holds no schema says so on the page"
    );

    app.tabs.close_active();
    open_topic(&mut app, 62, "acerta/ce-calendar/calendar-timespend");
    assert!(
        schema_reads(&sent).is_empty(),
        "the connection already read this topic's schema: {:?}",
        schema_reads(&sent)
    );
    assert!(
        matches!(
            app.tabs.active().topic_tab().map(|page| &page.schema),
            Some(Schema::Held(_))
        ),
        "and the new page of that topic shows it"
    );
}

// The page above its sub-tabs shows the figures of the read that opened the topic and nothing else:
// figures kept from the read before show a backlog the topic no longer has, and a page still waiting
// for its figures is not a topic without subscriptions.
#[test]
fn the_topic_page_shows_its_figures_and_the_status_says_when_they_were_read() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 47);
    list_topics(
        &mut app,
        &sent,
        &events,
        &[("calendar-timespend", "partitioned")],
    );
    open_topic(&mut app, 47, "acerta/ce-calendar/calendar-timespend");
    let query_id = link(&app).session.query_id;

    let waiting = texts(|ui| app.show_results(ui));
    for wanted in [
        "acerta/ce-calendar/calendar-timespend",
        "Overview",
        "Messages",
        "Schema",
    ] {
        assert!(
            waiting.iter().any(|shown| shown == wanted),
            "{wanted} is drawn while the read is on its way: {waiting:?}"
        );
    }
    assert!(
        !waiting.iter().any(|shown| shown == "no subscriptions"),
        "waiting is not empty: {waiting:?}"
    );

    events
        .send(Event::PulsarStats {
            query_id,
            stats: figures("acerta/ce-calendar/calendar-timespend"),
        })
        .expect("the topic's figures");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(20),
            total_rows: 0,
        })
        .expect("the end of the read");
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    for wanted in ["3 partitions", "2.5 msg/s in", "s1", "Exclusive", "5"] {
        assert!(
            drawn.iter().any(|shown| shown == wanted),
            "{wanted} is not in the page: {drawn:?}"
        );
    }
    let status = texts(|ui| app.show_status(ui));
    assert!(
        status.iter().any(|shown| shown.starts_with("stats at ")),
        "the status line says when the figures were read: {status:?}"
    );

    open_topic(&mut app, 47, "acerta/ce-calendar/calendar-timespend");
    assert_eq!(
        stats_reads(&sent).len(),
        2,
        "opening the topic again reads it again"
    );
    assert!(
        app.tabs.active().topic_tab().unwrap().stats.is_none(),
        "the read that starts over drops the figures of the one before"
    );
}

// A figures answer belongs to the read that asked for it: one that arrives for a read the tab has
// replaced puts the backlog of the topic of that read above the page the user is looking at.
#[test]
fn the_figures_of_a_read_the_tab_replaced_do_not_reach_the_page() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 48);
    list_topics(&mut app, &sent, &events, &[("audit", "")]);
    open_topic(&mut app, 48, "acerta/ce-calendar/audit");
    let replaced = link(&app).session.query_id;
    events
        .send(Event::QueryDone {
            query_id: replaced,
            elapsed: Duration::from_millis(20),
            total_rows: 0,
        })
        .expect("the end of the read");
    app.drain_events();

    open_topic(&mut app, 48, "acerta/ce-calendar/audit");
    let current = link(&app).session.query_id;
    events
        .send(Event::PulsarStats {
            query_id: replaced,
            stats: figures("acerta/ce-calendar/old-orders"),
        })
        .expect("the answer of a read the tab replaced");
    app.drain_events();
    assert_eq!(
        app.tabs
            .active()
            .topic_tab()
            .unwrap()
            .stats
            .as_ref()
            .map(|stats| stats.topic.as_str()),
        None,
        "the replaced read's figures are not the page's"
    );

    events
        .send(Event::PulsarStats {
            query_id: current,
            stats: figures("acerta/ce-calendar/audit"),
        })
        .expect("the answer of the read still running");
    app.drain_events();
    assert_eq!(
        app.tabs
            .active()
            .topic_tab()
            .unwrap()
            .stats
            .as_ref()
            .map(|stats| stats.topic.as_str()),
        Some("acerta/ce-calendar/audit")
    );
}

// The line in the strip of a topic page names the read that opened it: running it again asks the
// broker for the page's figures once more, not for the same line as a query whose table the page
// would hide.
#[test]
fn running_a_topic_page_again_reads_its_figures_and_nothing_else() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 49);
    list_topics(
        &mut app,
        &sent,
        &events,
        &[("calendar-timespend", "partitioned")],
    );
    open_topic(&mut app, 49, "acerta/ce-calendar/calendar-timespend");
    let line = app.tabs.active().editor.text.clone();

    app.run(line);
    let commands: Vec<PulsarCommand> = sent.try_iter().collect();
    let (reads, queries) = (
        commands
            .iter()
            .filter(|command| matches!(command, PulsarCommand::Stats { .. }))
            .count(),
        commands
            .iter()
            .filter(|command| matches!(command, PulsarCommand::Execute { .. }))
            .count(),
    );
    assert_eq!(
        (reads, queries),
        (1, 0),
        "the page's line re-reads the page, once, and sends no query"
    );
}

// A message read shows its messages as they are read and the grep box keeps the ones whose payload
// holds the text: a page that waits for the last message before it shows any makes the user watch a
// page that does not move for a minute, and a page that shows every message hides the one line they
// are after.
#[test]
fn a_message_read_shows_its_messages_as_they_are_read_and_grep_keeps_the_ones_holding_it() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 61);
    list_topics(&mut app, &sent, &events, &[("calendar-timespend", "")]);
    open_topic(&mut app, 61, "acerta/ce-calendar/calendar-timespend");
    finish_the_opening_read(&mut app, &events, "acerta/ce-calendar/calendar-timespend");
    app.tabs.active().topic_tab_mut().unwrap().page = TopicPage::Messages;

    app.read_topic_messages(61, Ask::Latest(3));
    let reads = message_reads(&sent);
    assert_eq!(
        reads
            .iter()
            .map(|(_, topic, ask)| (topic.as_str(), *ask))
            .collect::<Vec<_>>(),
        [("acerta/ce-calendar/calendar-timespend", Ask::Latest(3))],
        "the page's read goes to the broker of its connection, with what the page asked for"
    );
    let query_id = reads[0].0;

    events
        .send(Event::PulsarMessage {
            query_id,
            message: message("247:2", 1_794_900_298_103, "agreement-42"),
        })
        .expect("the first message of the walk");
    app.drain_events();
    assert_eq!(
        app.tabs.active().topic_tab().unwrap().messages.len(),
        1,
        "the message already read is on the page while the read is still running"
    );

    events
        .send(Event::PulsarMessage {
            query_id,
            message: message("247:1", 1_794_900_298_102, "agreement-7"),
        })
        .expect("the second message of the walk");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(20),
            total_rows: 2,
        })
        .expect("the end of the read");
    app.drain_events();

    app.tabs.active().topic_tab_mut().unwrap().grep = "agreement-42".to_owned();
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn.iter().any(|shown| shown == "247:2"),
        "the message whose payload holds it stays: {drawn:?}"
    );
    assert!(
        !drawn.iter().any(|shown| shown == "247:1"),
        "the one that does not hold it is gone: {drawn:?}"
    );

    app.read_topic_messages(61, Ask::Earliest(3));
    let topic = app.tabs.active().topic_tab().unwrap();
    assert!(
        topic.messages.is_empty(),
        "the read that starts over drops the messages of the one before"
    );
    assert_eq!(
        topic.selected, None,
        "and the row its pane showed with them"
    );
}

// A message answer belongs to the read that asked for it: one that arrives for a read the tab has
// replaced puts the messages of another topic on the page the user is looking at.
#[test]
fn the_messages_of_a_read_the_tab_replaced_do_not_reach_the_page() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, _cancel) = open_pulsar(&mut app, &workers, 62);
    list_topics(&mut app, &sent, &events, &[("audit", "")]);
    open_topic(&mut app, 62, "acerta/ce-calendar/audit");
    finish_the_opening_read(&mut app, &events, "acerta/ce-calendar/audit");
    let replaced = link(&app).session.query_id;
    app.read_topic_messages(62, Ask::Latest(3));
    let current = link(&app).session.query_id;
    assert_ne!(
        replaced, current,
        "the page reads again under a new query id"
    );

    events
        .send(Event::PulsarMessage {
            query_id: replaced,
            message: message("247:9", 1_794_900_298_109, "agreement-42"),
        })
        .expect("the answer of a read the tab replaced");
    app.drain_events();
    assert!(
        app.tabs.active().topic_tab().unwrap().messages.is_empty(),
        "the message of the replaced read is not filed on this page"
    );

    events
        .send(Event::PulsarMessage {
            query_id: current,
            message: message("247:1", 1_794_900_298_101, "agreement-42"),
        })
        .expect("the answer of the read still running");
    app.drain_events();
    assert_eq!(
        app.tabs.active().topic_tab().unwrap().messages.len(),
        1,
        "the read still running is filed"
    );
}

// The Messages tab reads on its connection's broker and Stop ends the walk: the page's Latest asks
// for the walk it names, the stop the app asks for reaches the thread that walks, the message it
// already read stays on the page, and the tab is no longer running when the thread reports the stop
// — a Stop that only stills the page leaves a walk of a thousand requests running against the broker.
#[test]
fn the_pages_read_reaches_the_broker_and_stop_frees_the_tab() {
    let (mut app, workers) = app_on_pulsar_workers();
    let (sent, events, cancel) = open_pulsar(&mut app, &workers, 63);
    list_topics(&mut app, &sent, &events, &[("audit", "")]);
    open_topic(&mut app, 63, "acerta/ce-calendar/audit");
    finish_the_opening_read(&mut app, &events, "acerta/ce-calendar/audit");
    app.tabs.active().topic_tab_mut().unwrap().page = TopicPage::Messages;

    let mut harness = egui_kittest::Harness::builder()
        .with_context_setup(crate::ui::theme::install)
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app| {
                app.show_panels(ui);
                egui::CentralPanel::default().show(ui, |ui| app.show_results(ui));
            },
            app,
        );
    harness.run_steps(3);
    harness.get_by_label("Latest").click();
    harness.run_steps(3);
    assert_eq!(
        sent.try_iter()
            .filter(|command| matches!(command, PulsarCommand::Messages { .. }))
            .count(),
        1,
        "the page's Latest asks the broker for the walk it names"
    );

    let query_id = link(harness.state()).session.query_id;
    events
        .send(Event::PulsarMessage {
            query_id,
            message: message("247:1", 1_794_900_298_101, "agreement-42"),
        })
        .expect("the first message of the walk");
    harness.state_mut().drain_events();

    // The page's Stop is this same call: what it asks of the connection is the cancel of the read
    // the page started, not a stilling of the page.
    harness.state_mut().request_cancel();
    assert!(
        cancel.load(Ordering::Relaxed),
        "the stop the page asks for reaches the thread that walks the topic"
    );

    events
        .send(Event::QueryFailed {
            query_id,
            message: "cancelled".to_owned(),
        })
        .expect("the thread reports the stop");
    let app = harness.state_mut();
    app.drain_events();
    assert!(
        !matches!(app.tabs.active().status, Status::Running { .. }),
        "the stopped read leaves the tab alone: {:?}",
        app.tabs.active().status
    );
    assert_eq!(
        app.tabs.active().topic_tab().unwrap().messages.len(),
        1,
        "the message already read stays on the page"
    );
}
