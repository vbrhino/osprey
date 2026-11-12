use super::super::run::TAB_GONE;
use super::*;

// a run request while a query runs, or with nothing to run it on, would leave the worker
// streaming two queries at once, or fail on the server instead of in the UI; the tabs of the
// replaced query would then index a set the new one never has.
#[test]
fn a_query_starts_only_when_connected_and_idle() {
    let (mut app, sent, _events) = app_on_test_channels();

    app.run("SELECT 1".to_owned());
    assert!(sent.try_recv().is_err(), "not connected: nothing to run on");
    assert_eq!(link_mut(&mut app).session.status, Status::Idle);

    link_mut(&mut app).session.server = Some("Microsoft SQL Server 2022".to_owned());
    app.tab = ResultsTab::Set(2);
    app.run("SELECT 1".to_owned());
    let command = sent
        .try_recv()
        .expect("connected and idle: the query goes out");
    let Command::Execute { query_id, sql, .. } = command else {
        panic!("a run request sends Command::Execute");
    };
    assert_eq!(query_id, 1);
    assert_eq!(sql, "SELECT 1");
    assert!(link_mut(&mut app).session.is_running());
    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the tabs start over with the query"
    );

    app.run("SELECT 2".to_owned());
    assert!(
        sent.try_recv().is_err(),
        "a running query is not interrupted"
    );
}

// a DB thread that is gone takes no command: dropping the command silently leaves the UI
// Running forever, because run() already started the query.
#[test]
fn a_command_to_a_stopped_db_thread_fails_the_query() {
    let (mut app, sent, _events) = app_on_test_channels();
    drop(sent);

    connected_query(&mut app, "SELECT 1");
    assert!(matches!(
        link_mut(&mut app).session.status,
        Status::Failed(_)
    ));
}

// a run never starts in a tab nobody asked it in: the tab the question was asked in is closed, so
// the confirmed script runs nowhere, and the tab now on screen neither runs it nor files it.
#[test]
fn a_question_whose_tab_is_closed_runs_in_no_tab() {
    let (mut app, workers) = app_on_test_workers();
    let (sent_shop, _events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(43), "", "shop", Environment::Production, false),
        "reporting",
    );
    let (sent_orders, _events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(44), "", "orders", Environment::Production, false),
        "sandbox",
    );
    app.tabs.select(0);
    app.run("DELETE FROM t".to_owned());
    assert!(app.confirm.is_some(), "prod asks before it writes");
    let last = app
        .link(43)
        .expect("the connection the question was asked on")
        .session
        .status
        .clone();

    app.tabs.close(0);
    assert_eq!(
        app.tabs.active().profile_id,
        Some(44),
        "the tab now on screen belongs to the other connection"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    assert!(
        no_run_sent(&sent_shop),
        "the answered question sends nothing"
    );
    assert!(
        no_run_sent(&sent_orders),
        "and least of all to the connection now on screen"
    );
    assert_eq!(
        app.link(43)
            .expect("the connection the question was asked on")
            .session
            .status,
        last,
        "its session keeps its last query"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Idle,
        "the tab on screen is left alone"
    );
    assert!(
        names(&texts(|ui| app.show_status(ui)), TAB_GONE),
        "the refusal is on the status line"
    );
    assert!(
        store(&app)
            .history(&test_key("reporting"), "", 10)
            .expect("the log reads")
            .is_empty(),
        "a refused run is not filed in the log"
    );
}

// the confirmed script starts in the tab that asked for it: with another tab of the same connection
// on screen, starting the query in the tab now shown would put its rows in a buffer the user never
// ran.
#[test]
fn a_confirmed_run_starts_in_the_tab_that_asked_and_not_the_tab_on_screen() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, _events) = connect(
        &mut app,
        &workers,
        profile(Some(48), "", "shop", Environment::Production, false),
        "reporting",
    );
    app.run("DELETE FROM t".to_owned());
    let asked = app.tabs.active().id;
    app.tabs.add();
    assert_ne!(
        app.tabs.active().id,
        asked,
        "another tab of the same connection is on screen"
    );

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    assert_eq!(sent_execute(&sent).0, "DELETE FROM t");
    assert_eq!(
        app.tabs.active().id,
        asked,
        "the tab that asked is on screen again"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Running { rows: 0 },
        "and that tab is the one that runs"
    );
    app.tabs.select(1);
    assert_eq!(
        app.tabs.active().status,
        Status::Idle,
        "the tab that was on screen runs nothing"
    );
}

// a tab keeps its query across a closed connection: running in it opens that connection first and
// runs the script once the server names the database it runs in, instead of losing what the user
// pressed Run on.
#[test]
fn a_run_in_a_tab_of_a_closed_connection_opens_it_and_runs_when_it_is_connected() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_profile(&profile(Some(45), "", "shop", Environment::Test, false))
        .expect("the profile is saved");
    let (mut app, workers) = app_on_workers(Some(store), None);
    app.tabs.active().profile_id = Some(45);

    app.run("SELECT id FROM dbo.orders".to_owned());
    let (sent, events) = workers.last().expect("the connection the run asked for");
    assert!(no_run_sent(&sent), "the run waits for its connection");

    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    events
        .send(Event::ContextChanged(test_key("shop")))
        .unwrap();
    app.drain_events();

    assert_eq!(
        sent_execute(&sent).0,
        "SELECT id FROM dbo.orders",
        "the run goes out when its connection is there"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Running { rows: 0 },
        "and starts in the tab that asked for it"
    );
}

// a run held for a connection that is still opening belongs to the tab that asked for it: when the
// user moved on to another tab, the script must not start in the tab that happens to be there.
#[test]
fn a_held_run_does_not_start_in_a_tab_the_user_switched_to() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_profile(&profile(Some(49), "", "shop", Environment::Test, false))
        .expect("the profile is saved");
    let (mut app, workers) = app_on_workers(Some(store), None);
    app.tabs.active().profile_id = Some(49);

    app.run("SELECT id FROM dbo.orders".to_owned());
    let (sent, events) = workers.last().expect("the connection the run asked for");
    app.tabs.add();

    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    events
        .send(Event::ContextChanged(test_key("shop")))
        .unwrap();
    app.drain_events();

    assert!(no_run_sent(&sent), "the held run is dropped, not run here");
    assert_eq!(
        app.tabs.active().status,
        Status::Idle,
        "and the tab now on screen runs nothing"
    );
}

// a run held for a connection that never opened dies with it: the next connection of the same
// profile is another session, and the script the user asked in the failed one is not part of it.
#[test]
fn a_held_run_dies_with_the_connection_that_never_opened() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_profile(&profile(Some(50), "", "shop", Environment::Test, false))
        .expect("the profile is saved");
    let (mut app, workers) = app_on_workers(Some(store), None);
    app.tabs.active().profile_id = Some(50);

    app.run("SELECT id FROM dbo.orders".to_owned());
    let (_sent, events) = workers.last().expect("the connection the run asked for");
    events
        .send(Event::ConnectFailed {
            message: "tcp connect failed".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(
        app.links.is_empty(),
        "the failed attempt leaves no connection"
    );

    app.connect(profile(Some(50), "", "shop", Environment::Test, false));
    let (sent, events) = workers.last().expect("the worker of the second attempt");
    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    events
        .send(Event::ContextChanged(test_key("shop")))
        .unwrap();
    app.drain_events();

    assert!(no_run_sent(&sent), "the held run does not come back");
    assert_eq!(
        app.tabs.active().status,
        Status::Idle,
        "and no tab starts a query"
    );
}

// two connections stream at once: the rows of a query belong to the tab of the connection that ran
// it, and every link drains its own channel, so one slow server does not hold up the other's grid.
#[test]
fn rows_of_a_query_land_in_the_tab_of_their_connection_while_another_runs() {
    let (mut app, workers) = app_on_test_workers();
    let (_sent_shop, events_shop) = connect(
        &mut app,
        &workers,
        profile(Some(46), "", "shop", Environment::Test, false),
        "shop",
    );
    app.run("SELECT a FROM dbo.orders".to_owned());
    let shop_query = app.link(46).expect("the first connection").session.query_id;

    let (_sent_orders, events_orders) = connect(
        &mut app,
        &workers,
        profile(Some(47), "", "orders", Environment::Test, false),
        "reporting",
    );
    app.run("SELECT b FROM dbo.customers".to_owned());
    let orders_query = app
        .link(47)
        .expect("the second connection")
        .session
        .query_id;

    events_shop
        .send(Event::ResultStarted {
            query_id: shop_query,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events_shop
        .send(Event::Rows {
            query_id: shop_query,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    events_orders
        .send(Event::ResultStarted {
            query_id: orders_query,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events_orders
        .send(Event::Rows {
            query_id: orders_query,
            set_index: 0,
            rows: chunk(1, 5, "y"),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        5,
        "the rows of the second connection land in its own tab"
    );
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().sets[0].row_count(),
        3,
        "while the first connection fills its own tab"
    );
    assert!(
        app.link(46).is_some_and(|link| link.session.is_running())
            && app.link(47).is_some_and(|link| link.session.is_running()),
        "both connections still run their own query"
    );
}

// the worker answers a whole query between two frames: draining one event per frame leaves
// the grid, the tabs and the status line behind, or never catches up at all.
#[test]
fn one_drain_hands_over_every_queued_event() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT a, b FROM t");

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(2),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(2, 3, "x"),
        })
        .unwrap();
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(1_500),
            total_rows: 3,
        })
        .unwrap();
    app.drain_events();

    assert_eq!(app.tabs.active().sets[0].row_count(), 3);
    assert_eq!(
        link_mut(&mut app).session.status,
        Status::Done {
            rows: 3,
            elapsed: Duration::from_millis(1_500)
        }
    );
}

// the cache is keyed by set index, so it belongs to the query: a new query whose first set
// arrives before the app draws again would otherwise be drawn with the widths of the set it
// replaced — a different column count misaligns every cell against the grid's own assert.
#[test]
fn a_new_query_drops_the_widths_of_the_one_it_replaces() {
    let (mut app, _sent, events) = app_on_test_channels();

    let first = connected_query(&mut app, "SELECT a, b, c FROM t");
    events
        .send(Event::ResultStarted {
            query_id: first,
            set_index: 0,
            columns: columns(3),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id: first,
            set_index: 0,
            rows: chunk(3, 5, "x"),
        })
        .unwrap();
    app.drain_events();
    app.ensure_widths(ResultsTab::Set(0), CHAR_WIDTH);
    assert_eq!(app.widths[0].len(), 3);

    events
        .send(Event::QueryDone {
            query_id: first,
            elapsed: Duration::from_millis(1),
            total_rows: 5,
        })
        .unwrap();
    app.drain_events();

    let second = connected_query(&mut app, "SELECT a, b, c, d, e FROM u");
    events
        .send(Event::ResultStarted {
            query_id: second,
            set_index: 0,
            columns: columns(5),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id: second,
            set_index: 0,
            rows: chunk(5, 1, "y"),
        })
        .unwrap();
    app.drain_events();
    app.ensure_widths(ResultsTab::Set(0), CHAR_WIDTH);
    assert_eq!(app.widths[0].len(), 5, "the new set is sampled on its own");
}

// widths are sampled once per set: resampling as more rows stream in makes the columns jump
// under the cursor, and sampling a set without rows fixes its widths before its content is known.
#[test]
fn a_set_is_sampled_once_and_only_once_it_has_rows() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT a FROM t");

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    app.drain_events();
    app.ensure_widths(ResultsTab::Set(0), CHAR_WIDTH);
    assert!(app.widths[0].is_empty(), "no rows yet: nothing sampled");

    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 4, "value"),
        })
        .unwrap();
    app.drain_events();
    app.ensure_widths(ResultsTab::Set(0), CHAR_WIDTH);
    let sampled = app.widths[0].clone();
    assert_eq!(sampled.len(), 1);

    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 9, "a much wider value than before"),
        })
        .unwrap();
    app.drain_events();
    app.ensure_widths(ResultsTab::Set(0), CHAR_WIDTH);
    assert_eq!(
        app.widths[0], sampled,
        "the set keeps the widths it was sampled at"
    );
}

// the status line is what tells the user what a query cost: the card asks for two decimals
// of seconds, and a running count that keeps growing.
#[test]
fn the_status_line_counts_rows_and_shows_two_decimal_seconds() {
    assert_eq!(status_text(&Status::Idle), None);
    assert_eq!(
        status_text(&Status::Running { rows: 7 }).as_deref(),
        Some("7 rows…")
    );
    assert_eq!(
        status_text(&Status::Done {
            rows: 10,
            elapsed: Duration::from_millis(1_500),
        })
        .as_deref(),
        Some("10 rows in 1.50 s")
    );
    assert_eq!(
        status_text(&Status::Failed("Incorrect syntax near 'SELCT'.".to_owned())).as_deref(),
        Some("Incorrect syntax near 'SELCT'.")
    );
}

// every open connection's thread ends on `Shutdown`, not only the last one the window looked at:
// a thread left behind keeps its server connection open after the window is gone.
#[test]
fn on_exit_ends_every_db_thread() {
    let ctx = egui::Context::default();
    let (mut app, _workers) = app_on_workers(
        Some(Store::open_in_memory().expect("in memory store")),
        None,
    );
    let threads: Vec<Sender<Command>> = [801, 802]
        .iter()
        .map(|id| {
            let handle = worker::spawn({
                let ctx = ctx.clone();
                move || ctx.request_repaint()
            });
            let commands = handle.commands.clone();
            app.links.push(new_link(
                handle,
                profile(Some(*id), "", "example", Environment::Test, false),
            ));
            commands
        })
        .collect();

    eframe::App::on_exit(&mut app, None);

    for commands in threads {
        let deadline = Instant::now() + Duration::from_secs(5);
        while commands.send(Command::Disconnect).is_ok() {
            if Instant::now() >= deadline {
                panic!("a DB thread still takes commands after on_exit");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

// The chip is only worth what a run feeds it: a run that never reaches `session_set` leaves a
// limited session looking default.
#[test]
fn a_run_that_sets_rowcount_shows_the_chip_until_the_connection_is_reopened() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    assert_eq!(link(&app).session_set.chip(), None);

    app.run("SET ROWCOUNT 2".to_owned());
    assert_eq!(link(&app).session_set.chip().as_deref(), Some("ROWCOUNT 2"));
    finish_query(&mut app, &events);

    events
        .send(Event::Connected {
            server: SERVER.to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        link(&app).session_set.chip(),
        None,
        "a fresh server session has no options set"
    );
}

// A cancel makes the worker open a fresh server session: a chip that survives it names options the
// server no longer has.
#[test]
fn a_cancelled_run_clears_the_chip() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    app.run("SET SHOWPLAN_XML ON".to_owned());
    finish_query(&mut app, &events);
    app.run("SELECT 1".to_owned());
    app.request_cancel();

    events
        .send(Event::QueryFailed {
            query_id: link_mut(&mut app).session.query_id,
            message: "cancelled".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(link(&app).session_set.chip(), None);
}
