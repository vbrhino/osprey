use super::*;

/// The profile the tests leave open with its password in the store.
const WITH_PASSWORD: i64 = 5101;

/// A second profile the tests leave open with its password in the store.
const ALSO_WITH_PASSWORD: i64 = 5102;

/// The profile the tests leave open with no password anywhere to find.
const WITHOUT_PASSWORD: i64 = 5103;

/// The profile the tests leave open that signs in without credentials.
const NO_CREDENTIALS: i64 = 5104;

/// An id the open list holds while the store has no profile for it any more: deleted since exit.
const DELETED: i64 = 5105;

/// A saved profile that signs in without credentials: its password store is never read.
fn profile_without_credentials(id: i64, name: &str) -> Profile {
    let mut profile = profile(Some(id), "", name, Environment::Test, false);
    profile.cfg.auth = Auth::None;
    profile.cfg.user.clear();
    profile
}

/// A store holding the four profiles, with `open` as the connections the app had when it closed.
fn store_left_open(open: &[i64]) -> Store {
    let store = Store::open_in_memory().expect("in memory store");
    for profile in [
        profile(Some(WITH_PASSWORD), "", "orders", Environment::Test, false),
        profile(
            Some(ALSO_WITH_PASSWORD),
            "",
            "staging",
            Environment::Test,
            false,
        ),
        profile(
            Some(WITHOUT_PASSWORD),
            "",
            "warehouse",
            Environment::Test,
            false,
        ),
        profile_without_credentials(NO_CREDENTIALS, "anonymous"),
    ] {
        store.save_profile(&profile).expect("the profile");
    }
    store.set_open_profiles(open).expect("the open list");
    store
}

/// How often the app asked `sent` to open its connection.
fn connects(sent: &Receiver<Command>) -> usize {
    sent.try_iter()
        .filter(|command| matches!(command, Command::Connect(_)))
        .count()
}

/// The profiles whose connections the app holds open.
fn open_profiles(app: &App) -> Vec<i64> {
    app.links
        .iter()
        .map(|link| link.profile.id.expect("a saved profile"))
        .collect()
}

/// A window on `app`, run long enough for its frames to answer what the threads report.
fn window(app: App) -> egui_kittest::Harness<'static, App> {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(5);
    harness
}

// a start that leaves the connections the user was working on closed sends them clicking through the
// tree before their first query; one that asks the password of a profile whose password is gone
// opens a prompt they never asked for.
#[test]
fn a_restart_reopens_the_connections_it_left_open_and_asks_nothing_for_the_one_without_a_password()
{
    let store = store_left_open(&[
        WITH_PASSWORD,
        ALSO_WITH_PASSWORD,
        WITHOUT_PASSWORD,
        NO_CREDENTIALS,
    ]);
    seed_password(WITH_PASSWORD, "secret");
    seed_password(ALSO_WITH_PASSWORD, "secret");

    let (app, workers) = app_on_workers(Some(store), None);

    assert_eq!(
        open_profiles(&app),
        [WITH_PASSWORD, ALSO_WITH_PASSWORD, NO_CREDENTIALS],
        "every profile whose password the store gives comes back, the one that needs no credential \
         comes back, and the one with nothing stored does not"
    );
    for _ in 0..3 {
        let (sent, _events) = workers.last().expect("a thread per reopened connection");
        assert_eq!(
            connects(&sent),
            1,
            "a reopened connection is asked to connect once"
        );
    }
    assert!(
        workers.last().is_none(),
        "the profile with no stored password gets no thread of its own"
    );
    assert!(
        app.password_prompt.is_none(),
        "and a start opens no password prompt for it"
    );
}

// an id the store has no profile for any more, or one that ends the loop instead of being skipped,
// leaves every connection opened after it closed.
#[test]
fn a_reconnect_skips_an_id_whose_profile_is_gone_and_opens_the_ones_after_it() {
    let store = store_left_open(&[DELETED, WITH_PASSWORD, ALSO_WITH_PASSWORD]);
    seed_password(WITH_PASSWORD, "secret");
    seed_password(ALSO_WITH_PASSWORD, "secret");

    let (app, workers) = app_on_workers(Some(store), None);

    assert_eq!(
        open_profiles(&app),
        [WITH_PASSWORD, ALSO_WITH_PASSWORD],
        "the id with no profile behind it is passed over"
    );
    for _ in 0..2 {
        let (sent, _events) = workers.last().expect("a thread per reopened connection");
        assert_eq!(connects(&sent), 1, "and each of the others is asked once");
    }
}

// a start that reconnects whatever the store names, or one that reads the list under a name the
// menu never writes, opens connections the user switched off.
#[test]
fn reconnect_at_start_off_comes_up_without_any_connection() {
    let store = store_left_open(&[WITH_PASSWORD, ALSO_WITH_PASSWORD]);
    seed_password(WITH_PASSWORD, "secret");
    seed_password(ALSO_WITH_PASSWORD, "secret");
    store
        .set_preferences(&Preferences {
            reconnect_at_start: false,
            ..Preferences::default()
        })
        .expect("the switch off");

    let (app, workers) = app_on_workers(Some(store), None);

    assert!(
        app.links.is_empty(),
        "the switch is off: no connection comes back"
    );
    assert!(workers.last().is_none(), "and no thread is started for one");
}

// a reconnect that is tried again after it failed hammers a server that is refusing the login, and
// one that fails without a word leaves the user guessing which row to click.
#[test]
fn a_reconnect_that_fails_is_shown_under_its_profile_and_tried_once() {
    let store = store_left_open(&[WITH_PASSWORD]);
    seed_password(WITH_PASSWORD, "secret");

    let (app, workers) = app_on_workers(Some(store), None);
    let (sent, events) = workers
        .last()
        .expect("the thread of the reopened connection");
    events
        .send(Event::ConnectFailed {
            message: "tcp connect failed".to_owned(),
        })
        .unwrap();

    // the frames after the failure are the window drawing itself: what would retry a connect
    let mut harness = window(app);
    harness.run_steps(3);
    let app = harness.state();

    assert_eq!(
        app.connect_error.get(&WITH_PASSWORD).map(String::as_str),
        Some("tcp connect failed"),
        "the failure stands under the profile row, the way a manual connect shows it"
    );
    assert!(
        app.links.is_empty(),
        "the connection that failed is not left open"
    );
    assert_eq!(connects(&sent), 1, "the start asked it to connect once");
    assert!(
        workers.last().is_none(),
        "and the frames after it never start a second thread for it"
    );
}

// an exit that writes nothing brings back no connection, and one that writes the list as it was
// when the app started brings back a connection the user closed before quitting.
#[test]
fn on_exit_writes_the_connections_that_are_still_open() {
    let (mut app, _workers) = app_on_test_workers();
    app.connect(stored_profile(Environment::Test, false));
    let spare = profile(Some(WITH_PASSWORD), "", "orders", Environment::Dev, false);
    save_profile(&mut app, &spare);
    app.connect(spare);
    app.disconnect_link(WITH_PASSWORD);

    eframe::App::on_exit(&mut app, None);

    assert_eq!(
        store(&app).open_profiles().expect("written"),
        [STORED_PROFILE],
        "the connection the user closed is not written back"
    );
}
