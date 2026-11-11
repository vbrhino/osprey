use std::path::PathBuf;

use super::super::export::Export;
use super::*;
use crate::model::export::Format;
use crate::ui::icons;

/// The script the free query tab of these tests runs.
const QUERY: &str = "SELECT naam, qty FROM shop.dbo.Invoice;";

/// The rows of that query: `qty` running 3, 1, 2, so sorting it moves every row.
fn rows() -> ResultSet {
    let mut set = ResultSet::new(
        [("naam", "nvarchar"), ("qty", "int")]
            .map(|(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .to_vec(),
    );
    for value in ["ada", "3", "bo", "1", "cy", "2"] {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    set
}

/// Hands the query the app is running its rows, the way the DB thread does.
fn rows_of(app: &mut App, events: &Sender<Event>, set: ResultSet) {
    let query_id = app.session.query_id;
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
}

/// A connected app on a free query tab whose query answered with [`rows`], its `Execute` taken off
/// the channel so what a test reads next is what the sort did.
fn free_query_tab(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    connect_to(app, "example.test", "shop");
    app.run(QUERY.to_owned());
    sent_execute(sent);
    rows_of(app, events, rows());
    finish_query(app, events);
}

/// Waits for the app to stop waiting on its sort thread, and fails the test if it never does.
fn await_sort(app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.sort.is_some() {
        app.drain_sorts();
        if Instant::now() >= deadline {
            panic!("the sort thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The row order the tab on screen holds: column, direction, permutation.
fn order_of(app: &mut App) -> Option<(usize, bool, Vec<u32>)> {
    app.tabs.active().order.clone()
}

/// One frame of the results area, then the centre of `wanted` in that same context.
fn results_at(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    text_center(ctx, |ui| app.show_results(ui), wanted)
}

/// One frame of the results area with a click on `wanted` in it.
fn click_in_results(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let at = text_center(ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), ctx, click_in(at));
}

/// Clicks the header of `qty` as it is drawn now, and waits for the order it asked for.
fn click_qty(app: &mut App, ctx: &egui::Context, header: &str) {
    let at = results_at(app, ctx, header);
    frame_of(|ui| app.show_results(ui), ctx, click_in(at));
    await_sort(app);
}

/// The text the cell viewer of `app` draws.
fn viewer(app: &mut App) -> Vec<String> {
    texts(|ui| app.show_cell_viewer(ui))
}

/// A file in the temporary directory, named so no other test writes to it.
fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("mssql-ui-{}-{name}", std::process::id()))
}

/// Waits for the export thread to answer, and fails the test if it never does.
fn await_export(app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(app.export, Some(Export::Done { .. } | Export::Failed(_))) {
        app.drain_exports();
        if Instant::now() >= deadline {
            panic!("the export thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

// a free query tab has no ORDER BY to re-run, so its rows are ordered where they are: the header
// click has to reach a thread and the order it found has to land on the tab that asked for it.
#[test]
fn a_header_click_orders_the_rows_of_the_tab_that_asked() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let header = results_at(&mut app, &ctx, "qty");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    assert!(app.sort.is_some(), "the app waits on its sort thread");

    await_sort(&mut app);
    assert_eq!(order_of(&mut app), Some((1, false, vec![1, 2, 0])));

    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = |value: &str| {
        drawn
            .iter()
            .position(|text| text == value)
            .unwrap_or_else(|| panic!("{value} is drawn: {drawn:?}"))
    };
    assert!(
        at("bo") < at("cy") && at("cy") < at("ada"),
        "the grid draws the rows in the order it was handed: {drawn:?}"
    );
    assert!(
        names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "the header says which column the rows run in: {drawn:?}"
    );
}

// a second click has to turn the same column around and a third turn it off: an order that only
// ever restarts ascending leaves the user sorting by hand, and a turn-off that keeps the old
// permutation still draws the rows sorted.
#[test]
fn the_same_header_turns_the_order_around_and_then_turns_it_off() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_qty(&mut app, &ctx, "qty");
    assert_eq!(order_of(&mut app), Some((1, false, vec![1, 2, 0])));

    click_qty(&mut app, &ctx, &format!("{} qty", icons::SORT_ASCENDING));
    assert_eq!(order_of(&mut app), Some((1, true, vec![0, 2, 1])));

    click_qty(&mut app, &ctx, &format!("{} qty", icons::SORT_DESCENDING));
    assert_eq!(
        order_of(&mut app),
        None,
        "the third click turns the order off"
    );
    assert!(no_run_sent(&sent), "and a free query tab runs nothing");
}

// an order computed for rows the user walked away from: it permutes another tab's rows, or another
// set of the same tab, and the grid draws rows the user never saw in that order.
#[test]
fn an_order_answer_for_another_tab_or_another_set_is_dropped() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    let asked = app.tabs.active().id;

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    app.tabs.add();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    await_sort(&mut app);
    assert_eq!(app.sort, None, "the answer was taken in");
    app.tabs.select(0);
    assert_eq!(app.tabs.active().id, asked, "the asking tab is back");
    assert_eq!(order_of(&mut app), None, "and has no order");

    app.tab = ResultsTab::Set(0);
    app.tabs.active().sets.push(rows());
    click_in_results(&mut app, &ctx, "qty");
    app.tab = ResultsTab::Set(1);
    await_sort(&mut app);
    assert_eq!(
        order_of(&mut app),
        None,
        "the second set was not asked about"
    );
}

// rows the tab ran again are not the rows the order was computed over: an answer of the query
// before permutes the new rows, hiding some of them behind another order.
#[test]
fn an_order_answer_of_a_query_the_tab_ran_again_is_dropped() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    app.run(QUERY.to_owned());
    sent_execute(&sent);
    rows_of(&mut app, &events, rows());
    finish_query(&mut app, &events);

    await_sort(&mut app);
    assert_eq!(app.sort, None, "the answer was taken in");
    assert_eq!(order_of(&mut app), None, "and left no order");
}

// an order over rows that are still arriving drops the ones that come after it, and a tab that
// re-runs to sort loses rows the user already had: while its query streams, the click waits.
#[test]
fn a_header_click_while_the_tab_streams_its_rows_orders_nothing() {
    let (mut app, sent, events) = app_on_test_channels();
    connect_to(&mut app, "example.test", "shop");
    app.run(QUERY.to_owned());
    sent_execute(&sent);
    rows_of(&mut app, &events, rows());

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");

    assert_eq!(app.sort, None, "no sort thread was started");
    assert_eq!(order_of(&mut app), None, "and no order landed");
    assert!(no_run_sent(&sent), "and nothing re-ran");
}

// the viewer shows the cell the grid handed back, which counts display rows: reading it as a row of
// the set shows the cell of another row than the one the user clicked.
#[test]
fn the_cell_viewer_shows_the_cell_under_the_sorted_row() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_qty(&mut app, &ctx, "qty");
    app.cell = vec![Some(Selection { row: 0, col: 0 })];

    let drawn = viewer(&mut app);
    assert!(names(&drawn, "bo"), "the first row on screen: {drawn:?}");
    assert!(
        !names(&drawn, "ada"),
        "not the row that was there before: {drawn:?}"
    );
}

// an export of a sorted set that writes the rows as they came from the server hands the user a file
// whose order does not match what they copied, saw and exported.
#[test]
fn an_export_writes_the_rows_in_the_order_the_tab_shows_them() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_qty(&mut app, &ctx, "qty");
    let path = temp_file("Q-25-sorted.csv");

    app.write_export(&ctx, Format::Csv, path.clone());
    await_export(&mut app);
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert_eq!(written, "naam,qty\r\nbo,1\r\ncy,2\r\nada,3\r\n");
}

// a tab that ran again has no order to show: an arrow left in its header invites a click that turns
// a sort off that is already off, and its rows come back in the order the server sent them.
#[test]
fn running_the_tab_again_clears_its_order_and_its_arrow() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_qty(&mut app, &ctx, "qty");
    assert!(order_of(&mut app).is_some(), "the tab is sorted");

    app.run(QUERY.to_owned());
    sent_execute(&sent);
    rows_of(&mut app, &events, rows());
    finish_query(&mut app, &events);

    assert_eq!(order_of(&mut app), None, "the run cleared its order");
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "qty") && !names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "and the header is drawn without an arrow: {drawn:?}"
    );
}
