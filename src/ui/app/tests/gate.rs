use super::*;
use crate::ui::run_gate::DONT_ASK;

// the override is spent by the run it was asked for: a toggle that stayed on would let every
// later script of that connection write, after the user said yes to one.
#[test]
fn the_override_toggle_asks_once_and_sends_allow_write_for_that_run_only() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Acceptance, true, "reporting");
    link_mut(&mut app).override_on = true;

    app.run("INSERT INTO t VALUES (1)".to_owned());
    assert!(
        sent.try_recv().is_err(),
        "an override is asked for before it runs"
    );
    assert!(
        !link_mut(&mut app).override_on,
        "the toggle is spent by the run it was asked for"
    );
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the override question is open")
            .dialog
            .kind(),
        ConfirmKind::Override,
        "the question names what it asks"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    let (sql, allow_write) = sent_execute(&sent);
    assert_eq!(
        sql, "INSERT INTO t VALUES (1)",
        "Confirm sends the script the dialog showed"
    );
    assert!(allow_write, "the override run is the one allowed to write");

    finish_query(&mut app, &events);
    app.run("INSERT INTO u VALUES (1)".to_owned());
    let (_, allow_write) = sent_execute(&sent);
    assert!(!allow_write, "the override does not outlive its run");
}

// Cancel in the dialog is the answer that must cost nothing: a script that went out anyway
// wrote to the database the user just said no to, and the log would list a query nobody ran.
#[test]
fn cancelling_the_dialog_sends_and_records_nothing() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    let key = test_key("reporting");
    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();
    assert!(
        app.confirm_writes_on(APP_PROFILE),
        "prod asks before it writes"
    );

    app.run("DELETE FROM t".to_owned());
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the write question is open")
            .dialog
            .kind(),
        ConfirmKind::Write
    );

    app.run("DROP TABLE invoices".to_owned());
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the open question stays open")
            .dialog
            .sql(),
        "DELETE FROM t",
        "a run asked for while the question is open replaces no script"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    frame_of(|ui| app.show_confirm(ui), &ctx, vec![esc()]);

    assert!(app.confirm.is_none(), "the answered dialog is gone");
    assert!(no_run_sent(&sent), "a cancelled question sends no run");
    assert!(
        store(&app)
            .history(&key, "", 10)
            .expect("history")
            .is_empty(),
        "and records no query"
    );
}

// the decided allow_write comes from the kind of the question: a write question confirms a write
// the connection itself allows, so sending an override with it skips a gate for nobody.
#[test]
fn confirming_a_write_question_sends_no_override() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    app.run("UPDATE t SET a = 1".to_owned());
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    let (sql, allow_write) = sent_execute(&sent);
    assert_eq!(sql, "UPDATE t SET a = 1");
    assert!(!allow_write, "a confirmed write is not an override");
}

// the override is a read-only connection's only way to write: shown on a writable connection it
// offers a confirmation for a run no gate blocks, and missing on a read-only one it leaves a
// legitimate write unrunnable.
#[test]
fn the_editor_bar_offers_the_override_only_on_a_read_only_connection() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let drawn = texts(|ui| app.show_editor_bar(ui));
    assert!(!names(&drawn, OVERRIDE), "{drawn:?}");

    connect_as(&mut app, Environment::Acceptance, false, "reporting");
    let drawn = texts(|ui| app.show_editor_bar(ui));
    assert!(!names(&drawn, OVERRIDE), "{drawn:?}");

    link_mut(&mut app).profile = profile(Some(1), "", "example", Environment::Acceptance, true);
    let drawn = texts(|ui| app.show_editor_bar(ui));
    assert!(names(&drawn, OVERRIDE), "{drawn:?}");

    let ctx = egui::Context::default();
    let toggle = text_center(&ctx, |ui| app.show_editor_bar(ui), OVERRIDE);
    frame_of(
        |ui| app.show_editor_bar(ui),
        &ctx,
        press_and_release(toggle),
    );
    assert!(
        link_mut(&mut app).override_on,
        "the toggle holds the override"
    );
}

// acc and prod start confirming writes, but only where nobody has chosen: storing over a stored
// "off" undoes that choice, and storing for an environment that is not sensitive asks where
// nothing is sensitive.
#[test]
fn a_sensitive_database_starts_confirming_writes_only_when_unset() {
    for environment in [Environment::Acceptance, Environment::Production] {
        let (mut app, _sent, events) = app_on_test_channels();
        link_mut(&mut app).profile = profile(Some(1), "", "example", environment, false);
        let sensitive = test_key("reporting");
        let chosen = test_key("sandbox");
        store(&app)
            .set_confirm_writes(APP_PROFILE, &chosen.database, false)
            .expect("a choice was made before");

        events.send(Event::ContextChanged(sensitive)).unwrap();
        app.drain_events();
        assert_eq!(
            store(&app)
                .confirm_writes(APP_PROFILE, "reporting")
                .expect("setting"),
            Some(true),
            "{environment:?} starts confirming writes"
        );
        assert!(
            app.confirm_writes_on(APP_PROFILE),
            "and the app shows what it stored"
        );

        events.send(Event::ContextChanged(chosen)).unwrap();
        app.drain_events();
        assert_eq!(
            store(&app)
                .confirm_writes(APP_PROFILE, "sandbox")
                .expect("setting"),
            Some(false),
            "{environment:?} leaves a stored choice alone"
        );
        assert!(
            !app.confirm_writes_on(APP_PROFILE),
            "the app follows the store"
        );
    }

    let (mut app, _sent, events) = app_on_test_channels();
    link_mut(&mut app).profile = profile(Some(1), "", "example", Environment::Local, false);
    let local = test_key("playground");
    events.send(Event::ContextChanged(local.clone())).unwrap();
    app.drain_events();
    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, &local.database)
            .expect("setting"),
        None,
        "a local database gets no setting at all"
    );
    assert!(!app.confirm_writes_on(APP_PROFILE), "unset means off");
}

// a setting the store will not answer is unknown, and an unknown database of a sensitive
// environment is asked about rather than trusted: falling back to off drops the safety gate at
// the moment the store breaks.
#[test]
fn an_unreadable_setting_still_confirms_a_sensitive_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    store(&app)
        .conn()
        .execute("DROP TABLE db_settings", [])
        .expect("db_settings gone");
    link_mut(&mut app).profile = profile(Some(1), "", "example", Environment::Production, false);
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    assert!(
        app.confirm_writes_on(APP_PROFILE),
        "prod is asked about when its setting cannot be read"
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("confirm writes is not shown: ")),
        "{drawn:?}"
    );
}

// the acc/prod default is a promise the app cannot keep without the store: with nothing stored the
// database is not confirmed, and only the red line tells the user the gate they expected is not
// there.
#[test]
fn a_default_the_store_refuses_leaves_the_database_unconfirmed_and_says_so() {
    let (mut app, _sent, events) = app_on_test_channels();
    store_that_takes_no_settings(store(&app));
    link_mut(&mut app).profile = profile(Some(1), "", "example", Environment::Production, false);
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    assert!(
        !app.confirm_writes_on(APP_PROFILE),
        "a default that was not stored confirms nothing"
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("confirm writes is not saved: ")),
        "{drawn:?}"
    );
}

// a toggle the store refuses must not flip the bar: a label reading "on" the store never saved
// promises a confirmation that will never come.
#[test]
fn a_refused_confirm_writes_toggle_leaves_the_bar_where_the_store_is() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();
    store(&app)
        .conn()
        .execute("DROP TABLE db_settings", [])
        .expect("db_settings gone");

    let ctx = egui::Context::default();
    let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: off");
    frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));

    assert!(
        names(&texts(|ui| app.show_connection(ui)), "Confirm writes: off"),
        "the bar stays where the store is"
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("confirm writes is not saved: ")),
        "{drawn:?}"
    );
}

// the question names the database its script runs in, and the override was ticked for one
// connection: left behind, they would run a script the user agreed to somewhere else, or carry an
// earlier yes into the next profile.
#[test]
fn a_database_switch_or_a_new_connection_retires_the_question_and_the_override() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Acceptance, true),
        "reporting",
    );
    store(&app)
        .set_confirm_writes(APP_PROFILE, "sandbox", true)
        .expect("a setting was chosen before");
    link_mut(&mut app).override_on = true;
    app.run("INSERT INTO t VALUES (1)".to_owned());
    assert!(app.confirm.is_some(), "the override question is open");

    events
        .send(Event::ContextChanged(test_key("sandbox")))
        .unwrap();
    app.drain_events();
    assert!(
        app.confirm.is_none(),
        "a switch drops the question about another database"
    );
    assert!(no_run_sent(&sent), "and nothing runs with it");
    assert!(
        app.confirm_writes_on(APP_PROFILE),
        "the switch takes the setting of the database it landed in"
    );

    link_mut(&mut app).override_on = true;
    app.run("INSERT INTO u VALUES (1)".to_owned());
    assert!(app.confirm.is_some(), "the next question is open");
    events.send(Event::Disconnected).unwrap();
    app.drain_events();
    assert!(
        app.links.is_empty(),
        "a connection that drops mid-question leaves no link behind"
    );
    assert!(app.confirm.is_none(), "and no question of that connection");
    assert!(no_run_sent(&sent), "and no run with it");

    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Acceptance, true),
        "reporting",
    );
    assert!(
        !link_mut(&mut app).override_on,
        "a new connection starts without the override of the one before"
    );
    link_mut(&mut app).override_on = true;
    app.run("INSERT INTO v VALUES (1)".to_owned());
    assert!(
        app.confirm.is_some(),
        "a question asked on the new connection"
    );
    link_mut(&mut app).override_on = true;
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2025".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        app.confirm.is_none(),
        "a connection that replaces the one it was asked on drops that question too"
    );
    assert!(no_run_sent(&sent), "and runs nothing for it");
    assert!(
        !link_mut(&mut app).override_on,
        "and the override of the connection before it"
    );
}

// the answer to a question goes to the connection it was asked on: a user who switches to a tab of
// another connection before answering would otherwise run the script they agreed to there.
#[test]
fn answering_the_dialog_after_switching_tabs_sends_to_the_connection_it_was_asked_on() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(55), "", "shop", Environment::Production, false),
        "reporting",
    );
    app.run("DELETE FROM t".to_owned());
    assert!(app.confirm.is_some(), "prod asks before it writes");

    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(56), "", "orders", Environment::Production, false),
        "sandbox",
    );
    assert_eq!(
        app.tabs.active().profile_id,
        Some(56),
        "the tab on screen now belongs to the other connection"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    assert_eq!(
        sent_execute(&sent_shop).0,
        "DELETE FROM t",
        "the answer goes to the connection it was asked on"
    );
    assert!(
        no_run_sent(&sent_orders),
        "and nothing runs on the connection now on screen"
    );
    assert_eq!(
        app.tabs.active().profile_id,
        Some(55),
        "the run starts in the tab that asked for it"
    );
}

// the override was ticked on one connection: answered after a tab switch it still runs its script
// on that connection, with the write allowed, and the other connection neither runs nor takes the
// override.
#[test]
fn answering_an_override_after_switching_tabs_allows_the_write_on_that_connection_only() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(57), "", "shop", Environment::Test, true),
        "reporting",
    );
    link_mut(&mut app).override_on = true;
    app.run("INSERT INTO t VALUES (1)".to_owned());
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the override question is open")
            .dialog
            .kind(),
        ConfirmKind::Override,
        "a write on a read-only connection asks for the override"
    );

    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(58), "", "orders", Environment::Test, true),
        "sandbox",
    );
    link_mut(&mut app).override_on = true;

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    let (sql, allow_write) = sent_execute(&sent_shop);
    assert_eq!(sql, "INSERT INTO t VALUES (1)");
    assert!(
        allow_write,
        "the override travels with the run it was ticked for"
    );
    assert!(
        no_run_sent(&sent_orders),
        "the other connection runs nothing"
    );
    assert!(
        app.link(58).expect("the other connection").override_on,
        "and spends no override the other connection ticked for its own run"
    );
}

// the bar is where the setting of the database queries run in is visible and reachable: a label
// that flips without the store, or a store write the label never shows, leaves the user guessing
// which of their runs will be asked about; without a named database there is nothing to toggle.
#[test]
fn the_bar_shows_and_toggles_confirm_writes_for_the_current_database() {
    let (mut app, _sent, events) = app_on_test_channels();
    link_mut(&mut app).profile = profile(Some(1), "", "example", Environment::Local, false);
    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    let drawn = texts(|ui| app.show_connection(ui));
    assert!(
        !drawn.iter().any(|text| text.starts_with("Confirm writes")),
        "no database named: no toggle: {drawn:?}"
    );

    let key = test_key("reporting");
    events.send(Event::ContextChanged(key.clone())).unwrap();
    app.drain_events();

    let drawn = texts(|ui| app.show_connection(ui));
    assert!(names(&drawn, "Confirm writes: off"), "{drawn:?}");

    let ctx = egui::Context::default();
    let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: off");
    frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));
    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, &key.database)
            .expect("setting"),
        Some(true),
        "the click reaches the store"
    );
    assert!(
        names(&texts(|ui| app.show_connection(ui)), "Confirm writes: on"),
        "and the bar shows it"
    );

    let label = text_center(&ctx, |ui| app.show_connection(ui), "Confirm writes: on");
    frame_of(|ui| app.show_connection(ui), &ctx, press_and_release(label));
    assert_eq!(
        store(&app)
            .confirm_writes(APP_PROFILE, &key.database)
            .expect("setting"),
        Some(false),
        "the second click puts it back"
    );
}

// a running query has to be stoppable from the UI: the flag is the only channel to a thread that
// reads no commands while it is inside a query, and a bar without the button or Esc leaves the
// user waiting for a query they gave up on. Idle, that way out is not there to click and Esc is
// left to the rest of the window.
#[test]
fn the_cancel_button_and_esc_ask_the_worker_to_stop() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    assert!(
        !names(&texts(|ui| app.show_editor_bar(ui)), CANCEL),
        "no query running: no way out offered"
    );

    app.run("SELECT 1".to_owned());

    let drawn = texts(|ui| app.show_editor_bar(ui));
    assert!(names(&drawn, CANCEL), "a running query offers a way out");

    let ctx = egui::Context::default();
    let button = text_center(&ctx, |ui| app.show_editor_bar(ui), CANCEL);
    frame_of(
        |ui| app.show_editor_bar(ui),
        &ctx,
        press_and_release(button),
    );
    assert!(
        link_mut(&mut app).cancel_flag().load(Ordering::Relaxed),
        "the button sets the flag"
    );

    finish_query(&mut app, &events);
    // the DB thread clears the flag when it takes the next command; the test does it here.
    link_mut(&mut app)
        .cancel_flag()
        .store(false, Ordering::Relaxed);
    assert!(
        !names(&texts(|ui| app.show_editor_bar(ui)), CANCEL),
        "an answered query needs no way out"
    );
    frame_of(|ui| app.show_editor_bar(ui), &ctx, vec![esc()]);
    assert!(
        !link_mut(&mut app).cancel_flag().load(Ordering::Relaxed),
        "and Esc is left to the rest of the window"
    );

    app.run("SELECT 2".to_owned());
    frame_of(|ui| app.show_editor_bar(ui), &ctx, vec![esc()]);
    assert!(
        link_mut(&mut app).cancel_flag().load(Ordering::Relaxed),
        "while a query runs, Esc asks too"
    );
}

// "cancelling…" is a promise the DB thread has to answer: stuck on it the user never reads the
// "cancelled" the worker reported, nor the rows of the query that came after it.
#[test]
fn the_status_says_cancelling_until_the_worker_answers() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    app.run("SELECT 1".to_owned());
    app.request_cancel();

    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, CANCELLING), "{drawn:?}");
    assert!(
        !drawn.iter().any(|text| text.ends_with("rows…")),
        "it replaces the row count: {drawn:?}"
    );

    events
        .send(Event::QueryFailed {
            query_id: link_mut(&mut app).session.query_id,
            message: "cancelled".to_owned(),
        })
        .unwrap();
    app.drain_events();
    let drawn = texts(|ui| app.show_status(ui));
    assert!(!names(&drawn, CANCELLING), "the answer replaces it");
    assert!(names(&drawn, "cancelled"), "{drawn:?}");

    app.run("SELECT 2".to_owned());
    assert!(
        !names(&texts(|ui| app.show_status(ui)), CANCELLING),
        "a new query does not inherit the cancel"
    );
}

// Two containers behind one ServerName: keyed on the server, switching confirm-writes off on dev
// switches it off on prod.
#[test]
fn two_profiles_with_the_same_server_name_do_not_share_confirm_writes() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        profile(Some(75), "", "dev", Environment::Dev, false),
        "reporting",
    );
    connect(
        &mut app,
        &workers,
        profile(Some(76), "", "prod", Environment::Dev, false),
        "reporting",
    );

    app.set_confirm_writes(75, "reporting", true);

    assert!(app.confirm_writes_on(75));
    assert!(!app.confirm_writes_on(76), "the other profile stays off");
    assert_eq!(
        store(&app)
            .confirm_writes(76, "reporting")
            .expect("setting"),
        None
    );
}

// A script judged on the database it started in asks (or lets a write through) by the setting of
// `master` while the statement runs in `other`.
#[test]
fn a_write_after_use_is_judged_on_the_database_it_switched_to() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "master");
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    store(&app)
        .set_confirm_writes(APP_PROFILE, "other", true)
        .expect("other confirms");

    app.run("USE other; DELETE FROM t".to_owned());

    assert!(no_run_sent(&sent), "the write waits for an answer");
    assert_eq!(
        app.confirm
            .as_ref()
            .expect("the write question")
            .dialog
            .kind(),
        ConfirmKind::Write
    );

    app.confirm = None;
    app.set_confirm_writes(APP_PROFILE, "master", true);
    store(&app)
        .set_confirm_writes(APP_PROFILE, "other", false)
        .expect("other does not");
    app.run("USE other; DELETE FROM t".to_owned());

    let (sql, _) = sent_execute(&sent);
    assert_eq!(sql, "USE other; DELETE FROM t", "other's setting is off");
}

/// Whether the open question names `database` as the one its script runs in.
fn question_names(app: &mut App, database: &str) -> bool {
    let wanted = format!("Database: {database}");
    texts(|ui| app.show_confirm(ui)).contains(&wanted)
}

// Defaulting to off for a database nobody has seen lets a write to an unvisited prod database run
// unasked, and naming the starting database makes the user confirm against the wrong name.
#[test]
fn a_write_after_use_on_a_sensitive_profile_asks_by_default_and_names_that_database() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "master");
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();

    app.run("USE other; DELETE FROM t".to_owned());

    assert!(no_run_sent(&sent), "an unvisited prod database asks");
    assert!(question_names(&mut app, "other"), "the dialog names other");
}

// First Confirm wins: a loop that keeps only the first or last piece lets the master write through
// after `USE off_db`, or asks for a SELECT after `USE on_db`.
#[test]
fn a_mixed_script_asks_for_any_write_on_a_confirming_database_and_only_then() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "master");
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    app.set_confirm_writes(APP_PROFILE, "master", true);
    store(&app)
        .set_confirm_writes(APP_PROFILE, "off_db", false)
        .expect("off");
    store(&app)
        .set_confirm_writes(APP_PROFILE, "on_db", true)
        .expect("on");

    app.run("DELETE FROM t; USE off_db; SELECT 1".to_owned());
    assert!(no_run_sent(&sent), "the master write asks");
    assert!(question_names(&mut app, "master"));

    app.confirm = None;
    app.run("USE on_db; SELECT 1".to_owned());
    sent_execute(&sent);
}

// A cached setting wins over the store, whatever case the script spells the database in.
#[test]
fn use_judges_a_database_by_the_connections_cached_setting_in_any_case() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "master");
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    link_mut(&mut app)
        .confirm_writes
        .insert("prod".to_owned(), true);
    store(&app)
        .set_confirm_writes(APP_PROFILE, "prod", false)
        .expect("the store disagrees");

    app.run("USE PROD; DELETE FROM t".to_owned());

    assert!(no_run_sent(&sent), "the cached setting asks");
}

// The actual plan runs the script, so `USE other; DELETE` asks on other's setting like a run does.
#[test]
fn an_actual_plan_after_use_is_judged_on_the_database_it_switched_to() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Dev, false, "master");
    events
        .send(Event::ContextChanged(test_key("master")))
        .unwrap();
    app.drain_events();
    store(&app)
        .set_confirm_writes(APP_PROFILE, "other", true)
        .expect("other confirms");

    app.explain("USE other; DELETE FROM t".to_owned(), true);

    assert!(no_run_sent(&sent), "the plan waits for an answer");
    assert!(question_names(&mut app, "other"));
}

// A default stored once for the server name would leave the second prod profile unconfirmed.
#[test]
fn two_production_profiles_with_one_server_name_each_store_their_default() {
    let (mut app, workers) = app_on_test_workers();
    for (id, name) in [(75, "first"), (76, "second")] {
        connect(
            &mut app,
            &workers,
            profile(Some(id), "", name, Environment::Production, false),
            "reporting",
        );
    }

    for id in [75, 76] {
        assert_eq!(
            store(&app)
                .confirm_writes(id, "reporting")
                .expect("setting"),
            Some(true),
            "profile {id} stores its own default"
        );
    }
}

// the checkbox is the slow guard's own: a write or override dialog that grew one would offer to
// stop being asked about a table, which is not what those questions ask about.
#[test]
fn only_the_slow_question_offers_to_stop_being_asked() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    events
        .send(Event::ContextChanged(test_key("reporting")))
        .unwrap();
    app.drain_events();

    let ctx = egui::Context::default();
    app.run("UPDATE t SET a = 1".to_owned());
    let drawn = asked_texts(&mut app, &ctx);
    assert!(names(&drawn, "Confirm"), "a write question: {drawn:?}");
    assert!(
        !names(&drawn, DONT_ASK),
        "a write question offers no checkbox: {drawn:?}"
    );
    frame_of(|ui| app.show_confirm(ui), &ctx, vec![esc()]);

    link_mut(&mut app).override_on = true;
    app.run("INSERT INTO t VALUES (1)".to_owned());
    let drawn = asked_texts(&mut app, &ctx);
    assert!(names(&drawn, "Confirm"), "an override question: {drawn:?}");
    assert!(
        !names(&drawn, DONT_ASK),
        "an override question offers no checkbox: {drawn:?}"
    );
}

/// The text the open question draws, on the frame that lays it out.
fn asked_texts(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    frame_of(|ui| app.show_confirm(ui), ctx, Vec::new());
    frame_of(|ui| app.show_confirm(ui), ctx, Vec::new())
}
