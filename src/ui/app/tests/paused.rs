use super::super::export::EXPORT;
use super::super::paused::{LOAD_ALL, LOAD_ALL_ASK, NO, STOP, YES};
use super::*;

/// The allowance the fake worker of the test app's connection holds.
fn allowance(app: &App) -> u64 {
    let Backend::Sql(handle) = &link(app).backend else {
        panic!("the test app runs on a SQL worker");
    };
    handle.allowance.load(Ordering::Relaxed)
}

/// Whether the cancel flag of the test app's connection is raised.
fn cancel_raised(app: &App) -> bool {
    link(app).cancel_flag().load(Ordering::Relaxed)
}

/// An app whose run with a row limit of 100 000 paused at its allowance.
fn paused_app() -> (App, Sender<Event>, u64) {
    paused_app_on("SELECT * FROM big")
}

/// [`paused_app`] running `sql`, whose count the fake counter answers with 150 000 rows and
/// records.
fn paused_app_on(sql: &str) -> (App, Sender<Event>, u64) {
    let (mut app, _sent, events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    app.settings.row_limit = 100_000;
    app.count_rows = Box::new(|_cfg, query, _cancel, _ctx| {
        let (answer, receiver) = mpsc::channel();
        answer.send(Ok(150_000)).unwrap();
        COUNTED.with(|counted| counted.borrow_mut().push(query));
        receiver
    });
    let query_id = connected_query(&mut app, sql);
    events
        .send(Event::Paused {
            query_id,
            rows: 100_000,
        })
        .unwrap();
    app.drain_events();
    (app, events, query_id)
}

thread_local! {
    /// The queries the fake counter was asked to run on this test's thread.
    static COUNTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };

    /// A count the test holds open: its answer channel and the cancel flag it watches.
    static HELD_COUNT: std::cell::RefCell<Option<HeldCount>> =
        const { std::cell::RefCell::new(None) };
}

/// A count the test answers itself: its answer channel and the cancel flag it watches.
type HeldCount = (mpsc::Sender<Result<u64, String>>, Arc<AtomicBool>);

/// Clicks the button drawn as `wanted` in the results area.
fn click(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
}

// A pause the tab does not show leaves the user watching a frozen "N rows…" with no way on; the
// count must read as the worker's, grouped so a long one can be read.
#[test]
fn a_paused_run_shows_the_bar_with_the_formatted_count() {
    let (mut app, _events, _id) = paused_app();

    let drawn = texts(|ui| app.show_results(ui));

    assert!(
        drawn.iter().any(|text| text == "Paused at 100 000 rows —"),
        "{drawn:?}"
    );
    assert!(drawn.iter().any(|text| text == "Load 100 000 more"));
    assert!(drawn.iter().any(|text| text == LOAD_ALL));
    assert!(drawn.iter().any(|text| text == STOP));
}

// Each run starts with the limit as its allowance and Load more adds the limit to it: a start at
// the old run's allowance, or a lift to "all", hides the pause the user asked for.
#[test]
fn a_run_starts_at_the_limit_and_load_more_raises_it_by_the_limit() {
    let (mut app, _events, _id) = paused_app();
    assert_eq!(allowance(&app), 100_000);

    click(&mut app, "Load 100 000 more");

    assert_eq!(allowance(&app), 200_000);
    assert!(
        !texts(|ui| app.show_results(ui))
            .iter()
            .any(|text| text.starts_with("Paused at")),
        "the bar goes until the worker pauses again"
    );
}

// A limit of 0 sent as an allowance of 0 pauses the run before its first row.
#[test]
fn a_limit_of_zero_starts_the_run_without_an_allowance() {
    let (mut app, _sent, _events) = app_on_test_channels();
    connect_as(&mut app, Environment::Local, false, "reporting");
    app.settings.row_limit = 0;

    connected_query(&mut app, "SELECT 1");

    assert_eq!(allowance(&app), u64::MAX);
}

// Stop must cancel and keep the loaded rows, and the status must say where it stopped, not the
// worker's bare "cancelled".
#[test]
fn stop_raises_cancel_and_the_status_reads_stopped_at_the_rows() {
    let (mut app, events, query_id) = paused_app();

    click(&mut app, STOP);

    assert!(cancel_raised(&app));
    events
        .send(Event::QueryFailed {
            query_id,
            message: "cancelled".to_owned(),
        })
        .unwrap();
    app.drain_events();
    assert!(status_says(&mut app, "stopped at 100 000 rows"));
}

// Load all without the confirm lifts the allowance on one stray click.
#[test]
fn load_all_lifts_the_allowance_only_after_the_confirm() {
    let (mut app, _events, _id) = paused_app();

    click(&mut app, LOAD_ALL);
    assert_eq!(allowance(&app), 100_000, "asked, not yet lifted");
    assert!(
        texts(|ui| app.show_results(ui))
            .iter()
            .any(|text| text.ends_with("Load all?"))
    );

    click(&mut app, YES);
    assert_eq!(allowance(&app), u64::MAX);
}

// The user decides on the size: the question must carry the total and what is still to come, and
// must wait for the count instead of asking blind.
#[test]
fn load_all_asks_with_the_counted_total_and_the_rows_still_to_come() {
    let (mut app, _events, _id) = paused_app_on("SELECT * FROM big ORDER BY id");

    click(&mut app, LOAD_ALL);
    let drawn = texts(|ui| app.show_results(ui));

    assert!(
        drawn.contains(&"About 150 000 rows (50 000 more). Load all?".to_owned()),
        "{drawn:?}"
    );
    COUNTED.with(|counted| {
        assert_eq!(
            counted.borrow().as_slice(),
            ["SELECT COUNT_BIG(*) FROM (SELECT * FROM big) AS q"]
        );
    });
}

// A script that cannot be counted must still ask, and must not open a second connection for it.
#[test]
fn load_all_of_a_script_that_cannot_be_counted_asks_without_counting() {
    COUNTED.with(|counted| counted.borrow_mut().clear());
    let (mut app, _events, _id) = paused_app_on("EXEC big_report");

    click(&mut app, LOAD_ALL);

    assert!(texts(|ui| app.show_results(ui)).contains(&LOAD_ALL_ASK.to_owned()));
    COUNTED.with(|counted| assert!(counted.borrow().is_empty()));
}

// No must leave the run paused at its allowance, with the bar back to its buttons.
#[test]
fn no_keeps_the_pause() {
    let (mut app, _events, _id) = paused_app();

    click(&mut app, LOAD_ALL);
    click(&mut app, NO);

    assert_eq!(allowance(&app), 100_000);
    assert!(texts(|ui| app.show_results(ui)).contains(&LOAD_ALL.to_owned()));
}

// A count runs on a connection of its own: closing the link has to raise the cancel flag it watches
// and drop the total it answers with, or the bar keeps naming rows for a server the user left.
#[test]
fn closing_the_link_cancels_its_count_and_drops_its_late_answer() {
    let (mut app, _events, _id) = paused_app();
    app.count_rows = Box::new(|_cfg, _query, cancel, _ctx| {
        let (answer, receiver) = mpsc::channel();
        HELD_COUNT.with(|held| {
            *held.borrow_mut() = Some((answer, cancel));
        });
        receiver
    });

    click(&mut app, LOAD_ALL);
    app.close_link(STORED_PROFILE);

    HELD_COUNT.with(|held| {
        let (answer, cancel) = held.borrow_mut().take().expect("Load all started a count");
        assert!(cancel.load(Ordering::Relaxed), "the count was left running");
        answer.send(Ok(150_000)).unwrap();
    });
    app.drain_events();

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        !drawn.iter().any(|text| text.contains("150 000")),
        "the late count is shown: {drawn:?}"
    );
    assert!(
        !drawn.iter().any(|text| text.starts_with("Paused at")),
        "the bar of a closed connection stays: {drawn:?}"
    );
}

// The export writes what is loaded: a menu that is silent about it lets the user think the whole
// table is exported.
#[test]
fn the_export_menu_notes_the_loaded_rows_while_paused() {
    let (mut app, _events, _id) = paused_app();
    app.tabs.active().sets = vec![sample_set()];
    let label = format!("{} {EXPORT} {}", icons::EXPORT, icons::CARET_DOWN);

    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let menu = text_center(&ctx, |ui| app.show_results(ui), &label);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(menu));
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert!(
        names(&drawn, "exports the 100 000 loaded rows"),
        "{drawn:?}"
    );
}

/// A two-column set of two rows.
fn sample_set() -> Arc<ResultSet> {
    Arc::new(chunk(2, 2, "x"))
}
