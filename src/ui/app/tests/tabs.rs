use super::super::run::ANOTHER_RUNNING;
use super::*;
use crate::store::tabs::SavedTab;
use crate::ui::icons;

/// A tab as the store holds it.
fn saved(title: &str, sql: &str) -> SavedTab {
    SavedTab {
        title: title.to_owned(),
        sql: sql.to_owned(),
        profile_id: None,
    }
}

/// The `Definition` the app sent, and the id its answer must carry.
fn sent_definition(sent: &Receiver<Command>) -> u64 {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Definition { request_id, .. } => Some(request_id),
            _ => None,
        })
        .expect("the app asks for the source")
}

// the tabs of the strip are the only way to another buffer: a strip the editor panel never draws
// leaves the other tabs unreachable.
#[test]
fn the_editor_draws_the_tab_strip_of_its_tabs() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.add();

    let drawn = texts(|ui| {
        app.show_editor(ui);
    });

    assert!(names(&drawn, "Query 1"), "{drawn:?}");
    assert!(names(&drawn, "Query 2"), "{drawn:?}");
}

// rows belong to the tab that ran the query: handing them to the tab on screen, or letting the
// status line follow the wrong tab, shows one tab's result as another's.
#[test]
fn rows_land_in_the_tab_that_ran_them_and_the_status_line_follows_them() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    app.tabs.add();

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.active().sets.is_empty(),
        "the tab on screen ran nothing"
    );
    app.tabs.select(0);
    assert_eq!(app.tabs.active().sets[0].row_count(), 3);

    // the session counts the same rows, so only a count it does not agree on tells whether the
    // status line reads the tab or the session.
    link_mut(&mut app).session.status = Status::Running { rows: 99 };
    app.tabs.select(1);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        names(&drawn, "3 rows…"),
        "the running tab reports: {drawn:?}"
    );
    assert!(!names(&drawn, "99 rows…"), "not the session: {drawn:?}");
}

// once no tab runs the query any more, the status line is the session's word about its last query:
// the session counts the rows of its query even when the tab that ran it was closed.
#[test]
fn the_status_line_falls_back_to_the_session_while_no_tab_runs_the_query() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    app.tabs.add();
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    app.tabs.close(0);

    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 4, "x"),
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "the tab that ran the query is gone"
    );
    assert!(app.tabs.active().sets.is_empty(), "it took no rows");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        names(&drawn, "7 rows…"),
        "the session counts every row of its query: {drawn:?}"
    );
}

// renaming a tab is a label change: the results area still belongs to the same tab, and a reset
// closes the cell the user was reading, jumps off the pinned set, and loses the script an `INSERT`
// export names its table after.
#[test]
fn renaming_the_tab_on_screen_keeps_its_results_area() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);
    app.tabs.pin(0);

    let ctx = egui::Context::default();
    app.tab = ResultsTab::Pinned(0);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    app.cell[1] = Some(Selection { row: 0, col: 0 });
    assert_eq!(app.widths[1].len(), 1, "the pinned set is sampled");

    app.tabs.active().title = "orders".to_owned();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tab,
        ResultsTab::Pinned(0),
        "the rename does not jump to the first result tab"
    );
    assert_eq!(
        app.cell[1],
        Some(Selection { row: 0, col: 0 }),
        "the open cell stays"
    );
    assert!(!app.widths[1].is_empty(), "and the sampled widths");
    assert_eq!(
        app.query_sql.as_deref(),
        Some("SELECT id FROM dbo.orders"),
        "and the script of the sets"
    );
}

// two tabs can carry the same title — two definitions of one object, or a rename — and closing one
// moves the other into its place in the strip: the results area shows the survivor's own widths,
// cell and script, not the closed tab's.
#[test]
fn closing_a_tab_under_another_of_the_same_title_gives_the_survivor_its_own_results() {
    let (mut app, _sent, events) = app_on_test_channels();
    app.tabs.active().title = "orders".to_owned();
    app.tabs.add();
    app.tabs.active().title = "orders".to_owned();

    let second = connected_query(&mut app, "SELECT a, b FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id: second,
            set_index: 0,
            columns: columns(2),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id: second,
            set_index: 0,
            rows: chunk(2, 2, "y"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    let ctx = egui::Context::default();
    app.tabs.select(0);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    let first = connected_query(&mut app, "SELECT a, b, c FROM dbo.orders");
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
            rows: chunk(3, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    app.cell[0] = Some(Selection { row: 0, col: 0 });
    assert_eq!(app.widths[0].len(), 3, "the three columns on screen");
    assert_eq!(
        app.query_sql.as_deref(),
        Some("SELECT a, b, c FROM dbo.orders")
    );

    app.tabs.close(0);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tabs.active().title,
        "orders",
        "the survivor is called the same"
    );
    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "and starts at its own first set"
    );
    assert_eq!(app.widths[0].len(), 2, "sampled for its own columns");
    assert_eq!(app.query_sql, None, "the closed tab's script goes with it");
    assert!(
        app.cell.iter().all(Option::is_none),
        "and its open cell: {:?}",
        app.cell
    );
}

// the query ends in the tab that ran it: writing its status to the tab on screen leaves the tab
// that ran it spinning, and gives the other tab a query it never ran.
#[test]
fn a_query_that_finishes_ends_in_the_tab_that_ran_it_whichever_tab_is_on_screen() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    app.tabs.add();

    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(5),
            total_rows: 3,
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "no tab runs it"
    );
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().status,
        Status::Done {
            rows: 3,
            elapsed: Duration::from_millis(5)
        }
    );
    app.tabs.select(1);
    assert_eq!(app.tabs.active().status, Status::Idle, "it ran nothing");
}

// a query that fails fails the tab that ran it: a tab left Running{N} keeps its spinner and keeps
// taking events for a query the server already answered.
#[test]
fn a_query_that_fails_fails_the_tab_that_ran_it_whichever_tab_is_on_screen() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    app.tabs.add();

    events
        .send(Event::QueryFailed {
            query_id,
            message: "invalid column name 'id'".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "no tab runs it"
    );
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("invalid column name 'id'".to_owned())
    );
    app.tabs.select(1);
    assert_eq!(app.tabs.active().status, Status::Idle, "it ran nothing");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "invalid column name 'id'"), "{drawn:?}");
}

// a connection that went down leaves its query in the tab that ran it: a tab left running keeps
// its frozen row count in the status line, hiding the word that says the rows stopped coming.
#[test]
fn disconnecting_ends_the_query_in_the_tab_that_ran_it() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    events.send(Event::Disconnected).unwrap();
    app.drain_events();

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "the tab stops running its query"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("disconnected".to_owned())
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "disconnected"), "{drawn:?}");
}

// a run made on a stored profile is registered under that profile's id: looking its tab up under
// the id of a connection with no stored profile drops its rows and its row count.
#[test]
fn a_run_on_a_stored_profile_reports_under_its_own_id() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, false, "shop");
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs
            .running(STORED_PROFILE, query_id)
            .map(|tab| tab.title.clone()),
        Some("Query 1".to_owned()),
        "the run is held under the profile's id"
    );
    assert_eq!(app.tabs.active().sets[0].row_count(), 3, "its rows arrive");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        names(&drawn, "3 rows…"),
        "the line follows the tab: {drawn:?}"
    );
}

// a disconnect ends the run of the profile that went down: ending the run of another connection
// leaves this tab spinning on a query its server will never answer.
#[test]
fn disconnecting_ends_the_run_of_the_stored_profile() {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Test, false, "shop");
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    events.send(Event::Disconnected).unwrap();
    app.drain_events();

    assert!(
        app.tabs.running(STORED_PROFILE, query_id).is_none(),
        "the run of that profile is over"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("disconnected".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].row_count(), 3, "its rows stay");
}

// a DB thread that closed its channel answers nothing: the tab in flight has to say so, where a
// command that went nowhere would otherwise leave "3 rows…" on the line for ever.
#[test]
fn a_stopped_database_thread_ends_the_query_in_flight() {
    let (mut app, sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    drop(sent);

    app.send_to(
        APP_PROFILE,
        Command::LoadCatalog {
            database: "reporting".to_owned(),
        },
    );

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "the tab stops running its query"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("the connection thread stopped".to_owned())
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "the connection thread stopped"), "{drawn:?}");
}

// a thread that dies mid-query (a panic, as rediss:// did) closes its event channel; read as "no
// events yet", the tab spins on Running forever and the user is never told the connection is gone.
#[test]
fn a_thread_that_ended_fails_the_query_in_flight_when_its_events_are_read() {
    let (mut app, sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    drop((sent, events));

    app.drain_events();

    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "the tab stops running its query"
    );
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("the connection thread stopped".to_owned())
    );
    assert_eq!(
        app.tabs.active().sets.len(),
        1,
        "the rows that arrived first stay"
    );
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "the connection thread stopped"), "{drawn:?}");
}

// a worker numbers its sets: without the empty places before a set announced past the ones it
// named, its rows land in the grid of another set.
#[test]
fn a_set_announced_past_the_ones_before_it_arrives_with_empty_places() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1; SELECT 2; SELECT 3");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 2,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 2,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    let tab = app.tabs.active();
    assert_eq!(tab.sets.len(), 3, "the sets before it are empty places");
    assert_eq!(tab.sets[0].row_count(), 0);
    assert_eq!(tab.sets[2].row_count(), 3, "its rows are its own");
}

// a chunk that arrived without a `ResultStarted` brings its own columns: appending it to a set
// with no columns of its own would shift its offsets against a column count that is not its own.
#[test]
fn a_chunk_that_arrived_without_a_result_started_brings_its_own_columns() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id, total FROM dbo.orders");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(2, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    let tab = app.tabs.active();
    assert_eq!(tab.sets[0].columns().len(), 2, "its own columns");
    assert_eq!(tab.sets[0].row_count(), 3);
    assert_eq!(
        tab.sets[0].cell(0, 1),
        Some("x"),
        "offsets of those columns"
    );
}

// a tab the user closed has nowhere to put the rows still streaming in: leaving the query pointed
// at it sends them to a tab that is gone, or to the tab that took its place.
#[test]
fn closing_the_running_tab_drops_the_rows_that_come_after() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    app.tabs.add();
    app.tabs.close(0);

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();

    assert!(app.tabs.active().sets.is_empty(), "the rows found no tab");
}

// the one DB thread streams one query: a second run started from another tab would have two
// queries answering at once, and the editor gives no sign of the refusal without a status line.
#[test]
fn a_run_while_another_tab_runs_is_refused_and_said() {
    let (mut app, sent, _events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    sent_execute(&sent);
    app.tabs.add();

    app.run("SELECT 2".to_owned());

    assert!(no_run_sent(&sent), "nothing goes to the worker");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, ANOTHER_RUNNING), "{drawn:?}");
}

// a pinned set is the result the user keeps to compare the next run against: pinning the slot that
// is not on screen, or clearing the pinned tabs with the next run, throws that comparison away.
#[test]
fn a_pinned_set_stays_a_result_tab_of_its_tab_through_the_next_run() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 3, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let pin = text_center(&ctx, |ui| app.show_results(ui), icons::PUSH_PIN);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(pin));
    assert_eq!(
        app.tabs.active().pinned.len(),
        1,
        "the pin button pinned the set on screen"
    );

    app.run("SELECT id FROM dbo.customers".to_owned());
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with(&format!("{} Result 0", icons::PUSH_PIN))),
        "the pinned set is still a result tab: {drawn:?}"
    );
}

// a pinned set the user cannot forget leaves tabs of sets that are gone stacked over the results:
// its close button has to take the pinned copy away.
#[test]
fn closing_a_pinned_result_tab_forgets_the_pinned_set() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);
    app.tabs.pin(0);

    let ctx = egui::Context::default();
    let close = text_center(&ctx, |ui| app.show_results(ui), icons::X);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(close));

    assert!(app.tabs.active().pinned.is_empty(), "the set is forgotten");
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !drawn
            .iter()
            .any(|text| text.starts_with(&format!("{} ", icons::PUSH_PIN))),
        "and its tab is gone: {drawn:?}"
    );
}

// the pin button keeps the set the user is looking at: pinning the tab's first set whatever slot
// is on screen keeps a result the user never meant to keep.
#[test]
fn pinning_keeps_the_set_on_screen_and_not_the_first_of_the_tab() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(
        &mut app,
        "SELECT id FROM dbo.orders; SELECT id FROM dbo.lines",
    );
    for (set_index, value) in [(0, "first"), (1, "second")] {
        events
            .send(Event::ResultStarted {
                query_id,
                set_index,
                columns: columns(1),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id,
                set_index,
                rows: chunk(1, 2, value),
            })
            .unwrap();
    }
    app.drain_events();
    finish_query(&mut app, &events);

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let second = text_center(&ctx, |ui| app.show_results(ui), "Result 2 (2 rows)");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(second));
    assert_eq!(app.tab, ResultsTab::Set(1), "the second set is on screen");

    let pin = text_center(&ctx, |ui| app.show_results(ui), icons::PUSH_PIN);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(pin));

    let (title, set) = &app.tabs.active().pinned[0];
    assert_eq!(title.split_once(" — ").expect("titled set").0, "Result 1");
    assert_eq!(
        set.cell(0, 0),
        Some("second"),
        "the set on screen was pinned"
    );
}

// a definition is read next to the query that led to it: replacing the buffer, titling the new tab
// after the query, or binding the new tab to another connection loses what the user was working on.
#[test]
fn a_definition_answer_opens_a_new_tab_titled_after_the_object() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "reporting");
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.request_definition(APP_PROFILE, "reporting", "dbo", "orders");
    let request_id = sent_definition(&sent);
    events
        .send(Event::Definition {
            request_id,
            text: "CREATE VIEW dbo.orders AS SELECT 1;".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.saved(),
        [
            SavedTab {
                profile_id: Some(STORED_PROFILE),
                ..saved("Query 1", "SELECT 1")
            },
            SavedTab {
                profile_id: Some(STORED_PROFILE),
                ..saved("orders", "CREATE VIEW dbo.orders AS SELECT 1;")
            }
        ],
        "the source tab is bound to the connection its query ran on"
    );
}

// the tabs are the half-typed queries of the session: a store that holds them and an app that
// starts without reading them lose that work.
#[test]
fn the_app_starts_with_the_tabs_the_store_saved() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .save_tabs(&[saved("orders", "SELECT 1"), saved("lines", "SELECT 2")])
        .expect("tabs saved");

    let (app, _workers) = app_on_workers(Some(store), None);

    assert_eq!(
        app.tabs.saved(),
        [saved("orders", "SELECT 1"), saved("lines", "SELECT 2")]
    );
}

// a window that closes without writing its tabs leaves the next one with empty buffers: the exit
// is the last moment the user's typing still exists.
#[test]
fn on_exit_saves_the_open_tabs() {
    let (mut app, _workers) = app_on_test_workers();
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    app.tabs.add();
    app.tabs.active().editor.set_text("SELECT 2".to_owned());

    eframe::App::on_exit(&mut app, None);

    assert_eq!(
        store(&app).tabs().expect("the saved tabs"),
        [saved("Query 1", "SELECT 1"), saved("Query 2", "SELECT 2")]
    );
}

// the tabs change with every keystroke: writing them every frame pays a store round trip per
// frame, and never writing them loses the work of a window that dies without an exit.
#[test]
fn the_open_tabs_reach_the_store_after_the_interval_and_only_when_they_changed() {
    let (mut app, _workers) = app_on_test_workers();
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.save_tabs_when_due();
    assert!(
        store(&app).tabs().expect("tabs").is_empty(),
        "the interval has not passed: nothing written"
    );

    app.tabs_saved = Instant::now() - Duration::from_secs(31);
    app.save_tabs_when_due();
    assert_eq!(
        store(&app).tabs().expect("tabs"),
        [saved("Query 1", "SELECT 1")],
        "a changed buffer is written"
    );

    store(&app)
        .save_tabs(&[saved("keepme", "")])
        .expect("keepme");
    app.tabs_saved = Instant::now() - Duration::from_secs(31);
    app.save_tabs_when_due();
    assert_eq!(
        store(&app).tabs().expect("tabs"),
        [saved("keepme", "")],
        "tabs the store already has are not written again"
    );
}

// the app starts with the tabs the store saved: a store that cannot be read from lost those tabs,
// and an app that starts with empty buffers without saying so hides the work that is gone.
#[test]
fn tabs_the_store_cannot_be_read_from_are_said_and_leave_a_buffer() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .conn()
        .execute("DROP TABLE tabs", [])
        .expect("tabs gone");

    let (mut app, _workers) = app_on_workers(Some(store), None);

    assert_eq!(app.tabs.saved(), [saved("Query 1", "")]);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("tabs are not shown")),
        "the store that could not answer is said: {drawn:?}"
    );
}

// a store that will not take the tabs loses the buffers of the session on exit: the failure has to
// be said, and the app has to keep the tabs as unsaved so it asks again.
#[test]
fn tabs_the_store_will_not_take_are_said_and_stay_unsaved() {
    let store = Store::open_in_memory().expect("in memory store");
    store
        .conn()
        .execute("DROP TABLE tabs", [])
        .expect("tabs gone");
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.tabs.active().editor.set_text("SELECT 1".to_owned());

    app.save_tabs();

    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("tabs are not saved")),
        "{drawn:?}"
    );
    assert_eq!(
        app.saved_tabs,
        [saved("Query 1", "")],
        "the store was not told, so the tabs stay unsaved"
    );

    app.save_tabs();
    let drawn = texts(|ui| app.show_status(ui));
    assert!(
        drawn
            .iter()
            .any(|text| text.starts_with("tabs are not saved")),
        "asked again: {drawn:?}"
    );
}

// an app with no store has nothing to save to and still has to leave a buffer to type in.
#[test]
fn an_app_without_a_store_starts_with_one_empty_tab_and_saves_nothing() {
    let (mut app, _workers) = app_on_workers(None, Some(NOT_SAVED.to_owned()));

    assert_eq!(app.tabs.saved(), [saved("Query 1", "")]);
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    app.save_tabs();

    assert!(app.tabs_error.is_none(), "no store is not a tabs failure");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, NOT_SAVED), "{drawn:?}");
}

// a plan request starts a query too: letting one through while another tab runs gives the worker
// two queries at once and moves the running tab away from the results still streaming in.
#[test]
fn a_plan_request_while_another_tab_runs_is_refused_and_said() {
    let (mut app, sent, _events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    sent_execute(&sent);
    app.tabs.add();

    app.explain("SELECT 2".to_owned(), false);

    assert!(no_run_sent(&sent), "nothing goes to the worker");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, ANOTHER_RUNNING), "{drawn:?}");
}

// a refusal that outlives the query it was about keeps saying a query runs after one finished and
// a new run went through.
#[test]
fn a_refusal_is_forgotten_by_the_next_request_that_goes_through() {
    let (mut app, sent, events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    sent_execute(&sent);
    app.tabs.add();
    app.run("SELECT 2".to_owned());
    assert!(names(&texts(|ui| app.show_status(ui)), ANOTHER_RUNNING));

    finish_query(&mut app, &events);
    app.run("SELECT 2".to_owned());

    assert!(!no_run_sent(&sent), "the run goes through");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(!names(&drawn, ANOTHER_RUNNING), "{drawn:?}");
}

// a run that goes through the gate clears the refusal too: it leaves the app by another path than
// a run the gate let through at once, and the red line would stay over the result it produced.
#[test]
fn a_refusal_is_forgotten_by_a_run_that_goes_through_the_gate() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "reporting");
    link_mut(&mut app)
        .confirm_writes
        .insert("reporting".to_owned(), true);
    connected_query(&mut app, "SELECT 1");
    sent_execute(&sent);
    app.tabs.add();
    app.run("SELECT 2".to_owned());
    assert!(names(&texts(|ui| app.show_status(ui)), ANOTHER_RUNNING));

    finish_query(&mut app, &events);
    app.run("DELETE FROM dbo.orders".to_owned());
    assert!(app.confirm.is_some(), "the write is asked about first");
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let confirm = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(confirm));

    assert!(!no_run_sent(&sent), "the confirmed run goes through");
    let drawn = texts(|ui| app.show_status(ui));
    assert!(!names(&drawn, ANOTHER_RUNNING), "{drawn:?}");
}

// the results area belongs to the tab on screen: its widths, its open cell and its script are of
// that tab, and a tab switch that leaves them behind draws another tab's grid.
#[test]
fn switching_tabs_retires_the_widths_the_cell_and_the_script_of_the_other_tab() {
    let (mut app, _sent, events) = app_on_test_channels();
    let first = connected_query(&mut app, "SELECT id FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id: first,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id: first,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    app.cell[0] = Some(Selection { row: 0, col: 0 });
    assert!(!app.widths[0].is_empty(), "the set on screen is sampled");
    assert_eq!(
        app.query_sql.as_deref(),
        Some("SELECT id FROM dbo.orders"),
        "the script of the sets on screen"
    );

    app.tabs.add();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the new tab starts at its first set"
    );
    assert!(
        app.widths.is_empty(),
        "its widths are its own: {:?}",
        app.widths
    );
    assert!(
        app.cell.is_empty(),
        "no cell of the other tab: {:?}",
        app.cell
    );
    assert_eq!(app.query_sql, None, "and no script of the other tab");
}

// closing a tab moves the tab beside it into its place in the strip: the selected result tab, the
// sampled widths and the open cell of the closed tab belong to a tab that is gone, and the
// survivor is drawn as a tab with nothing in it.
#[test]
fn closing_the_tab_on_screen_gives_the_tab_that_takes_its_place_its_own_results() {
    let (mut app, _sent, events) = app_on_test_channels();
    let first = connected_query(
        &mut app,
        "SELECT a, b, c FROM dbo.orders; SELECT a, b, c FROM dbo.lines",
    );
    for set_index in 0..2 {
        events
            .send(Event::ResultStarted {
                query_id: first,
                set_index,
                columns: columns(3),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id: first,
                set_index,
                rows: chunk(3, 2, "x"),
            })
            .unwrap();
    }
    app.drain_events();
    finish_query(&mut app, &events);

    app.tabs.add();
    let second = connected_query(&mut app, "SELECT a, b FROM dbo.customers");
    events
        .send(Event::ResultStarted {
            query_id: second,
            set_index: 0,
            columns: columns(2),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id: second,
            set_index: 0,
            rows: chunk(2, 2, "y"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    let ctx = egui::Context::default();
    app.tabs.select(0);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let other = text_center(&ctx, |ui| app.show_results(ui), "Result 2 (2 rows)");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(other));
    assert_eq!(
        app.tab,
        ResultsTab::Set(1),
        "the second set of the first tab is on screen"
    );
    assert_eq!(app.widths[1].len(), 3, "sampled for its three columns");

    app.tabs.close(0);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the survivor starts at its own first set"
    );
    assert_eq!(app.widths[0].len(), 2, "and for its own columns");
    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        names(&drawn, "y"),
        "the survivor's rows are drawn: {drawn:?}"
    );
}

// a tab closed somewhere else in the strip leaves the tab being looked at alone: its selected result
// tab, its sampled widths, its open cell and its script are of that tab, not of the strip around it.
#[test]
fn closing_another_tab_keeps_the_results_area_of_the_tab_on_screen() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(
        &mut app,
        "SELECT a, b, c FROM dbo.orders; SELECT a, b, c FROM dbo.lines",
    );
    for set_index in 0..2 {
        events
            .send(Event::ResultStarted {
                query_id,
                set_index,
                columns: columns(3),
            })
            .unwrap();
        events
            .send(Event::Rows {
                query_id,
                set_index,
                rows: chunk(3, 2, "x"),
            })
            .unwrap();
    }
    app.drain_events();
    finish_query(&mut app, &events);

    app.tabs.add();
    app.tabs.select(0);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let second = text_center(&ctx, |ui| app.show_results(ui), "Result 2 (2 rows)");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(second));
    app.cell[1] = Some(Selection { row: 0, col: 0 });
    assert_eq!(
        app.tab,
        ResultsTab::Set(1),
        "the second set of the tab on screen"
    );
    assert_eq!(app.widths[1].len(), 3, "sampled for its three columns");

    app.tabs.close(1);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(app.tab, ResultsTab::Set(1), "still on that second set");
    assert_eq!(
        app.cell[1],
        Some(Selection { row: 0, col: 0 }),
        "the open cell stays"
    );
    assert_eq!(app.widths[1].len(), 3, "and the widths are its own");
    assert_eq!(
        app.query_sql.as_deref(),
        Some("SELECT a, b, c FROM dbo.orders; SELECT a, b, c FROM dbo.lines"),
        "and the script of its sets"
    );
}

// a tab closed and a new one opened in its place is a new tab, not the closed one come back: what
// the results area held for the closed tab goes with it, instead of drawing the new tab's empty
// grid with the other tab's widths, cell and script.
#[test]
fn closing_a_tab_and_adding_one_leaves_the_new_tab_a_fresh_results_area() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT a, b, c FROM dbo.orders");
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(3),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(3, 2, "x"),
        })
        .unwrap();
    app.drain_events();
    finish_query(&mut app, &events);

    app.tabs.add();
    app.tabs.select(0);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    app.cell[0] = Some(Selection { row: 0, col: 0 });
    assert_eq!(app.widths[0].len(), 3, "the tab on screen is sampled");
    assert_eq!(
        app.query_sql.as_deref(),
        Some("SELECT a, b, c FROM dbo.orders")
    );

    app.tabs.close(0);
    app.tabs.add();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tab,
        ResultsTab::Set(0),
        "the new tab starts at its first set"
    );
    assert!(
        app.widths.is_empty(),
        "with widths of its own: {:?}",
        app.widths
    );
    assert!(
        app.cell.is_empty(),
        "no cell of the closed tab: {:?}",
        app.cell
    );
    assert_eq!(app.query_sql, None, "and no script of the closed tab");
}

// the app fails a query the moment a set passes the arena it can read: without that failure the
// grid keeps drawing a set whose later cells were never stored, and the tab keeps taking rows for a
// query it already gave up on.
#[test]
fn a_set_that_grows_past_the_app_limit_fails_the_query_in_its_tab() {
    let (mut app, _sent, events) = app_on_test_channels();
    app.append_limit = 4;
    let query_id = connected_query(&mut app, "SELECT blob FROM t");
    for value in ["xx", "yyy"] {
        events
            .send(Event::Rows {
                query_id,
                set_index: 0,
                rows: chunk(1, 1, value),
            })
            .unwrap();
    }
    app.drain_events();

    let tab = app.tabs.active();
    assert_eq!(
        tab.status,
        Status::Failed("result too large".to_owned()),
        "the tab that ran it says why"
    );
    assert_eq!(tab.sets[0].row_count(), 1, "the rows that fit stay");
    assert_eq!(
        link_mut(&mut app).session.status,
        Status::Failed("result too large".to_owned()),
        "and so does the status line"
    );
    assert!(
        app.tabs.running(APP_PROFILE, query_id).is_none(),
        "the tab stops taking this query's events"
    );

    // the worker never learns of the UI-side failure: its late rows and its QueryDone arrive under
    // the same id and may not reopen or relabel the query.
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "z"),
        })
        .unwrap();
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_secs(1),
            total_rows: 3,
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("result too large".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].row_count(), 1);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "result too large"), "{drawn:?}");
}

// cell offsets are u32: a chunk that no longer fits the arena has to fail the query in the tab
// that ran it, not wrap the offset and hand its grid garbage. Fills a 4 GiB arena: run with
// `cargo test -- --ignored`.
#[test]
#[ignore = "fills a 4 GiB arena"]
fn a_result_too_large_fails_the_query_in_its_tab() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT blob FROM t");
    let limit = u32::MAX as usize;
    let block = "x".repeat(1 << 26);
    let mut full = chunk(1, 0, "");
    full.push_cell(|text| {
        text.reserve(limit);
        while text.len() < limit {
            let rest = limit - text.len();
            text.push_str(&block[..block.len().min(rest)]);
        }
        true
    })
    .unwrap();

    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns(1),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: full,
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.tabs.active().status, Status::Running { rows: 1 });

    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "y"),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("result too large".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].text_bytes(), limit);
    assert_eq!(app.tabs.active().sets[0].row_count(), 1);

    // the worker never learns of the UI-side failure: its last chunks and its QueryDone arrive
    // under the same id and may not reopen or relabel the query.
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: chunk(1, 1, "z"),
        })
        .unwrap();
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_secs(3),
            total_rows: 2,
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().status,
        Status::Failed("result too large".to_owned())
    );
    assert_eq!(app.tabs.active().sets[0].row_count(), 1);
    let drawn = texts(|ui| app.show_status(ui));
    assert!(names(&drawn, "result too large"), "{drawn:?}");
}

// the dot is the strip's only cue for which connection a tab runs on: a colour taken from the
// connection on screen, or from the environment alone, points the user at another server.
#[test]
fn a_tab_in_the_strip_carries_the_colour_of_its_profile() {
    let (mut app, workers) = app_on_test_workers();
    let mut picked = profile(Some(98), "", "shop", Environment::Test, false);
    picked.color = Some([0x12, 0x34, 0x56]);
    connect(&mut app, &workers, picked, "shop");
    connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "reporting",
    );

    let dots: Vec<egui::Color32> = shapes(|ui| {
        app.show_editor(ui);
    })
    .iter()
    .filter_map(|clipped| match &clipped.shape {
        egui::Shape::Circle(dot) => Some(dot.fill),
        _ => None,
    })
    .collect();

    assert_eq!(
        dots,
        [
            egui::Color32::from_rgb(0x12, 0x34, 0x56),
            environment_color(Environment::Test)
        ],
        "every tab carries the colour of the profile it is bound to"
    );
}

// the rows and the band are built from the profile a tab is bound to: a band taken from the
// connection on screen, or from nothing, tells the user they work on another environment.
#[test]
fn the_bar_names_the_environment_of_the_profile_its_tab_runs_on() {
    let (mut app, workers) = app_on_test_workers();
    connect(
        &mut app,
        &workers,
        stored_profile(Environment::Production, false),
        "shop",
    );

    let drawn = texts(|ui| {
        app.show_editor(ui);
    });
    assert!(names(&drawn, "PRODUCTION · seed"), "{drawn:?}");
    assert!(names(&drawn, "prod"), "{drawn:?}");

    let bands = rects(|ui| {
        app.show_editor(ui);
    })
    .into_iter()
    .filter(|rect| rect.fill == environment_color(Environment::Production))
    .collect::<Vec<_>>();
    assert_eq!(
        bands.len(),
        1,
        "one band in the colour of the shown environment"
    );
    assert!(
        bands[0].rect.width() > 400.0,
        "the band spans the editor panel: {:?}",
        bands[0].rect
    );
}

// Cmd+W (Ctrl+W elsewhere) closes the tab on screen, as the tab's own X does.
#[test]
fn command_w_closes_the_tab_on_screen() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.add();
    let before = app.tabs.saved().len();
    let ctx = egui::Context::default();
    frame_of(
        |ui| {
            app.show_editor(ui);
        },
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::W,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    assert_eq!(app.tabs.saved().len(), before - 1);
}

// Cmd+Enter in the editor of the app asks for the buffer to run.
#[test]
fn command_enter_asks_the_app_to_run() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().editor.set_text("SELECT 1".to_owned());
    let ctx = egui::Context::default();
    let mut asked = None;
    frame_of(
        |ui| asked = app.show_editor(ui),
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    assert_eq!(asked, Some(EditorAction::Run("SELECT 1".to_owned())));
}

// the messages of a query land in the tab that ran it, in order, and the first error that also fails
// the query is listed once: a second Messages line for it, or one in the wrong tab, misreads the script.
#[test]
fn the_messages_of_a_query_fill_the_tab_that_ran_it_and_list_a_failure_once() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "PRINT 'hello'; SELECT 1/0; SELECT 2/0");
    app.tabs.add();

    for event in [
        Event::Info {
            query_id,
            message: "hello".to_owned(),
        },
        Event::StatementDone { query_id, rows: 3 },
        Event::BatchError {
            query_id,
            message: "first".to_owned(),
        },
        Event::BatchError {
            query_id,
            message: "second".to_owned(),
        },
        Event::QueryFailed {
            query_id,
            message: "first".to_owned(),
        },
    ] {
        events.send(event).unwrap();
    }
    app.drain_events();

    assert!(
        app.tabs.active().messages.is_empty(),
        "the tab on screen ran nothing"
    );
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().messages,
        [
            TabMessage::Info("hello".to_owned()),
            TabMessage::RowsAffected(3),
            TabMessage::Error("first".to_owned()),
            TabMessage::Error("second".to_owned()),
        ]
    );
}

// a failure the driver reports without a batch error (a lost connection) must still read in
// Messages: without the fallback the tab stays empty and the failure shows in the status line only.
#[test]
fn a_failure_without_a_batch_error_is_listed_in_messages() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");

    events
        .send(Event::QueryFailed {
            query_id,
            message: "connection reset".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert_eq!(
        app.tabs.active().messages,
        [TabMessage::Error("connection reset".to_owned())]
    );
}

// a message of a query the user replaced must not land in the tab now running another query.
#[test]
fn a_message_of_a_replaced_query_is_dropped() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");

    events
        .send(Event::Info {
            query_id: query_id + 1,
            message: "stale".to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(app.tabs.active().messages.is_empty());
}

// the Messages slot hides when the query said nothing: a flipped
// gate hides PRINT output.
#[test]
fn the_messages_slot_shows_only_with_messages() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let has = |app: &mut App| {
        app.result_slots()
            .iter()
            .any(|(slot, _)| *slot == ResultsTab::Messages)
    };
    assert!(!has(&mut app), "no messages, no slot");

    app.tabs
        .active()
        .messages
        .push(TabMessage::Info("hello".to_owned()));

    assert!(has(&mut app));
}
