use egui_kittest::kittest::Queryable;

use super::*;
use crate::ui::password_prompt::PromptAction;

// a store file that cannot be opened must not stop the app: it works on an in-memory store and
// says in red that nothing is saved; a store that opened has nothing to warn about.
#[test]
fn a_store_that_cannot_be_opened_falls_back_to_memory_and_says_so() {
    let (fallback, error) = open_store(|| Err(StoreError::NoDataDir));
    assert!(fallback.is_some(), "the app still has a store to work in");
    assert_eq!(error.as_deref(), Some(NOT_SAVED));

    let (opened, error) = open_store(Store::open_in_memory);
    assert!(opened.is_some());
    assert_eq!(error, None, "no warning when the store opened as asked");
}

// profiles already in the store have to meet the user at startup: without that read the list
// stays empty until something is saved.
#[test]
fn a_saved_profile_is_listed_when_the_app_starts() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_profile(&profile(
            None,
            "clients",
            "example",
            Environment::Acceptance,
            true,
        ))
        .expect("saved before the app");

    let (mut app, _sent, _events) = app_on_channels(Some(store), None);

    assert!(shows(&mut app, "example"));
}

// a query the history never saw is gone from the panel the moment its grid is replaced: the
// run that streams the rows has to file the sql under the database the server named.
#[test]
fn a_run_records_the_query_for_its_database() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    link_mut(&mut app).session.context = Some(DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    });

    app.run("SELECT 1".to_owned());

    let key = link(&app)
        .session
        .context
        .as_ref()
        .expect("the context of the run");
    let entries = store(&app).history(key, "", 10).expect("history");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].sql, "SELECT 1");
}

// a query run before the worker reported which database it is in has no database to belong
// to: recording it anyway files it under a name no other query of that server shares.
#[test]
fn a_run_without_a_context_records_nothing() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());

    app.run("SELECT 1".to_owned());

    let rows: i64 = store(&app)
        .conn()
        .query_row("SELECT count(*) FROM history", [], |row| row.get(0))
        .expect("history count");
    assert_eq!(rows, 0);
}

// a query whose history could not be written has to say so: silently losing entries is how the
// panel starts missing queries the user ran.
#[test]
fn a_query_that_cannot_be_recorded_says_so_and_still_runs() {
    let (mut app, sent, _events) = app_on_test_channels();
    store(&app)
        .conn()
        .execute("DROP TABLE history", [])
        .expect("history gone");
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    link_mut(&mut app).session.context = Some(DbKey {
        server_name: "example.test".to_owned(),
        database: "master".to_owned(),
    });

    app.run("SELECT 1".to_owned());

    assert!(
        app.history_error
            .as_deref()
            .is_some_and(|error| error.starts_with("history is not saved: ")),
        "{:?}",
        app.history_error
    );
    assert!(
        texts(|ui| app.show_status(ui))
            .iter()
            .any(|text| text.starts_with("history is not saved: "))
    );
    assert!(sent.try_recv().is_ok(), "the query still runs");
}

// the profile's read_only is what gates every query, and the app must not hold the password
// of a connection it did not make: the worker gets the configuration, the bar gets the profile.
#[test]
fn connecting_a_profile_sends_its_configuration_and_keeps_no_password() {
    let (mut app, workers) = app_on_test_workers();
    let saved = profile(
        Some(700),
        "clients",
        "example",
        Environment::Acceptance,
        true,
    );
    save_profile(&mut app, &saved);

    app.apply_tree_action(TreeAction::Connect(700));

    let (sent, _events) = workers
        .last()
        .expect("the connection runs on a worker of its own");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
        panic!("the tree's Connect asks the worker to connect");
    };
    assert_eq!(
        cfg, saved.cfg,
        "host, port, database, user and read_only go to the worker as the profile has them"
    );
    assert_eq!(
        link(&app).profile,
        saved,
        "the connected profile keeps no password"
    );
}

// a saved profile's password lives in the keychain: connecting with an empty one cannot open
// the connection the user saved; a profile whose entry is gone connects with nothing.
#[test]
fn connecting_a_saved_profile_takes_its_password_from_the_keychain() {
    let (mut app, workers) = app_on_test_workers();
    seed_password(701, "secret");
    save_profile(
        &mut app,
        &profile(
            Some(701),
            "clients",
            "example",
            Environment::Production,
            true,
        ),
    );

    app.apply_tree_action(TreeAction::Connect(701));
    let (sent, _events) = workers.last().expect("the worker of the first connection");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
        panic!("the tree's Connect asks the worker to connect");
    };
    assert_eq!(
        cfg.password, "secret",
        "the keychain entry opens the connection"
    );
    assert_eq!(
        link(&app).profile.cfg.password,
        "",
        "the app itself keeps no password"
    );

    save_profile(
        &mut app,
        &profile(Some(702), "clients", "spare", Environment::Production, true),
    );
    app.apply_tree_action(TreeAction::Connect(702));
    let (sent, _events) = workers
        .last()
        .expect("the second connection got a worker of its own");
    let Command::Connect(cfg) = sent.try_recv().expect("the second attempt goes out") else {
        panic!("the tree's Connect asks the worker to connect");
    };
    assert_eq!(
        cfg.password, "",
        "a profile without a keychain entry has no password"
    );
}

// a new profile that lands on an account holding an old profile's password would send that secret
// to the new host; saving it without a password must clear the entry, so connect reads none.
#[test]
fn a_new_profile_without_a_password_does_not_inherit_a_stale_keychain_entry() {
    let (mut app, workers) = app_on_test_workers();
    save_profile(
        &mut app,
        &profile(Some(800), "", "old", Environment::Dev, false),
    );
    seed_password(801, "stale");

    app.save(profile(None, "", "fresh", Environment::Dev, false), None);
    let fresh = app
        .profiles
        .iter()
        .find(|profile| profile.name == "fresh")
        .and_then(|profile| profile.id)
        .expect("the new profile is listed");
    assert_eq!(fresh, 801, "the new profile takes the next id");
    app.apply_tree_action(TreeAction::Connect(fresh));

    let (sent, _events) = workers.last().expect("the worker of the connection");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect sends Command::Connect") else {
        panic!("the tree's Connect asks the worker to connect");
    };
    assert_eq!(cfg.password, "", "the stale entry is gone");
}

// a keychain that cannot be read must not open a connection without a password, and without a
// prompt the user on a system with no keychain could never connect; the typed password must serve
// the reconnect too, or the user is asked again after every disconnect.
#[test]
fn a_keychain_that_fails_asks_the_password_and_keeps_it_for_reconnects() {
    let (mut app, workers) = app_on_test_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(703);
    save_profile(
        &mut app,
        &profile(
            Some(703),
            "clients",
            "example",
            Environment::Production,
            true,
        ),
    );

    app.apply_tree_action(TreeAction::Connect(703));

    assert!(workers.last().is_none(), "no thread was started for it");
    assert!(
        app.links.is_empty(),
        "a failed attempt leaves no open connection"
    );
    assert!(status_says(
        &mut app,
        "keychain: cannot unlock the keychain"
    ));
    let prompt = app.password_prompt.as_ref().expect("the user is asked");
    assert_eq!(prompt.profile.id, Some(703));

    app.answer_password(PromptAction::Connect("secret".to_owned(), false));

    let (sent, _events) = workers
        .last()
        .expect("the typed password opens the connection");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect goes out") else {
        panic!("the worker is asked to connect");
    };
    assert_eq!(cfg.password, "secret");
    assert!(app.password_prompt.is_none());

    app.disconnect_link(703);
    app.apply_tree_action(TreeAction::Connect(703));
    assert!(app.password_prompt.is_none(), "the reconnect asks nothing");
    let (sent, _events) = workers.last().expect("the reconnect got a worker");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect goes out") else {
        panic!("the worker is asked to connect");
    };
    assert_eq!(
        cfg.password, "secret",
        "the reconnect reuses the typed password"
    );
}

// Esc must leave no trace: a Cancel that stores a password or connects anyway defeats the choice.
#[test]
fn cancelling_the_password_prompt_connects_nothing_and_stores_nothing() {
    let (mut app, workers) = app_on_test_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(751);
    save_profile(
        &mut app,
        &profile(Some(751), "clients", "example", Environment::Test, true),
    );
    app.apply_tree_action(TreeAction::Connect(751));

    app.answer_password(PromptAction::Cancel);

    assert!(app.password_prompt.is_none());
    assert!(app.session_passwords.is_empty());
    assert!(workers.last().is_none());
    assert!(app.links.is_empty());
}

// a working keychain must never bring up the prompt, or every user would be asked each connect.
#[test]
fn a_working_keychain_never_opens_the_password_prompt() {
    let (mut app, _workers) = app_on_test_workers();
    seed_password(752, "secret");
    save_profile(
        &mut app,
        &profile(Some(752), "clients", "example", Environment::Test, true),
    );

    app.apply_tree_action(TreeAction::Connect(752));

    assert!(app.password_prompt.is_none());
    assert!(app.session_passwords.is_empty());
}

// a typed password that outlives its profile, or shadows a newly saved one, is reused wrongly.
#[test]
fn a_typed_password_ends_with_a_delete_a_save_or_a_failed_connect() {
    let (mut app, _workers) = app_on_test_workers();
    for id in [753, 754, 755] {
        save_profile(
            &mut app,
            &profile(Some(id), "clients", "p", Environment::Test, true),
        );
        app.session_passwords.insert(id, "old".to_owned());
    }

    app.delete(753);
    app.save(
        profile(Some(754), "clients", "p", Environment::Test, true),
        Some("new".to_owned()),
    );
    app.connect_failed(755, "login failed".to_owned());

    assert!(app.session_passwords.is_empty());
}

// a profile switched to no authentication that keeps its old password hands it back the day it is
// switched to a password again, typed by nobody.
#[test]
fn saving_a_profile_without_auth_forgets_its_password() {
    let (mut app, _workers) = app_on_test_workers();
    let stored = profile(Some(3401), "clients", "p", Environment::Test, true);
    save_profile(&mut app, &stored);
    seed_password(3401, "stale");
    app.session_passwords.insert(3401, "typed".to_owned());

    app.save(
        Profile {
            cfg: ConnConfig {
                auth: Auth::None,
                ..stored.cfg
            },
            ..stored
        },
        None,
    );

    assert_eq!(stored_password(3401), None, "the keychain entry is gone");
    assert!(app.session_passwords.is_empty(), "the typed one is gone");
    assert!(app.profile_error.is_none());
}

// a profile without a password says nothing about a keychain it does not need: a refused delete
// would tell the user their password was not stored.
#[test]
fn saving_a_profile_without_auth_ignores_a_broken_keychain() {
    let (mut app, _workers) = app_on_test_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(3402);
    let stored = profile(Some(3402), "clients", "p", Environment::Test, true);
    save_profile(&mut app, &stored);

    app.save(
        Profile {
            cfg: ConnConfig {
                auth: Auth::None,
                ..stored.cfg
            },
            ..stored
        },
        None,
    );

    assert!(app.profile_error.is_none(), "{:?}", app.profile_error);
}

// the status line is where a connect failure is shown, and the link of the attempt that failed
// must not stay behind: the window would show a bar for a connection that never opened.
#[test]
fn a_connect_failure_closes_its_link_and_is_shown_in_the_status_line() {
    let (mut app, workers) = app_on_test_workers();
    save_profile(
        &mut app,
        &profile(
            Some(704),
            "clients",
            "example",
            Environment::Acceptance,
            true,
        ),
    );
    app.apply_tree_action(TreeAction::Connect(704));
    let (_sent, events) = workers.last().expect("the worker of the attempt");

    events
        .send(Event::ConnectFailed {
            message: "tcp connect failed".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.links.is_empty(),
        "a failed attempt leaves no open connection"
    );
    assert!(
        status_says(&mut app, "tcp connect failed"),
        "the failure is shown where the connection was asked for"
    );

    app.apply_tree_action(TreeAction::Connect(704));
    assert!(
        !status_says(&mut app, "tcp connect failed"),
        "asking again retires the failure of the attempt before it"
    );
}

// A domain account locks after a few wrong passwords, so nothing may hand the same login to the
// server again on its own: the frames and the health polls that follow a refused login open no
// second connection, whatever the authentication is.
#[test]
fn a_refused_login_opens_no_connection_and_is_never_retried() {
    let (mut app, workers) = app_on_test_workers();
    let mut domain = profile(Some(706), "clients", "domain", Environment::Test, true);
    domain.cfg.user = r"ACME\ada".into();
    domain.cfg.auth = Auth::Windows;
    seed_password(706, "the-domain-password");
    save_profile(&mut app, &domain);

    app.apply_tree_action(TreeAction::Connect(706));
    let (sent, events) = workers.last().expect("the worker of the attempt");
    assert!(
        matches!(
            sent.recv_timeout(Duration::from_secs(1)),
            Ok(Command::Connect(_))
        ),
        "the attempt is one Connect"
    );
    events
        .send(Event::ConnectFailed {
            message: "Login failed for user 'ACME\\ada'.".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        app.links.is_empty(),
        "the refused attempt leaves no connection to poll"
    );

    app.poll_health(0.0);
    app.poll_health(61.0);
    app.poll_health(1_000.0);
    assert_eq!(
        sent.try_iter().count(),
        0,
        "nothing is asked of the connection that was refused"
    );
    assert!(
        workers.last().is_none(),
        "the app opened a connection of its own after the refusal"
    );
}

// the bar belongs to the open connection: after a Disconnect it names no profile any more,
// and the tree the user reopens starts without the failure of a connection that has closed.
#[test]
fn disconnecting_retires_the_connected_profile_and_the_failure_before_it() {
    let (mut app, workers) = app_on_test_workers();
    save_profile(
        &mut app,
        &profile(
            Some(705),
            "clients",
            "example",
            Environment::Acceptance,
            true,
        ),
    );
    app.apply_tree_action(TreeAction::Connect(705));
    let (_sent, events) = workers.last().expect("the worker of the connection");
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        link(&app).profile.name,
        "example",
        "an open connection has a profile"
    );

    app.profile_error = Some("tcp connect failed".to_owned());
    events.send(Event::Disconnected).unwrap();
    app.drain_events();

    assert!(
        app.links.is_empty(),
        "the bar has no profile once the connection closed"
    );
    assert!(
        !status_says(&mut app, "tcp connect failed"),
        "the reopened tree starts clean"
    );
}

// the bar is the warning a live server carries: without the pill, the profile and the chip the
// user cannot see which environment they are on, nor that the connection cannot write.
#[test]
fn the_bar_names_the_connected_profile_and_its_read_only_state() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    link_mut(&mut app).profile = profile(
        Some(STORED_PROFILE),
        "clients",
        "example",
        Environment::Acceptance,
        true,
    );

    let drawn = texts(|ui| app.show_connection(ui));
    assert!(
        names(&drawn, "acc"),
        "the pill says the environment: {drawn:?}"
    );
    assert!(names(&drawn, "clients / example"), "{drawn:?}");
    assert!(names(&drawn, READ_ONLY), "{drawn:?}");
    assert!(names(&drawn, icons::LOCK), "{drawn:?}");
}

// the chip's point is to be absent on a writable connection, and a profile without a folder
// must not be drawn as " / name".
#[test]
fn a_writable_profile_without_a_folder_is_named_without_the_chip() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    link_mut(&mut app).profile = profile(
        Some(STORED_PROFILE),
        "",
        "example",
        Environment::Acceptance,
        false,
    );

    let drawn = texts(|ui| app.show_connection(ui));
    assert!(names(&drawn, "example"), "{drawn:?}");
    assert!(
        !drawn.iter().any(|text| text == READ_ONLY),
        "a writable connection carries no chip"
    );
    assert!(
        !drawn.iter().any(|text| text == icons::LOCK),
        "and no lock to go with it"
    );
    assert!(names(&drawn, "Microsoft SQL Server 2022"), "{drawn:?}");
    assert!(names(&drawn, "Disconnect"), "{drawn:?}");
    assert!(names(&drawn, SETTINGS), "the settings button: {drawn:?}");
}

// the database a run goes to has to be on the bar: two profiles on one server with different
// databases look the same without it, and before the server names one the bar must not invent one.
#[test]
fn the_bar_names_the_database_its_queries_run_in() {
    let (mut app, _sent, events) = app_on_test_channels();
    link_mut(&mut app).profile = profile(
        Some(STORED_PROFILE),
        "",
        "example",
        Environment::Test,
        false,
    );
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());

    let drawn = texts(|ui| app.show_connection(ui));
    assert!(
        !drawn.iter().any(|text| text == "reporting"),
        "no database named yet: {drawn:?}"
    );

    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    assert!(
        names(&texts(|ui| app.show_connection(ui)), "reporting"),
        "the bar names the database queries run in"
    );
}

// the server line is metadata about the connection: in the same colour as the profile it competes
// with the name of the connection the user is on.
#[test]
fn the_bar_shows_the_server_line_in_weak_text() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    link_mut(&mut app).profile = profile(
        Some(STORED_PROFILE),
        "",
        "example",
        Environment::Test,
        false,
    );

    let drawn = colored(|ui| app.show_connection(ui));
    let server = drawn
        .iter()
        .find(|(shown, _)| shown == "Microsoft SQL Server 2022")
        .expect("the server line");
    assert_eq!(
        server.1,
        egui::Style::default().visuals.weak_text_color(),
        "{drawn:?}"
    );
}

// the pill is where the profile's colour shows: one in the panel colour, or in the environment's
// while the profile carries its own, says the wrong thing about the connection.
#[test]
fn the_bar_pills_the_environment_in_the_profile_colour() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    let mut acc = profile(
        Some(STORED_PROFILE),
        "",
        "example",
        Environment::Acceptance,
        false,
    );
    acc.color = Some([0x12, 0x34, 0x56]);
    link_mut(&mut app).profile = acc.clone();
    let color = profile_color(&acc);

    assert_ne!(
        color,
        environment_color(Environment::Acceptance),
        "the profile's own colour is not the environment's"
    );
    let pill = rects(|ui| app.show_connection(ui))
        .into_iter()
        .find(|rect| rect.stroke.color == color)
        .expect("the pill outlined in the profile colour");
    assert!(
        pill.rect.width() > 0.0 && pill.rect.height() > 0.0,
        "{pill:?}"
    );
}

// the bar itself carries no colour and only production adds one: without the line a live prod
// connection looks like a tst one, and a line for every environment warns about nothing.
#[test]
fn only_a_production_profile_lines_the_bar_in_its_colour() {
    let (mut app, _sent, _events) = app_on_test_channels();
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());

    let mut prod = profile(
        Some(STORED_PROFILE),
        "",
        "example",
        Environment::Production,
        true,
    );
    prod.color = Some([0x12, 0x34, 0x56]);
    link_mut(&mut app).profile = prod.clone();
    let drawn = rects(|ui| app.show_connection(ui));
    let bar = drawn
        .iter()
        .map(|rect| rect.rect)
        .reduce(|widest, rect| {
            if rect.width() > widest.width() {
                rect
            } else {
                widest
            }
        })
        .expect("the bar");
    assert!(
        drawn
            .iter()
            .any(|rect| rect.rect == bar && rect.fill == egui::Style::default().visuals.panel_fill),
        "the bar wears the panel colour: {drawn:?}"
    );
    let lines: Vec<egui::Rect> = drawn
        .iter()
        .filter(|rect| rect.fill == profile_color(&prod))
        .map(|rect| rect.rect)
        .collect();
    let [line] = lines.as_slice() else {
        panic!("a production bar carries one line in the profile's colour: {lines:?}");
    };
    assert_eq!(line.height(), 2.0, "2 px thick");
    assert!(
        (line.bottom() - bar.bottom()).abs() < 0.5
            && (line.left() - bar.left()).abs() < 0.5
            && (line.right() - bar.right()).abs() < 0.5,
        "along the bottom of the whole bar: {line:?} in {bar:?}"
    );

    for environment in Environment::ALL {
        if environment == Environment::Production {
            continue;
        }
        let mut other = profile(Some(STORED_PROFILE), "", "example", environment, true);
        other.color = prod.color;
        link_mut(&mut app).profile = other.clone();
        assert!(
            !rects(|ui| app.show_connection(ui))
                .iter()
                .any(|rect| rect.fill == profile_color(&other)),
            "{environment:?} is not lined"
        );
    }
}

// a Save that writes no row, or writes it without telling the list, loses the connection the
// user just filled in.
#[test]
fn saving_a_profile_writes_its_row_and_lists_it_again() {
    let (mut app, _sent, _events) = app_on_test_channels();

    app.save(
        profile(Some(711), "clients", "reporting", Environment::Test, true),
        None,
    );

    let names: Vec<String> = store(&app)
        .profiles()
        .expect("profiles")
        .iter()
        .map(|saved| saved.name.clone())
        .collect();
    assert!(names.iter().any(|name| name == "reporting"), "{names:?}");
    assert!(
        shows(&mut app, "reporting"),
        "the tree shows it without a restart"
    );
}

// a Save that typed a password has to put it where the next Connect reads it, and a Save that
// typed none must not write an empty one over the stored password.
#[test]
fn saving_a_profile_with_a_password_writes_it_and_a_blank_field_leaves_it_alone() {
    let (mut app, _sent, _events) = app_on_test_channels();

    app.save(
        profile(Some(721), "clients", "typed", Environment::Test, true),
        Some("secret".to_owned()),
    );
    assert_eq!(stored_password(721).as_deref(), Some("secret"));

    app.save(
        profile(Some(722), "clients", "kept", Environment::Test, true),
        None,
    );
    assert_eq!(
        stored_password(722),
        None,
        "an untouched password field writes nothing"
    );
}

// a profile row that was written but whose password was refused has to say so: the user else
// thinks the connection is saved and the next Connect opens it with no password.
#[test]
fn a_keychain_that_refuses_a_password_says_so_and_keeps_the_profile() {
    let (mut app, _sent, _events) = app_on_test_channels();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(731);

    app.save(
        profile(Some(731), "clients", "guarded", Environment::Test, true),
        Some("secret".to_owned()),
    );

    assert_eq!(
        stored_password(731),
        None,
        "the refused password is not stored"
    );
    assert!(
        shows(&mut app, "guarded"),
        "the profile itself is saved and listed"
    );
    assert!(status_says(
        &mut app,
        "Password not stored: no keychain on this system"
    ));
}

// an app with no store can save nothing: the status line has to say why the profile the user
// filled in did not appear, for a save and for a delete alike.
#[test]
fn saving_without_a_store_says_why_nothing_is_saved() {
    let (mut app, _sent, _events) = app_on_channels(None, Some(NOT_SAVED.to_owned()));

    app.save(profile(None, "", "example", Environment::Test, true), None);
    assert!(status_says(&mut app, NOT_SAVED));

    app.delete(1);
    assert!(status_says(&mut app, NOT_SAVED));
}

// an in-memory store numbers its profiles from 1 again: writing a password there would land on
// the keychain account of the profile with that id in the store on disk.
#[test]
fn a_fallback_store_leaves_the_keychain_of_the_real_store_alone() {
    let (mut app, _sent, _events) = app_on_channels(
        Some(Store::open_in_memory().expect("in memory store")),
        Some(NOT_SAVED.to_owned()),
    );
    seed_password(1, "the real password");

    app.save(
        profile(None, "", "example", Environment::Test, true),
        Some("typed".to_owned()),
    );

    assert_eq!(
        stored_password(1).as_deref(),
        Some("the real password"),
        "the entry of the store on disk is untouched"
    );
    assert!(status_says(&mut app, PASSWORD_NOT_TOUCHED));
}

// a Delete that leaves the row behind keeps offering a connection the user removed, and a
// Delete that leaves the password behind keeps a secret nothing will read again.
#[test]
fn deleting_a_profile_removes_its_row_and_its_password() {
    let (mut app, _sent, _events) = app_on_test_channels();
    seed_password(741, "secret");
    app.save(
        profile(Some(741), "", "sales", Environment::Test, true),
        None,
    );
    assert!(shows(&mut app, "sales"));

    app.delete(741);

    let names: Vec<String> = store(&app)
        .profiles()
        .expect("profiles")
        .iter()
        .map(|saved| saved.name.clone())
        .collect();
    assert!(!names.iter().any(|name| name == "sales"), "{names:?}");
    assert_eq!(stored_password(741), None, "the entry goes with the row");
    assert!(!shows(&mut app, "sales"), "the tree shows the row is gone");
}

// a connection joins the ones that are open instead of replacing them: closing the other one drops
// the query the user is still watching on that server.
#[test]
fn connecting_a_second_profile_keeps_the_first_open_on_its_own_worker() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(61), "", "shop", Environment::Test, false),
        "shop",
    );
    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(62), "", "orders", Environment::Test, false),
        "reporting",
    );

    assert_eq!(app.links.len(), 2, "both connections are open");
    assert!(
        matches!(sent_orders.try_iter().next(), Some(Command::Connect(_))),
        "the second connection was asked of a worker of its own"
    );

    events_shop
        .send(Event::ContextChanged(test_key("warehouse")))
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.link(61).expect("the first connection").session.context,
        Some(test_key("warehouse")),
        "the first connection follows its own worker"
    );
    assert_eq!(
        app.link(62).expect("the second connection").session.context,
        Some(test_key("reporting")),
        "and the second connection its own"
    );
}

// Disconnect closes the connection of the tab on screen, and its tabs keep the rows they already
// have: emptying that grid throws away the result the user still wants to read.
#[test]
fn disconnecting_closes_the_active_connection_and_keeps_the_results_of_its_tabs() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(63), "", "shop", Environment::Test, false),
        "shop",
    );
    app.run("SELECT a FROM dbo.orders".to_owned());
    let query = app.link(63).expect("the first connection").session.query_id;
    events_shop
        .send(Event::ResultStarted {
            query_id: query,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events_shop
        .send(Event::Rows {
            query_id: query,
            set_index: 0,
            rows: chunk(1, 4, "x"),
        })
        .unwrap();
    app.drain_events();
    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(64), "", "orders", Environment::Test, false),
        "reporting",
    );

    app.tabs.select(0);
    app.disconnect();
    assert!(
        disconnect_sent(&sent_shop),
        "the app asked the connection of the tab on screen to close"
    );
    assert!(
        !disconnect_sent(&sent_orders),
        "and no other open connection"
    );

    assert_eq!(
        app.links.len(),
        1,
        "only the connection of the tab on screen closes"
    );
    assert!(app.link(64).is_some(), "the other connection stays open");
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        4,
        "the tab of the closed connection keeps its rows"
    );
}

// connecting a profile that is already open shows its connection instead of opening a second one:
// two links for one profile run the same server twice, orphan a worker, and split the state the
// tabs look the connection up by.
#[test]
fn connecting_an_open_profile_reuses_its_link_and_its_worker() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent, events) = connect(
        &mut app,
        &workers,
        profile(Some(65), "", "shop", Environment::Test, false),
        "shop",
    );
    events
        .send(Event::ContextChanged(test_key("warehouse")))
        .unwrap();
    app.drain_events();
    let context = app
        .link(65)
        .expect("the open connection")
        .session
        .context
        .clone();

    app.connect(profile(Some(65), "", "shop", Environment::Test, false));

    assert_eq!(app.links.len(), 1, "the open profile gets no second link");
    assert!(workers.last().is_none(), "and no worker of its own");
    assert_eq!(
        app.link(65).expect("the open connection").session.context,
        context,
        "the connection keeps the session it had"
    );
}

// A connected link whose thread ends while it runs nothing has no tab to fail: unless its own
// session says so, the user keeps a connection that looks fine and does nothing.
#[test]
fn a_connected_link_whose_thread_ended_says_so_without_a_running_query() {
    let (mut app, sent, events) = app_on_test_channels();
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    sent.try_iter().for_each(drop);
    drop((sent, events));

    app.drain_events();

    assert_eq!(
        link(&app).session.status,
        Status::Failed(THREAD_STOPPED.to_owned())
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, THREAD_STOPPED), "{drawn:?}");
}

/// An app whose keychain refuses profile `id`, so connecting to it opens the password prompt, in a
/// window showing that prompt; `setup` runs on the app before the prompt opens.
fn prompted_after(
    id: i64,
    setup: impl FnOnce(&mut App, &Workers),
) -> (egui_kittest::Harness<'static, App>, Workers) {
    let (mut app, workers) = app_on_test_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(id);
    save_profile(
        &mut app,
        &profile(Some(id), "clients", "example", Environment::Test, true),
    );
    setup(&mut app, &workers);
    app.apply_tree_action(TreeAction::Connect(id));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    (harness, workers)
}

/// [`prompted_after`] with nothing set up.
fn prompted(id: i64) -> (egui_kittest::Harness<'static, App>, Workers) {
    prompted_after(id, |_, _| {})
}

/// The password the worker of the last connect was asked to open with.
fn connected_with(workers: &Workers) -> Option<String> {
    let (sent, _events) = workers.last()?;
    match sent.try_recv().ok()? {
        Command::Connect(cfg) => Some(cfg.password),
        _ => None,
    }
}

// Enter in the prompt must connect with the typed password; a prompt whose Enter is lost leaves the
// profile unreachable. (The focus-request ordering behind the original bug does not reproduce here.)
#[test]
fn enter_in_the_password_prompt_connects_with_the_typed_password() {
    let (mut harness, workers) = prompted(8101);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);

    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);

    assert_eq!(connected_with(&workers).as_deref(), Some("secret"));
    let app = harness.state();
    assert!(app.password_prompt.is_none());
    assert_eq!(
        app.session_passwords.get(&8101).map(String::as_str),
        Some("secret")
    );
}

// A prompt without a visible Connect leaves a mouse user nothing to press; an empty password is a
// valid answer (a login without one) and must be sent, not refused.
#[test]
fn clicking_connect_in_the_password_prompt_connects_even_with_an_empty_password() {
    let (mut harness, workers) = prompted(8102);

    harness
        .get_by_label(crate::ui::password_prompt::CONNECT)
        .click();
    harness.run_steps(3);

    assert_eq!(connected_with(&workers).as_deref(), Some(""));
    assert!(harness.state().password_prompt.is_none());
}

// Cancel is a way out: one that connects anyway, keeps a typed password or keeps the prompt traps
// the user.
#[test]
fn cancel_closes_the_password_prompt_without_connecting() {
    let (mut harness, workers) = prompted(8103);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);

    harness
        .get_by_label(crate::ui::password_prompt::CANCEL)
        .click();
    harness.run_steps(3);

    assert!(harness.state().password_prompt.is_none());
    assert!(harness.state().session_passwords.is_empty());
    assert!(connected_with(&workers).is_none());
}

// Esc is the other way out and must behave as Cancel does.
#[test]
fn esc_closes_the_password_prompt_without_connecting() {
    let (mut harness, workers) = prompted(8104);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);

    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);

    assert!(harness.state().password_prompt.is_none());
    assert!(harness.state().session_passwords.is_empty());
    assert!(connected_with(&workers).is_none());
}

// The keys of the prompt must not also reach the editor behind it: Ctrl+Enter there runs the
// user's query on another connection.
#[test]
fn ctrl_enter_in_the_password_prompt_does_not_run_the_editor_behind_it() {
    let mut open = None;
    let (mut harness, _workers) = prompted_after(8105, |app, workers| {
        open = Some(open_connection(
            app,
            workers,
            profile(Some(8106), "clients", "open", Environment::Test, true),
        ));
        app.tabs.active().profile_id = Some(8106);
        app.tabs.active().editor.set_text("SELECT 1".to_owned());
    });
    let (sent, _events) = open.expect("the other connection is open");

    let before = harness.state_mut().tabs.active().editor.text.clone();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Enter);
    harness.run_steps(3);

    let ran = sent
        .try_iter()
        .filter(|command| matches!(command, Command::Execute { .. }))
        .count();
    assert_eq!(ran, 0, "nothing was run");
    assert_eq!(harness.state_mut().tabs.active().editor.text, before);
}

// Under the prompt, Enter connects the prompted profile once and nothing else. (kittest gives a
// tree row no key focus, so the tree half of the modal key guard is covered by the editor test.)
#[test]
fn enter_in_the_password_prompt_does_not_click_the_focused_tree_row_behind_it() {
    let (mut app, workers) = app_on_test_workers();
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(8108);
    save_profile(
        &mut app,
        &profile(Some(8108), "clients", "example", Environment::Test, true),
    );
    save_profile(
        &mut app,
        &profile(Some(8109), "clients", "other", Environment::Test, true),
    );
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(2);
    harness.get_by_label("other").focus();
    harness.run_steps(2);
    harness
        .state_mut()
        .apply_tree_action(TreeAction::Connect(8108));
    harness.run_steps(3);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);

    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);

    assert_eq!(connected_with(&workers).as_deref(), Some("secret"));
    assert!(workers.last().is_none(), "no second connect");
}

// A guard that swallows keys for good, or never hands them back, breaks every shortcut or the
// modal itself: keys pass with no modal open, and come back to the modal when one is.
#[test]
fn keys_are_held_only_while_a_modal_is_open_and_handed_back() {
    let ctx = egui::Context::default();
    let enter = || {
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let seen = |ctx: &egui::Context, events: Vec<egui::Event>| {
        let mut during = 0;
        let mut after = 0;
        let output = ctx.run_ui(window_input(events), |ui| {
            let held = hold_keys_for_modal(ui.ctx());
            during = ui.input(|input| input.num_presses(egui::Key::Enter));
            release_keys(ui.ctx(), held);
            after = ui.input(|input| input.num_presses(egui::Key::Enter));
        });
        output.drop_without_applying_deltas();
        (during, after)
    };

    assert_eq!(seen(&ctx, enter()), (1, 1), "no modal: the key passes");

    let output = ctx.run_ui(window_input(Vec::new()), |ui| {
        egui::Modal::new(egui::Id::unique("held")).show(ui.ctx(), |ui| ui.label("open"));
    });
    output.drop_without_applying_deltas();

    assert_eq!(seen(&ctx, enter()), (0, 1), "a modal: held, then returned");
}

// A wrong password kept for the session is sent again by every reconnect and never asked for
// again: the failure the worker reports has to take it back.
#[test]
fn a_login_failure_after_the_prompt_drops_the_typed_password_and_asks_again() {
    let (mut harness, workers) = prompted(8107);
    harness.event(egui::Event::Text("wrong".to_owned()));
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    let (_sent, events) = workers.last().expect("the typed password opened a worker");

    events
        .send(Event::ConnectFailed {
            message: "login failed for user 'sa'".to_owned(),
        })
        .unwrap();
    harness.run_steps(2);

    let app = harness.state_mut();
    assert!(app.session_passwords.is_empty(), "the wrong one is gone");
    app.apply_tree_action(TreeAction::Connect(8107));
    assert!(app.password_prompt.is_some(), "the next click asks again");
}

// A refused write must be told while the connection stays open, or the user believes it was saved.
#[test]
fn a_failing_keychain_write_shows_in_the_status_line_and_keeps_the_connection() {
    let (mut harness, workers) = prompted(8120);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    let (_sent, events) = workers.last().expect("a worker opened");

    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .expect("worker alive");
    harness.run_steps(2);

    let app = harness.state_mut();
    assert!(status_says(
        app,
        crate::ui::app::connection::PASSWORD_NOT_STORED
    ));
    assert!(!app.links.is_empty());
}
