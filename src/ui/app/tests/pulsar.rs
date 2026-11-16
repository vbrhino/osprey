use super::*;
use crate::pulsar::protocol::PulsarCommand;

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
    assert_eq!(
        cfg.base_url, "http://pulsar-proxy.example.test",
        "the URL as pasted"
    );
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
