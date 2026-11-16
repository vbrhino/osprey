use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicUsize;

use egui_kittest::kittest::Queryable;

use super::*;

/// What the Redis stub says `INFO server` is.
const INFO: &str = "# Server\r\nredis_version:7.2.4\r\n";

/// What the stub does with the commands it is sent.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// Answers like a server.
    Serve,
    /// Answers `PING` only after [`SLOW`].
    Slow,
    /// Refuses every command as a wrong login.
    WrongPass,
    /// Accepts connections and never answers.
    Silent,
}

/// How long a slow stub holds back its `PING` answer.
const SLOW: Duration = Duration::from_millis(600);

/// A Redis server on a loopback port of its own: it records every command it is sent and answers by
/// its [`Mode`]. Dropping it ends the connections it holds.
struct Stub {
    port: u16,
    commands: Arc<Mutex<Vec<Vec<String>>>>,
    _release: Sender<()>,
}

impl Stub {
    fn start(mode: Mode) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback port");
        let port = listener.local_addr().expect("address").port();
        let commands = Arc::new(Mutex::new(Vec::new()));
        let (release, released) = mpsc::channel::<()>();
        let recorded = Arc::clone(&commands);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if mode == Mode::Silent {
                    let _ = released.recv();
                    return;
                }
                let recorded = Arc::clone(&recorded);
                std::thread::spawn(move || serve(stream, mode, &recorded));
            }
        });
        Self {
            port,
            commands,
            _release: release,
        }
    }

    /// Every command the stub received, words in order.
    fn received(&self) -> Vec<Vec<String>> {
        self.commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Answers the commands of one connection until the client hangs up.
fn serve(stream: TcpStream, mode: Mode, recorded: &Mutex<Vec<Vec<String>>>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    while let Some(words) = read_command(&mut reader) {
        if mode == Mode::Slow && words[0].eq_ignore_ascii_case("PING") {
            std::thread::sleep(SLOW);
        }
        let reply = match words
            .first()
            .map(|word| word.to_ascii_uppercase())
            .as_deref()
        {
            _ if mode == Mode::WrongPass => {
                "-WRONGPASS invalid username-password pair\r\n".to_owned()
            }
            Some("PING") => "+PONG\r\n".to_owned(),
            Some("INFO") => format!("${}\r\n{INFO}\r\n", INFO.len()),
            _ => "+OK\r\n".to_owned(),
        };
        recorded
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(words);
        if writer.write_all(reply.as_bytes()).is_err() {
            return;
        }
    }
}

/// One RESP command: the array of bulk strings a client sends.
fn read_command(reader: &mut BufReader<TcpStream>) -> Option<Vec<String>> {
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let count: usize = line.trim().strip_prefix('*')?.parse().ok()?;
    let mut words = Vec::new();
    for _ in 0..count {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let length: usize = line.trim().strip_prefix('$')?.parse().ok()?;
        let mut word = vec![0; length + 2];
        reader.read_exact(&mut word).ok()?;
        word.truncate(length);
        words.push(String::from_utf8_lossy(&word).into_owned());
    }
    Some(words)
}

/// A saved Redis profile on the stub's port.
fn redis_on(stub: &Stub, id: i64, auth: Auth) -> Profile {
    Profile {
        id: Some(id),
        folder: String::new(),
        name: "cache".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: "127.0.0.1".to_owned(),
            port: stub.port,
            database: None,
            user: String::new(),
            password: String::new(),
            trust_cert: false,
            encrypt: false,
            read_only: true,
            auth,

            ..ConnConfig::default()
        },
        kind: Kind::Redis,
        color: None,
    }
}

/// A server that accepts a connection and hangs up at once, counting the connections it accepted:
/// every login it is offered fails, whatever the driver sends it.
struct Refusing {
    port: u16,
    accepted: Arc<AtomicUsize>,
    _keep: std::thread::JoinHandle<()>,
}

impl Refusing {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback port");
        let port = listener.local_addr().expect("address").port();
        let accepted = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&accepted);
        let keep = std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                counted.fetch_add(1, Ordering::Relaxed);
                drop(stream);
            }
        });
        Self {
            port,
            accepted,
            _keep: keep,
        }
    }

    /// How many connections the server accepted.
    fn accepted(&self) -> usize {
        self.accepted.load(Ordering::Relaxed)
    }
}

/// A saved SQL Server profile that logs in as the domain account `ACME\ada` on `server`'s port.
fn windows_on(server: &Refusing, id: i64) -> Profile {
    Profile {
        id: Some(id),
        folder: String::new(),
        name: "domain".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        cfg: ConnConfig {
            host: "127.0.0.1".to_owned(),
            port: server.port,
            database: None,
            user: r"ACME\ada".to_owned(),
            password: String::new(),
            trust_cert: true,
            encrypt: false,
            read_only: true,
            auth: Auth::Windows,

            ..ConnConfig::default()
        },
        kind: Kind::Mssql,
        color: None,
    }
}

/// A window showing the form of the saved `profile`.
fn editing(profile: Profile) -> egui_kittest::Harness<'static, App> {
    let id = profile.id.expect("a saved profile");
    let (mut app, _workers) = app_on_test_workers();
    save_profile(&mut app, &profile);
    app.apply_tree_action(TreeAction::Edit(id));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// A window showing the form of a new, unsaved `profile`, on an app that stores nothing.
fn creating(profile: Profile) -> egui_kittest::Harness<'static, App> {
    let (mut app, _workers) = app_on_test_workers();
    app.profile_form = Some(ProfileForm::new(profile));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// Types `text` into the password field of the open form.
fn type_password(harness: &mut egui_kittest::Harness<'static, App>, text: &str) {
    harness.get_by_role(egui::Role::PasswordInput).click();
    harness.run_steps(1);
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run_steps(2);
}

/// How many commands named `name` the stub received.
fn count(stub: &Stub, name: &str) -> usize {
    stub.received()
        .iter()
        .filter(|words| words[0].eq_ignore_ascii_case(name))
        .count()
}

/// Frames until the form shows a line containing `text`; false when none does within five seconds.
fn shows_in_time(harness: &mut egui_kittest::Harness<'static, App>, text: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        harness.run_steps(1);
        if harness.query_by_label_contains(text).is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

// A test that sends the empty password field, not the stored one, fails against every server that
// wants a password, for exactly the profiles the user edits to check.
#[test]
fn an_empty_password_field_tests_with_the_stored_password() {
    let stub = Stub::start(Mode::Serve);
    seed_password(8301, "stored-secret");
    let mut harness = editing(redis_on(&stub, 8301, Auth::Password));

    harness.get_by_label("Test connection").click();

    assert!(shows_in_time(&mut harness, "Connected: Redis 7.2.4"));
    let auth: Vec<_> = stub
        .received()
        .into_iter()
        .filter(|words| words[0].eq_ignore_ascii_case("AUTH"))
        .collect();
    assert_eq!(auth.len(), 1, "{auth:?}");
    assert_eq!(auth[0].last().map(String::as_str), Some("stored-secret"));
}

// A profile without authentication that still asks the credential store prompts for, or fails on, a
// secret it never needed: here the store refuses the profile, so any call shows as an error.
#[test]
fn a_profile_without_authentication_never_asks_the_credential_store() {
    let stub = Stub::start(Mode::Serve);
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(8302);
    let mut harness = editing(redis_on(&stub, 8302, Auth::None));

    harness.get_by_label("Test connection").click();

    assert!(shows_in_time(&mut harness, "Connected:"));
    assert!(harness.query_by_label_contains("cannot unlock").is_none());
}

// A result that stays on screen after a field changed describes details the form no longer holds.
#[test]
fn editing_a_field_clears_the_shown_result() {
    let stub = Stub::start(Mode::Serve);
    let mut harness = editing(redis_on(&stub, 8303, Auth::None));
    harness.get_by_label("Test connection").click();
    assert!(shows_in_time(&mut harness, "Connected:"));

    harness.get_by_label("TLS").click();
    harness.run_steps(2);

    assert!(harness.query_by_label_contains("Connected:").is_none());
}

// A test that outlives its form must not crash the app when its answer arrives, nor show it on the
// form that opens next.
#[test]
fn closing_the_form_while_a_test_runs_drops_its_result() {
    let stub = Stub::start(Mode::Silent);
    let mut harness = editing(redis_on(&stub, 8304, Auth::None));
    harness.get_by_label("Test connection").click();
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("Testing").is_some());

    harness.get_by_label("Cancel").click();
    harness.run_steps(2);
    drop(stub);
    std::thread::sleep(Duration::from_millis(300));
    harness
        .state_mut()
        .apply_tree_action(TreeAction::Edit(8304));
    harness.run_steps(3);

    assert!(harness.state().profile_form.is_some());
    assert!(harness.query_by_label_contains("Testing").is_none());
    assert!(harness.query_by_label_contains("Connected:").is_none());

    harness.get_by_label("Test connection").click();
    harness.run_steps(3);
    let deadline = Instant::now() + Duration::from_secs(5);
    while harness.query_by_label_contains("Testing").is_some() && Instant::now() < deadline {
        harness.run_steps(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        harness.query_by_label_contains("Testing").is_none(),
        "the reopened form's own test ended"
    );
    assert!(harness.query_by_label_contains("Connected:").is_none());
}

// A typed password must win over the stored one: testing a changed password against the old one
// reports a failure for details that are right.
#[test]
fn a_typed_password_beats_the_stored_one_and_nothing_is_saved() {
    let stub = Stub::start(Mode::Serve);
    seed_password(8305, "stored-secret");
    let mut harness = editing(redis_on(&stub, 8305, Auth::Password));
    type_password(&mut harness, "typed-secret");
    let before = store(harness.state()).profiles().expect("profiles").len();

    harness.get_by_label("Test connection").click();

    assert!(shows_in_time(&mut harness, "Connected:"));
    let auth = stub
        .received()
        .into_iter()
        .find(|words| words[0].eq_ignore_ascii_case("AUTH"))
        .expect("the stub saw a login");
    assert_eq!(auth.last().map(String::as_str), Some("typed-secret"));
    assert_eq!(stored_password(8305).as_deref(), Some("stored-secret"));
    let saved = store(harness.state()).profiles().expect("profiles");
    assert_eq!(saved.len(), before, "no profile was added: {saved:?}");
    assert!(
        harness.state().profile_form.is_some(),
        "the form stays open"
    );
}

// A store that cannot give the stored password must say so, not test with an empty one.
#[test]
fn a_store_that_cannot_answer_fails_the_test_without_connecting() {
    let stub = Stub::start(Mode::Serve);
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(8306);
    let mut harness = editing(redis_on(&stub, 8306, Auth::Password));

    harness.get_by_label("Test connection").click();
    harness.run_steps(3);

    assert!(
        harness
            .query_by_label_contains("cannot unlock the keychain")
            .is_some()
    );
    assert!(harness.query_by_label_contains("Connected:").is_none());
    assert!(stub.received().is_empty(), "nothing connected");
}

// A locked vault holds the stored password: the test says to unlock it instead of trying without.
#[test]
fn a_locked_vault_fails_the_test_without_connecting() {
    let stub = Stub::start(Mode::Serve);
    let (mut app, _workers) = app_on_test_workers();
    save_profile(&mut app, &redis_on(&stub, 8307, Auth::Password));
    app.secrets.store = Some(crate::store::settings::SecretStore::Vault);
    app.apply_tree_action(TreeAction::Edit(8307));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);

    harness.get_by_label("Test connection").click();
    harness.run_steps(3);

    assert!(
        harness
            .query_by_label_contains("Unlock the vault")
            .is_some()
    );
    assert!(stub.received().is_empty(), "nothing connected");
}

// A profile that was never saved has no stored password: it tests with the field, here empty, and
// needs no name to do so, while Save still refuses it.
#[test]
fn a_new_nameless_profile_tests_but_does_not_save() {
    let stub = Stub::start(Mode::Serve);
    let mut profile = redis_on(&stub, 8308, Auth::Password);
    profile.id = None;
    profile.name.clear();
    let mut harness = creating(profile);

    harness.get_by_label("Test connection").click();
    assert!(shows_in_time(&mut harness, "Connected:"));
    assert_eq!(count(&stub, "AUTH"), 0, "an empty password sends no login");

    harness.get_by_label("Save").click();
    harness.run_steps(3);
    assert!(harness.state().profile_form.is_some());
    assert!(
        harness
            .query_by_label_contains("Enter a name for this connection.")
            .is_some()
    );
}

// A form that cannot name a server has nothing to test: the reason shows and no connection is tried.
#[test]
fn a_blank_host_shows_its_reason_instead_of_connecting() {
    let stub = Stub::start(Mode::Serve);
    let mut profile = redis_on(&stub, 8309, Auth::None);
    profile.cfg.host.clear();
    let mut harness = editing(profile);

    harness.get_by_label("Test connection").click();
    harness.run_steps(3);

    assert!(
        harness
            .query_by_label_contains("Enter a host name or address.")
            .is_some()
    );
    assert!(stub.received().is_empty());
}

// A refused login shows the server's words in the error colour and leaves the form open with what
// was typed; a form that closed on failure would make the user retype everything.
#[test]
fn a_refused_login_shows_the_error_and_keeps_the_form() {
    let stub = Stub::start(Mode::WrongPass);
    let mut harness = editing(redis_on(&stub, 8310, Auth::Password));
    type_password(&mut harness, "wrong");

    harness.get_by_label("Test connection").click();

    assert!(shows_in_time(
        &mut harness,
        "Password authentication failed"
    ));
    assert!(harness.query_by_label_contains("Connected:").is_none());
    let app = harness.state();
    assert!(app.profile_form.is_some());
    assert!(
        harness.query_by_label("cache").is_some(),
        "the name is still there"
    );
}

// Typing in the password field changes what the result describes just as a checkbox does.
#[test]
fn typing_a_password_clears_the_shown_result() {
    let stub = Stub::start(Mode::Serve);
    seed_password(8311, "stored-secret");
    let mut harness = editing(redis_on(&stub, 8311, Auth::Password));
    harness.get_by_label("Test connection").click();
    assert!(shows_in_time(&mut harness, "Connected:"));

    type_password(&mut harness, "x");

    assert!(harness.query_by_label_contains("Connected:").is_none());
}

// A second click while the first test runs must not open a second connection.
#[test]
fn the_button_is_off_while_a_test_runs() {
    let stub = Stub::start(Mode::Slow);
    let mut harness = editing(redis_on(&stub, 8312, Auth::None));

    harness.get_by_label("Test connection").click();
    harness.run_steps(3);
    harness.get_by_label("Test connection").click();
    harness.run_steps(3);

    assert!(shows_in_time(&mut harness, "Connected:"));
    assert_eq!(count(&stub, "PING"), 1, "{:?}", stub.received());
}

// A domain account locks after a few wrong passwords: the form's Test connection dials once per
// click, however many frames follow the refusal.
#[test]
fn a_refused_windows_test_dials_once() {
    let server = Refusing::start();
    seed_password(8313, "the-domain-password");
    let mut harness = editing(windows_on(&server, 8313));

    harness.get_by_label("Test connection").click();

    let deadline = Instant::now() + Duration::from_secs(5);
    while server.accepted() == 0 && Instant::now() < deadline {
        harness.run_steps(1);
    }
    assert_eq!(server.accepted(), 1, "the click dialled once");
    harness.run_steps(30);
    assert_eq!(server.accepted(), 1, "and never again");
}
