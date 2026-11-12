use super::*;

/// The `sql` and `statistics` flag the next `Execute` in `sent` carries.
fn executed(sent: &Receiver<Command>) -> (String, bool) {
    let Ok(Command::Execute {
        sql, statistics, ..
    }) = sent.try_recv()
    else {
        panic!("a run sends Command::Execute");
    };
    (sql, statistics)
}

/// Sends what the worker sends for a query that said `text`: the message itself, then the lines of
/// the query for the statistics summary.
fn say(events: &Sender<Event>, query_id: u64, text: &str) {
    events
        .send(Event::Info {
            query_id,
            message: text.to_owned(),
        })
        .unwrap();
    events
        .send(Event::Messages {
            query_id,
            lines: vec![text.to_owned()],
        })
        .unwrap();
}

const ENGLISH: &str = "Table 'T'. Scan count 1, logical reads 8, physical reads 0.";

// a toggle that is off must send no statistics request, and one that is on must ask for them
// without touching the script: the worker owns the SET, so the text stays what the user typed.
#[test]
fn the_toggle_decides_the_flag_and_the_script_stays_untouched() {
    let (mut app, sent, _events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    assert_eq!(executed(&sent), ("SELECT 1".to_owned(), false));

    link_mut(&mut app).session.status = Status::Idle;
    app.io_time = true;
    app.run("SELECT 2 -- x".to_owned());
    assert_eq!(executed(&sent), ("SELECT 2 -- x".to_owned(), true));

    link_mut(&mut app).session.status = Status::Idle;
    app.io_time = false;
    app.run("SELECT 3".to_owned());
    assert_eq!(executed(&sent), ("SELECT 3".to_owned(), false));
}

// messages the parser reads must bring the Messages tab forward and keep the raw lines; messages in
// another language must stay reachable as raw text without hijacking the tab.
#[test]
fn english_statistics_select_the_tab_and_other_languages_keep_the_raw_text() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    assert!(
        texts(|ui| app.show_results(ui))
            .iter()
            .all(|shown| !shown.contains("Messages")),
        "no messages: no tab"
    );
    say(
        &events,
        query_id,
        "Tabelle 'T'. Scananzahl 1, logische Lesevorgänge 8.",
    );
    app.drain_events();
    assert_eq!(app.tabs.active().messages.len(), 1, "raw text is kept");
    assert_eq!(app.tab, ResultsTab::Set(0));

    say(&events, query_id, ENGLISH);
    app.drain_events();
    assert_eq!(app.tab, ResultsTab::Messages);
    assert_eq!(app.tabs.active().messages.len(), 2, "both lines stay");
}

// a second run must not show the statistics of the first.
#[test]
fn a_new_run_clears_the_messages() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    say(&events, query_id, ENGLISH);
    app.drain_events();
    assert!(!app.tabs.active().messages.is_empty());

    link_mut(&mut app).session.status = Status::Idle;
    app.run("SELECT 2".to_owned());
    assert!(app.tabs.active().messages.is_empty());
}

// messages of a query nobody waits for must not land in the tab on screen.
#[test]
fn messages_of_another_query_are_dropped() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    say(&events, query_id + 7, ENGLISH);
    app.drain_events();
    assert!(app.tabs.active().messages.is_empty());
    assert_eq!(app.tab, ResultsTab::Set(0));
}

// statistics of a query that runs in a tab off screen must land in that tab without switching the
// results view of the tab the user is looking at.
#[test]
fn statistics_of_a_tab_off_screen_leave_the_results_view_alone() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    app.tabs.add();
    say(&events, query_id, ENGLISH);
    app.drain_events();
    assert_eq!(app.tab, ResultsTab::Set(0));
    assert!(app.tabs.active().messages.is_empty());
    app.tabs.select(0);
    assert_eq!(
        app.tabs.active().messages,
        vec![TabMessage::Info(ENGLISH.to_owned())]
    );
}
