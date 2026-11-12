use super::*;
use crate::diag;
use crate::engine::Kind as Engine;
use crate::ui::app::refresh::{REFRESH_CONNECTION_CLOSED, REFRESH_NEEDS_THE_GATE};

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
    app.tabs.active().editor.set_text(sql.to_owned());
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

// a tab the user is not looking at stops its loop: it must send nothing however long it is
// overdue, and must not come back to life by itself when shown again.
#[test]
fn a_hidden_tab_loses_its_refresh() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);
    app.tabs.add_for(Some(APP_PROFILE));

    app.refresh_step(500.0);
    app.tabs.select(0);
    app.refresh_step(600.0);

    assert!(no_run_sent(&sent));
    assert!(app.refreshes.is_empty());
}

// the Stop entry must end the loop, not just hide the label.
#[test]
fn stopping_ends_the_loop() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);

    app.end_refresh();
    app.refresh_step(500.0);

    assert!(no_run_sent(&sent));
}

// a run still in flight must not be followed by a second one, however overdue the interval.
#[test]
fn no_second_run_goes_out_while_one_is_in_flight() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);
    app.refresh_step(100.0);
    sent_execute(&sent);

    app.refresh_step(900.0);

    assert!(no_run_sent(&sent));
    assert_eq!(app.refreshes.len(), 1, "the loop stays");
}

// a connection that closed under the loop must end it with a reason, not reopen the connection.
#[test]
fn a_closed_connection_ends_the_loop_with_a_reason() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);
    link_mut(&mut app).session.server = None;

    app.refresh_step(100.0);

    assert!(no_run_sent(&sent));
    assert!(app.refreshes.is_empty());
    assert_eq!(app.run_error.as_deref(), Some(REFRESH_CONNECTION_CLOSED));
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

// a read-only profile must still refresh a plain SELECT: a gate check that is always false
// stops every refresh there.
#[test]
fn a_read_only_profile_refreshes_a_select() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", true);

    app.refresh_step(100.0);

    assert_eq!(sent_execute(&sent), ("SELECT 2".to_owned(), false));
}

// a ticked write override makes the gate ask even for a SELECT: a refresh must not run behind
// that question.
#[test]
fn a_question_from_the_gate_ends_the_loop() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", true);
    link_mut(&mut app).override_on = true;

    app.refresh_step(100.0);

    assert!(no_run_sent(&sent));
    assert_eq!(app.run_error.as_deref(), Some(REFRESH_NEEDS_THE_GATE));
    assert!(app.confirm.is_none(), "no dialog opens for a refresh");
}

// a refresh run must leave the override the user ticked for their own next run, which a normal
// run spends.
#[test]
fn a_refresh_run_spends_no_override() {
    let (mut app, sent, _events) = refreshing(10, "SELECT 2", false);
    link_mut(&mut app).override_on = true;

    app.refresh_step(100.0);

    sent_execute(&sent);
    assert!(link(&app).override_on);
}

// cells that differ from the run before are marked for one cycle: never marked, or still marked
// after the next run went out, shows stale highlights.
#[test]
fn changed_cells_are_marked_until_the_next_run_goes_out() {
    let (mut app, sent, events) = refreshing(10, "SELECT 2", false);
    let id = app.tabs.active().id;
    app.refresh_step(100.0);
    answer(
        &mut app,
        &events,
        waits(&[("A", "1", "1"), ("B", "2", "2")]),
    );
    app.refresh_step(100.0);
    app.refresh_step(110.0);
    answer(
        &mut app,
        &events,
        waits(&[("A", "1", "1"), ("B", "9", "2")]),
    );
    app.refresh_step(110.0);

    assert_eq!(app.refreshes[&id].changed(), [(1, 1)]);

    sent.try_iter().for_each(drop);
    app.refresh_step(120.0);
    assert!(app.refreshes[&id].changed().is_empty());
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
