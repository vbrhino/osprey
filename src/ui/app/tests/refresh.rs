use super::*;
use crate::diag;
use crate::engine::Kind as Engine;
use crate::ui::app::refresh::REFRESH_NEEDS_THE_GATE;

/// The bundled SQL Server script titled `title`.
fn bundled(title: &str) -> String {
    diag::load(Engine::Mssql, None)
        .into_iter()
        .find(|script| script.title == title)
        .map(|script| script.text)
        .expect("a bundled script")
}

/// A connected app whose tab ran `sql` and finished, refreshing every `seconds` from clock time 100.
fn refreshing(seconds: u64, sql: &str, read_only: bool) -> (App, Receiver<Command>, Sender<Event>) {
    let (mut app, sent, events) = app_on_test_channels();
    let environment = if read_only {
        Environment::Production
    } else {
        Environment::Local
    };
    connect_as(&mut app, environment, read_only, "master");
    connected_query(&mut app, "SELECT 1");
    finish_query(&mut app, &events);
    sent.try_iter().for_each(drop);
    app.query_sql = Some(sql.to_owned());
    app.start_refresh(seconds, 100.0);
    (app, sent, events)
}

/// A snapshot of the waits script: one row per wait type with its milliseconds and tasks.
fn waits(rows: &[(&str, &str, &str)]) -> ResultSet {
    let columns = ["wait_type", "wait_ms", "tasks"]
        .iter()
        .map(|name| ColumnMeta {
            name: (*name).to_owned(),
            type_name: "bigint".to_owned(),
        })
        .collect();
    let mut set = ResultSet::new(columns);
    for (wait, ms, tasks) in rows {
        for cell in [wait, ms, tasks] {
            set.push_cell(|text| {
                text.push_str(cell);
                true
            })
            .unwrap();
        }
    }
    set
}

/// Answers the run in flight with `set` as its only result and ends it.
fn answer(app: &mut App, events: &Sender<Event>, set: ResultSet) {
    let query_id = link(app).session.query_id;
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: set.columns().to_vec(),
        })
        .unwrap();
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .unwrap();
    app.drain_events();
    finish_query(app, events);
}

// a refresh asked for every second must wait ten, and a run must not follow the previous one
// before its interval has passed since that run came in: a loop that counts from the send hammers
// a server whose script takes seconds.
#[test]
fn a_refresh_waits_at_least_ten_seconds_after_the_last_run_came_in() {
    let (mut app, sent, events) = refreshing(1, "SELECT 2", false);

    app.refresh_step(100.0);
    assert_eq!(sent_execute(&sent), ("SELECT 2".to_owned(), false));
    finish_query(&mut app, &events);
    app.refresh_step(103.0);
    app.refresh_step(109.9);
    assert!(no_run_sent(&sent), "nothing before ten seconds are over");

    app.refresh_step(113.1);
    assert_eq!(sent_execute(&sent), ("SELECT 2".to_owned(), false));
}

// a tab the user is not looking at must send nothing however long it is overdue, and must pick
// the loop up when it comes back instead of losing it.
#[test]
fn a_hidden_tab_sends_nothing_and_resumes_when_shown() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);
    app.tabs.add_for(Some(APP_PROFILE));

    app.refresh_step(500.0);
    assert!(no_run_sent(&sent));

    app.tabs.select(0);
    app.refresh_step(500.0);
    assert_eq!(sent_execute(&sent).0, "SELECT 2");
}

// a failed run has to end the loop and leave the server's message on the tab: a loop that goes
// on after a failure repeats the error every interval and buries the cause.
#[test]
fn a_failed_run_stops_the_loop_and_keeps_the_error() {
    let (mut app, sent, events) = refreshing(10, "SELECT 2", false);
    app.refresh_step(100.0);
    sent.try_iter().for_each(drop);
    events
        .send(Event::QueryFailed {
            query_id: link(&app).session.query_id,
            message: "Invalid object name 'gone'.".to_owned(),
        })
        .unwrap();
    app.drain_events();

    app.refresh_step(101.0);
    app.refresh_step(900.0);

    assert!(no_run_sent(&sent));
    assert!(app.refreshes.is_empty());
    assert_eq!(
        app.tabs.active().status,
        Status::Failed("Invalid object name 'gone'.".to_owned())
    );
}

// a script the gate does not wave through on a read-only profile must not be run again behind the
// user's back, and the reason has to be on screen.
#[test]
fn a_read_only_profile_refreshes_only_what_the_gate_lets_through() {
    let (mut app, sent, _events) = refreshing(10, "UPDATE t SET a = 1", true);

    app.refresh_step(100.0);

    assert!(no_run_sent(&sent));
    assert!(app.refreshes.is_empty());
    assert_eq!(app.run_error.as_deref(), Some(REFRESH_NEEDS_THE_GATE));
}

// two snapshots 30 s apart through the loop: the pinned comparison must be matched on wait_type
// and give per-second rates for that span, whatever order the rows come in.
#[test]
fn comparing_with_the_previous_run_pins_the_difference_per_second() {
    let (mut app, sent, events) = refreshing(30, &bundled("Waits"), false);

    app.refresh_step(100.0);
    sent.try_iter().for_each(drop);
    answer(
        &mut app,
        &events,
        waits(&[("CXPACKET", "1000", "10"), ("LCK_M_X", "500", "5")]),
    );
    app.refresh_step(100.0);
    app.refresh_step(130.0);
    answer(
        &mut app,
        &events,
        waits(&[("LCK_M_X", "800", "8"), ("CXPACKET", "40", "1")]),
    );
    app.refresh_step(130.0);
    app.compare_with_previous();

    let (title, delta) = app.tabs.active().pinned.last().cloned().unwrap();
    assert!(title.starts_with("Compare "), "{title}");
    let row = |row: usize| -> Vec<&str> {
        (0..delta.columns().len())
            .map(|col| delta.cell(row, col).unwrap())
            .collect()
    };
    assert_eq!(row(0), ["LCK_M_X", "300", "10", "3", "0.1"]);
    assert_eq!(row(1), ["CXPACKET", "40", "1.33", "1", "0.03"]);
    assert_eq!(app.tab, ResultsTab::Pinned(0));
}
