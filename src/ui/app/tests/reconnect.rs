use super::*;

/// The profile the tests leave open with its password in the store.
const WITH_PASSWORD: i64 = 5101;

/// A second profile the tests leave open with its password in the store.
const ALSO_WITH_PASSWORD: i64 = 5102;

/// The profile the tests leave open with no password anywhere to find.
const WITHOUT_PASSWORD: i64 = 5103;

/// A store holding the three profiles, with `open` as the connections the app had when it closed.
fn store_left_open(open: &[i64]) -> Store {
    let store = Store::open_in_memory().expect("in memory store");
    for (id, name) in [
        (WITH_PASSWORD, "orders"),
        (ALSO_WITH_PASSWORD, "staging"),
        (WITHOUT_PASSWORD, "warehouse"),
    ] {
        store
            .save_profile(&profile(Some(id), "", name, Environment::Test, false))
            .expect("the profile");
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

// a start that leaves the connections the user was working on closed sends them clicking through the
// tree before their first query; one that asks the password of a profile whose password is gone
// opens a prompt they never asked for.
#[test]
fn a_restart_reopens_the_connections_it_left_open_and_asks_nothing_for_the_one_without_a_password()
{
    let store = store_left_open(&[WITH_PASSWORD, ALSO_WITH_PASSWORD, WITHOUT_PASSWORD]);
    seed_password(WITH_PASSWORD, "secret");
    seed_password(ALSO_WITH_PASSWORD, "secret");

    let (app, workers) = app_on_workers(Some(store), None);

    assert_eq!(
        open_profiles(&app),
        [WITH_PASSWORD, ALSO_WITH_PASSWORD],
        "every profile whose password the store gives comes back, in the order the app held them"
    );
    for _ in 0..2 {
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

    let (mut app, workers) = app_on_workers(Some(store), None);
    let (sent, events) = workers
        .last()
        .expect("the thread of the reopened connection");
    events
        .send(Event::ConnectFailed {
            message: "tcp connect failed".to_owned(),
        })
        .unwrap();
    app.drain_events();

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

    app.drain_events();
    assert!(
        workers.last().is_none(),
        "and the start does not try it again"
    );
}

// an exit that writes nothing brings back no connection, and one that writes the list as it was when
// the app started brings back a connection the user closed before quitting.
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
