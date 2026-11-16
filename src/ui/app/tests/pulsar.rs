use super::*;
use crate::pulsar::protocol::PulsarCommand;
use crate::pulsar::tree::{TopicAnswer, TopicNode};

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
