use super::*;

/// The `sql` the next `Execute` in `sent` carries.
fn executed(sent: &Receiver<Command>) -> String {
    let Ok(Command::Execute { sql, .. }) = sent.try_recv() else {
        panic!("a run sends Command::Execute");
    };
    sql
}

// a toggle that is off must leave the script untouched: a SET sent anyway changes the session of
// every user who never asked for statistics.
#[test]
fn toggle_off_sends_no_set_and_toggle_on_wraps_the_script() {
    let (mut app, sent, _events) = app_on_test_channels();
    connected_query(&mut app, "SELECT 1");
    assert_eq!(executed(&sent), "SELECT 1");

    link_mut(&mut app).session.status = Status::Idle;
    app.io_time = true;
    app.run("SELECT 2".to_owned());
    let sql = executed(&sent);
    assert!(sql.starts_with("SET STATISTICS IO, TIME ON\nGO\nSELECT 2"));
    assert!(sql.ends_with("GO\nSET STATISTICS IO, TIME OFF"));
}

// messages the parser reads must bring the Messages tab forward, and messages in another language
// must stay reachable as raw text without hijacking the tab.
#[test]
fn english_statistics_select_the_tab_and_other_languages_keep_the_raw_text() {
    let (mut app, _sent, events) = app_on_test_channels();
    let query_id = connected_query(&mut app, "SELECT 1");
    events
        .send(Event::Messages {
            query_id,
            lines: vec!["Tabelle 'T'. Scananzahl 1, logische Lesevorgänge 8.".to_owned()],
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.tabs.active().messages.len(), 1, "raw text is kept");
    assert_eq!(app.tab, ResultsTab::Set(0));

    events
        .send(Event::Messages {
            query_id,
            lines: vec!["Table 'T'. Scan count 1, logical reads 8, physical reads 0.".to_owned()],
        })
        .unwrap();
    app.drain_events();
    assert_eq!(app.tab, ResultsTab::Messages);
}
