use super::super::run::ANOTHER_RUNNING;
use super::super::run_on::{NOT_CONFIRMED, NOT_READY, STOPPED};
use super::*;

/// Four open connections: a writable test one, a production and an acceptance one that ask before
/// they write, and a read-only one that the DB thread gates; returns the ends of each worker in
/// that order.
fn four_connections(app: &mut App, workers: &Workers) -> [WorkerEnds; 4] {
    let tst = connect(
        app,
        workers,
        profile(Some(51), "", "tst", Environment::Test, false),
        "shop",
    );
    let prd = connect(
        app,
        workers,
        profile(Some(52), "", "prd", Environment::Production, false),
        "shop",
    );
    let acc = connect(
        app,
        workers,
        profile(Some(54), "", "acc", Environment::Acceptance, false),
        "shop",
    );
    let ro = connect(
        app,
        workers,
        profile(Some(53), "", "ro", Environment::Test, true),
        "shop",
    );
    [tst, prd, acc, ro]
}

/// Shows the newest tab bound to `profile_id`: the one a run on several connections opened.
fn show_run_tab(app: &mut App, profile_id: i64) {
    let mut found = None;
    for index in 0..app.tabs.ids().count() {
        app.tabs.select(index);
        if app.tabs.active().profile_id == Some(profile_id) {
            found = Some(index);
        }
    }
    app.tabs.select(found.expect("a tab of the connection"));
}

/// The status of the tab bound to `profile_id`.
fn status_of(app: &mut App, profile_id: i64) -> Status {
    show_run_tab(app, profile_id);
    app.tabs.active().status.clone()
}

/// Answers the open question with Esc (no).
fn decline(app: &mut App) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    frame_of(|ui| app.show_confirm(ui), &ctx, vec![esc()]);
}

/// Answers the open question with Confirm (yes).
fn confirm(app: &mut App) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_confirm(ui), &ctx, Vec::new());
    let yes = text_center(&ctx, |ui| app.show_confirm(ui), "Confirm");
    frame_of(|ui| app.show_confirm(ui), &ctx, press_and_release(yes));
}

// every connection judges the script by its own rules: a writable test server runs it at once, a
// read-only one is sent it for its DB thread to refuse, production asks; the refusal of one and the
// "no" on another must leave the rest to run, and a "yes" sends only to the connection asked.
#[test]
fn each_connection_applies_its_own_gate_and_a_refusal_on_one_leaves_the_others_running() {
    let (mut app, workers) = app_on_test_workers();
    let [
        (tst_sent, _tst),
        (prd_sent, _prd),
        (acc_sent, _acc),
        (ro_sent, ro),
    ] = four_connections(&mut app, &workers);

    app.run_on("DELETE FROM t".to_owned(), &[52, 51, 54, 53]);

    let (sql, allow_write) = sent_execute(&tst_sent);
    assert_eq!(sql, "DELETE FROM t");
    assert!(!allow_write, "a writable connection needs no override");
    let (_, allow_write) = sent_execute(&ro_sent);
    assert!(
        !allow_write,
        "the override is the read-only connection's own"
    );
    assert_eq!(
        app.confirm.as_ref().map(|question| question.profile_id),
        Some(52),
        "production asks"
    );
    assert!(no_run_sent(&prd_sent) && no_run_sent(&acc_sent));

    let refused = app.link(53).expect("ro").session.query_id;
    ro.send(Event::QueryFailed {
        query_id: refused,
        message: "read-only connection: DELETE writes".to_owned(),
    })
    .unwrap();
    app.drain_events();
    assert_eq!(
        status_of(&mut app, 53),
        Status::Failed("read-only connection: DELETE writes".to_owned())
    );
    assert_eq!(
        status_of(&mut app, 51),
        Status::Running { rows: 0 },
        "the refusal on one connection does not touch the others"
    );

    decline(&mut app);
    assert!(no_run_sent(&prd_sent), "a no sends nothing to production");
    assert_eq!(
        status_of(&mut app, 52),
        Status::Failed(NOT_CONFIRMED.into())
    );
    assert_eq!(
        app.confirm.as_ref().map(|question| question.profile_id),
        Some(54),
        "the no on production does not stop the question of acceptance"
    );

    confirm(&mut app);
    let (_, allow_write) = sent_execute(&acc_sent);
    assert!(!allow_write, "a confirmed write is not an override");
    assert!(no_run_sent(&prd_sent), "and production still got nothing");
}

// a query that fails fails its own tab only: a failure copied to the other tabs would hide that the
// other environment answered.
#[test]
fn a_failure_shows_only_in_the_tab_of_its_connection() {
    let (mut app, workers) = app_on_test_workers();
    let [(_tst_sent, tst), _, _, (_ro_sent, ro)] = four_connections(&mut app, &workers);

    app.run_on("SELECT 1".to_owned(), &[51, 53]);
    let failing = app.link(51).expect("tst").session.query_id;
    let passing = app.link(53).expect("ro").session.query_id;
    tst.send(Event::QueryFailed {
        query_id: failing,
        message: "invalid object name 'dbo.t'".to_owned(),
    })
    .unwrap();
    ro.send(Event::QueryDone {
        query_id: passing,
        elapsed: Duration::from_millis(1),
        total_rows: 0,
    })
    .unwrap();
    app.drain_events();

    assert_eq!(
        status_of(&mut app, 51),
        Status::Failed("invalid object name 'dbo.t'".to_owned())
    );
    assert!(
        matches!(status_of(&mut app, 53), Status::Done { .. }),
        "the other tab did not take the failure"
    );
}

// one Cancel reaches every connection of the run, the ones still waiting for their turn included: a
// cancel that stopped only the tab on screen would leave production running a script the user
// just called off.
#[test]
fn cancel_stops_every_connection_of_the_run_and_what_still_waits() {
    let (mut app, workers) = app_on_test_workers();
    let [_tst, (prd_sent, _prd), (acc_sent, _acc), _ro] = four_connections(&mut app, &workers);
    app.run_on("DELETE FROM t".to_owned(), &[51, 52, 54, 53]);
    assert!(app.confirm.is_some(), "production is asking");

    show_run_tab(&mut app, 51);
    app.request_cancel();

    for profile_id in [51, 53] {
        assert!(
            app.link(profile_id)
                .is_some_and(|link| link.cancel_flag().load(Ordering::Relaxed)),
            "the running connection {profile_id} is told to stop"
        );
    }
    assert!(app.confirm.is_none(), "the open question is dropped");
    assert_eq!(status_of(&mut app, 54), Status::Failed(STOPPED.into()));
    assert_eq!(
        status_of(&mut app, 52),
        Status::Failed(STOPPED.into()),
        "the tab whose question was open is not left blank"
    );
    assert!(
        no_run_sent(&prd_sent) && no_run_sent(&acc_sent),
        "nothing more is sent"
    );
}

// Cancel in a tab that is not part of the run is an ordinary cancel: a run on several connections
// that swallowed it would leave that tab's own query running.
#[test]
fn cancel_in_a_tab_outside_the_run_cancels_only_that_tab() {
    let (mut app, workers) = app_on_test_workers();
    let [_tst, _prd, _acc, _ro] = four_connections(&mut app, &workers);
    app.run_on("SELECT 1".to_owned(), &[51]);
    app.tabs.add_for(Some(53));
    app.run("SELECT 2".to_owned());

    app.request_cancel();

    assert!(
        app.link(53)
            .is_some_and(|link| link.cancel_flag().load(Ordering::Relaxed)),
        "the tab on screen is cancelled"
    );
    assert!(
        app.link(51)
            .is_some_and(|link| !link.cancel_flag().load(Ordering::Relaxed)),
        "the run is left alone"
    );
}

// a finished run is forgotten: one that stayed would make every later Run on… do nothing.
#[test]
fn a_run_that_is_over_lets_the_next_one_open_its_tabs() {
    let (mut app, workers) = app_on_test_workers();
    let [(_sent, tst), ..] = four_connections(&mut app, &workers);
    app.run_on("SELECT 1".to_owned(), &[51]);
    let query_id = app.link(51).expect("tst").session.query_id;
    tst.send(Event::QueryDone {
        query_id,
        elapsed: Duration::from_millis(1),
        total_rows: 0,
    })
    .unwrap();
    app.drain_events();
    let before = app.tabs.ids().count();

    app.run_on("SELECT 2".to_owned(), &[51]);

    assert_eq!(app.tabs.ids().count(), before + 1);
}

// a connection that cannot take the script says so in its own tab and the others still run: a
// queue that stopped there would leave them unasked.
#[test]
fn a_connection_that_cannot_start_fails_its_tab_and_the_queue_goes_on() {
    let (mut app, workers) = app_on_test_workers();
    let [(tst_sent, _tst), _, _, _ro] = four_connections(&mut app, &workers);
    app.link_mut(52).expect("prd").session.server = None;
    app.link_mut(54).expect("acc").session.start_query();

    app.run_on("SELECT 1".to_owned(), &[52, 54, 51]);

    assert_eq!(status_of(&mut app, 52), Status::Failed(NOT_READY.into()));
    assert_eq!(
        status_of(&mut app, 54),
        Status::Failed(ANOTHER_RUNNING.into())
    );
    assert_eq!(sent_execute(&tst_sent).0, "SELECT 1");
}

// the tab that asked is closed while the question is open: the connections behind it must still
// start, or they wait for an answer nobody can give.
#[test]
fn closing_the_tab_of_an_open_question_does_not_stall_the_queue() {
    let (mut app, workers) = app_on_test_workers();
    let [_tst, _prd, (acc_sent, _acc), _ro] = four_connections(&mut app, &workers);
    app.run_on("DELETE FROM t".to_owned(), &[52, 54]);
    let asked = app.confirm.as_ref().expect("production asks").tab;
    let index = (0..app.tabs.ids().count())
        .find(|index| {
            app.tabs.select(*index);
            app.tabs.active().id == asked
        })
        .expect("the tab of the question");
    app.tabs.close(index);

    confirm(&mut app);

    assert_eq!(
        app.confirm.as_ref().map(|question| question.profile_id),
        Some(54),
        "acceptance asks next"
    );
    assert!(no_run_sent(&acc_sent));
}
