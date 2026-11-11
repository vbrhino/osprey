use super::super::run::TAB_OF_ANOTHER_CONNECTION;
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
    assert!(matches!(link_mut(&mut app).session.status, Status::Failed(_)));
}

// a run whose tab belongs to another connection would run this server's query in that other tab
// and file a script the user never ran in the log: the app refuses it, sends nothing, and leaves
// the session and the tab as they were.
#[test]
fn a_run_in_a_tab_of_another_connection_is_refused() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "shop");
    let last = Status::Done {
        rows: 3,
        elapsed: Duration::from_millis(10),
    };
    link_mut(&mut app).session.status = last.clone();
    app.tabs.add_for(Some(5));
    let history = store(&app)
        .history(&test_key("shop"), "", 10)
        .expect("the log reads");

    app.run("SELECT id FROM dbo.orders".to_owned());

    assert!(sent.try_recv().is_err(), "nothing goes out");
    assert_eq!(
        link_mut(&mut app).session.status, last,
        "the session keeps its last query"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Idle,
        "the tab is left alone"
    );
    assert!(
        names(&texts(|ui| app.show_status(ui)), TAB_OF_ANOTHER_CONNECTION),
        "the refusal is on the status line"
    );
    assert_eq!(
        store(&app)
            .history(&test_key("shop"), "", 10)
            .expect("the log reads"),
        history,
        "a refused run is not filed in the log"
    );
}

// a plan request for a tab of another connection is refused the same way: an estimated plan runs
// nothing, so it is the request the worker would answer with a plan no tab holds.
#[test]
fn a_plan_request_in_a_tab_of_another_connection_is_refused() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "shop");
    let last = Status::Done {
        rows: 1,
        elapsed: Duration::from_millis(2),
    };
    link_mut(&mut app).session.status = last.clone();
    app.tabs.add_for(Some(5));

    app.explain("SELECT id FROM dbo.orders".to_owned(), false);

    assert!(no_run_sent(&sent), "no plan request goes out");
    assert_eq!(
        link_mut(&mut app).session.status, last,
        "the session keeps its last query"
    );
    assert!(
        names(&texts(|ui| app.show_status(ui)), TAB_OF_ANOTHER_CONNECTION),
        "the refusal is on the status line"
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
            app.links
                .push(new_link(handle, profile(Some(*id), "", "acerta", Environment::Test, false)));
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
