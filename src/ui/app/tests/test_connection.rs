use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

use egui_kittest::kittest::Queryable;

use super::*;

/// What the Redis stub says `INFO server` is.
const INFO: &str = "# Server\r\nredis_version:7.2.4\r\n";

/// A Redis server on a loopback port of its own: it records every command it is sent, and answers
/// `PING` and `INFO server` like a server, or never answers when `silent`. Dropping it ends the
/// connections it holds.
struct Stub {
    port: u16,
    commands: Arc<Mutex<Vec<Vec<String>>>>,
    _release: Sender<()>,
}

impl Stub {
    fn start(silent: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback port");
        let port = listener.local_addr().expect("address").port();
        let commands = Arc::new(Mutex::new(Vec::new()));
        let (release, released) = mpsc::channel::<()>();
        let recorded = Arc::clone(&commands);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if silent {
                    let _ = released.recv();
                    return;
                }
                let recorded = Arc::clone(&recorded);
                std::thread::spawn(move || serve(stream, &recorded));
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
fn serve(stream: TcpStream, recorded: &Mutex<Vec<Vec<String>>>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    while let Some(words) = read_command(&mut reader) {
        let reply = match words
            .first()
            .map(|word| word.to_ascii_uppercase())
            .as_deref()
        {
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
        },
        kind: Kind::Redis,
        color: None,
        auth,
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
    let stub = Stub::start(false);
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
    let stub = Stub::start(false);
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
    let stub = Stub::start(false);
    let mut harness = editing(redis_on(&stub, 8303, Auth::None));
    harness.get_by_label("Test connection").click();
    assert!(shows_in_time(&mut harness, "Connected:"));

    harness.get_by_label("Trust server certificate").click();
    harness.run_steps(2);

    assert!(harness.query_by_label_contains("Connected:").is_none());
}

// A test that outlives its form must not crash the app when its answer arrives, nor show it on the
// form that opens next.
#[test]
fn closing_the_form_while_a_test_runs_drops_its_result() {
    let stub = Stub::start(true);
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
    assert!(harness.query_by_label_contains("error").is_none());
}
