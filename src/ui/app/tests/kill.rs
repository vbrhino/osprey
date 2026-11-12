use super::table_tabs::{click_in_results, results_at, right_click_in};
use super::*;
use crate::ui::app::kill::{KILL_NEEDS_OVERRIDE, KILL_SESSION, OWN_SESSION};

/// Puts an Activity-shaped result in the tab on screen: session 53 of `ada` and the app's own 54.
fn activity(app: &mut App) {
    let names = [
        "session",
        "login",
        "host",
        "open_tx",
        "statement_text",
        "is_me",
    ];
    let mut set = ResultSet::new(
        names
            .iter()
            .map(|name| ColumnMeta {
                name: (*name).to_owned(),
                type_name: "int".to_owned(),
            })
            .collect(),
    );
    let rows = [
        [
            "53",
            "ada",
            "desk.example.test",
            "2",
            "UPDATE t SET a = 1",
            "0",
        ],
        ["54", "sa", "app.example.test", "0", "SELECT 1", "1"],
    ];
    for cell in rows.iter().flatten() {
        set.push_cell(|text| {
            text.push_str(cell);
            true
        })
        .unwrap();
    }
    app.tabs.active().sets = vec![Arc::new(set)];
}

/// Presses Confirm in the open question.
fn confirm(app: &mut App) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let button = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(button));
}

// A read-only profile must refuse a kill unless the user ticked the override; a kill that asks
// anyway lets the DBA believe the connection cannot write.
#[test]
fn a_read_only_connection_refuses_the_kill_without_the_override() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "master");
    activity(&mut app);

    app.kill_session(ResultsTab::Set(0), 0);

    assert!(app.confirm.is_none(), "no question is asked");
    assert!(no_run_sent(&sent));
    assert!(status_says(&mut app, KILL_NEEDS_OVERRIDE));
}

// The override is single-use and the kill is the write it unlocks: the question names the session
// and the run goes out allowed to write, once.
#[test]
fn the_override_unlocks_one_kill_after_a_question_naming_the_session() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "master");
    activity(&mut app);
    link_mut(&mut app).override_on = true;

    app.kill_session(ResultsTab::Set(0), 0);

    assert!(no_run_sent(&sent), "nothing runs before Confirm");
    assert!(!link_mut(&mut app).override_on, "the override is spent");
    confirm(&mut app);
    assert_eq!(sent_execute(&sent), ("KILL 53".to_owned(), true));
    assert_eq!(
        app.tabs.active().title,
        "KILL 53",
        "the kill has a tab of its own"
    );
    finish_query(&mut app, &events);
    app.tabs.select(0);
    app.kill_session(ResultsTab::Set(0), 0);
    assert!(status_says(&mut app, KILL_NEEDS_OVERRIDE));
}

// Killing the session the app queries on cuts its own connection: the row of @@SPID gets no
// question and no run.
#[test]
fn the_apps_own_session_is_never_killed() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "master");
    activity(&mut app);

    app.kill_session(ResultsTab::Set(0), 1);

    assert!(app.confirm.is_none());
    assert!(no_run_sent(&sent));
    assert!(status_says(&mut app, OWN_SESSION));
}

// The entry belongs to other sessions only: offered on the row of @@SPID it invites a click
// that can only be refused.
#[test]
fn the_menu_of_the_apps_own_session_offers_no_kill() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "master");
    activity(&mut app);
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "54");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_results(ui));
    let shown = text_of(&output.shapes);
    output.drop_without_applying_deltas();

    assert!(
        shown.iter().any(|text| text == "Copy as"),
        "the menu is open: {shown:?}"
    );
    assert!(!shown.iter().any(|text| text == KILL_SESSION));
}

// A refusal for lack of permission names the grant itself: the Activity script's own hint
// (`needs VIEW SERVER STATE`) in front of a KILL refusal would point the DBA at the wrong grant.
#[test]
fn a_permission_error_of_the_kill_is_shown_verbatim() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, false, "master");
    activity(&mut app);
    app.kill_session(ResultsTab::Set(0), 0);
    confirm(&mut app);
    assert_eq!(sent_execute(&sent), ("KILL 53".to_owned(), false));
    let message = "Token error: 'Only members of the sysadmin role can use KILL' on server \
                   example.test executing  on line 1 (code: 300, state: 1, class: 14)";

    events
        .send(Event::QueryFailed {
            query_id: link(&app).session.query_id,
            message: message.to_owned(),
        })
        .unwrap();
    app.drain_events();

    assert!(status_says(&mut app, message));
}

// The entry has to work from the menu of a free-query tab, as the Activity tab is: a dispatch
// that needs a table tab draws the entry and ignores the click. The question must name the
// session's login, host, open transactions and statement.
#[test]
fn clicking_kill_in_the_session_menu_asks_about_that_session_in_a_query_tab() {
    let (mut app, sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Production, true, "master");
    activity(&mut app);
    link_mut(&mut app).override_on = true;
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "53");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    click_in_results(&mut app, &ctx, "Kill session…");

    assert!(app.confirm.is_some(), "the question is open");
    assert!(no_run_sent(&sent));
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let shown = texts(|ui| app.show_confirm(ui)).join("\n");
    for named in [
        "Session 53",
        "ada",
        "desk.example.test",
        "open transactions 2",
        "UPDATE t SET a = 1",
    ] {
        assert!(shown.contains(named), "the question names {named}: {shown}");
    }
}
