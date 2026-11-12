use std::path::PathBuf;

use super::super::export::Export;
use super::*;
use crate::model::export::Format;
use crate::ui::icons;

/// The script the free query tab of these tests runs.
const QUERY: &str = "SELECT naam, qty FROM shop.dbo.Invoice;";

/// The rows of the tab's first set: `qty` running 3, 1, 2 and `naam` running cy, bo, ada, so
/// sorting either column moves every row.
pub(super) fn rows() -> ResultSet {
    set_with(&["cy", "3", "bo", "1", "ada", "2"])
}

/// The rows of a second set: `qty` running 9, 7, 8, so its own order, the order of the first set
/// and no order at all draw three different sequences.
fn other_rows() -> ResultSet {
    set_with(&["ada", "9", "cy", "7", "bo", "8"])
}

/// A `naam`/`qty` set of three rows from `cells`, row-major.
fn set_with(cells: &[&str]) -> ResultSet {
    let mut set = ResultSet::new(
        [("naam", "nvarchar"), ("qty", "int")]
            .map(|(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .to_vec(),
    );
    for value in cells {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    set
}

/// Hands the query the app is running its rows, the way the DB thread does.
pub(super) fn rows_of(app: &mut App, events: &Sender<Event>, set: ResultSet) {
    let query_id = link_mut(app).session.query_id;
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
pub(super) fn free_query_tab(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    connect_to(app, "example.test", "shop");
    app.run(QUERY.to_owned());
    sent_execute(sent);
    rows_of(app, events, rows());
    finish_query(app, events);
}

/// The same tab with a second result set of its own, so a test can sort one and look at the other.
fn second_set(app: &mut App) {
    app.tabs.active().sets.push(Arc::new(other_rows()));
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
pub(super) fn tab_order(app: &mut App) -> Option<(usize, bool, Vec<u32>)> {
    app.tabs.active().order.clone()
}

/// One frame of the results area, then the centre of `wanted` in that same context.
fn results_at(app: &mut App, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    text_center(ctx, |ui| app.show_results(ui), wanted)
}

/// One frame of the results area with a click on `wanted` in it.
pub(super) fn click_in_results(app: &mut App, ctx: &egui::Context, wanted: &str) {
    let at = text_center(ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), ctx, click_in(at));
}

/// Clicks the header of `qty` as it is drawn now, and waits for the order it asked for.
pub(super) fn sort_qty(app: &mut App, ctx: &egui::Context, header: &str) {
    let at = results_at(app, ctx, header);
    frame_of(|ui| app.show_results(ui), ctx, click_in(at));
    await_sort(app);
}

/// The order of `wanted` in the text `drawn` drew.
fn drawn_at(drawn: &[String], wanted: &str) -> usize {
    drawn
        .iter()
        .position(|text| text == wanted)
        .unwrap_or_else(|| panic!("{wanted} is drawn: {drawn:?}"))
}

/// The text the cell viewer of `app` draws.
fn viewer(app: &mut App) -> Vec<String> {
    texts(|ui| app.show_cell_viewer(ui))
}

/// The text a frame asked the platform to copy.
fn copied(mut output: egui::FullOutput) -> String {
    output.textures_delta.clear();
    output
        .platform_output
        .commands
        .iter()
        .find_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The text the copy menu puts on the clipboard for the set on screen.
pub(super) fn copy_of(app: &mut App, format: Format) -> String {
    let ctx = egui::Context::default();
    copied(ctx.run_ui(window_input(Vec::new()), |ui| {
        app.copy_set(ui.ctx(), format);
    }))
}

/// A file in the temporary directory, named so no other test writes to it.
fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("mssql-ui-{}-{name}", std::process::id()))
}

/// Waits for the export thread to answer, and returns the file it wrote.
pub(super) fn export_of(app: &mut App, format: Format, name: &str) -> (String, usize) {
    let path = temp_file(name);
    app.write_export(&egui::Context::default(), format, path.clone());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(app.export, Some(Export::Done { .. } | Export::Failed(_))) {
        app.drain_exports();
        if Instant::now() >= deadline {
            panic!("the export thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let rows = match app.export {
        Some(Export::Done { rows, .. }) => rows,
        Some(Export::Failed(_)) | None => panic!("the export wrote the file"),
        Some(Export::Running) => panic!("the export is still writing"),
    };
    let written = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    (written, rows)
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
    assert_eq!(tab_order(&mut app), Some((1, false, vec![1, 2, 0])));

    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        drawn_at(&drawn, "bo") < drawn_at(&drawn, "ada")
            && drawn_at(&drawn, "ada") < drawn_at(&drawn, "cy"),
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
    sort_qty(&mut app, &ctx, "qty");
    assert_eq!(tab_order(&mut app), Some((1, false, vec![1, 2, 0])));

    sort_qty(&mut app, &ctx, &format!("{} qty", icons::SORT_ASCENDING));
    assert_eq!(tab_order(&mut app), Some((1, true, vec![0, 2, 1])));

    sort_qty(&mut app, &ctx, &format!("{} qty", icons::SORT_DESCENDING));
    assert_eq!(
        tab_order(&mut app),
        None,
        "the third click turns the order off"
    );
    assert!(no_run_sent(&sent), "and a free query tab runs nothing");
}

// a column the user has never sorted starts ascending: reading the direction of the column already
// sorted starts the new one descending, and the rows run the wrong way off the first click.
#[test]
fn a_header_click_on_another_column_starts_ascending() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    sort_qty(&mut app, &ctx, "naam");

    assert_eq!(tab_order(&mut app), Some((0, false, vec![2, 1, 0])));
}

// an order computed while another tab was on screen: it permutes rows of a tab the user walked
// away from, so the tab that asked keeps none and the tab now shown is left alone.
#[test]
fn an_order_answer_for_another_tab_is_dropped() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    let asked = app.tabs.active().id;

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");

    app.tabs.add();
    app.tabs.active().sets.push(Arc::new(other_rows()));
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    await_sort(&mut app);
    assert_eq!(app.sort, None, "the answer was taken in");
    assert_eq!(tab_order(&mut app), None, "the tab now shown got no order");
    app.tabs.select(0);
    assert_eq!(app.tabs.active().id, asked, "the asking tab is back");
    assert_eq!(tab_order(&mut app), None, "and it got none either");
}

// an order computed for the set the user stopped looking at: it permutes another set's rows, and
// the grid draws rows in an order nobody asked for.
#[test]
fn an_order_answer_for_another_set_is_dropped() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    second_set(&mut app);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    app.tab = ResultsTab::Set(1);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    await_sort(&mut app);
    assert_eq!(app.sort, None, "the answer was taken in");
    assert_eq!(
        tab_order(&mut app),
        None,
        "the asked set is no longer on screen"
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
    rows_of(&mut app, &events, other_rows());
    finish_query(&mut app, &events);

    await_sort(&mut app);
    assert_eq!(app.sort, None, "the answer was taken in");
    assert_eq!(tab_order(&mut app), None, "and left no order");
}

// an answer of an ask the user replaced: it lands after the order that was asked for later and
// puts the earlier column back on the rows.
#[test]
fn an_answer_of_a_replaced_ask_does_not_overwrite_the_new_order() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "qty");
    assert!(app.sort.is_some(), "the qty sort is still on its way");
    sort_qty(&mut app, &ctx, "naam");
    assert_eq!(tab_order(&mut app), Some((0, false, vec![2, 1, 0])));

    std::thread::sleep(Duration::from_millis(200));
    app.drain_sorts();
    assert_eq!(
        tab_order(&mut app),
        Some((0, false, vec![2, 1, 0])),
        "the late qty answer left the naam order alone"
    );
}

// turning the order off while a sort is on its way has to discard that answer too: a pending
// answer would resurrect the order the user just switched off.
#[test]
fn turning_the_order_off_discards_a_sort_still_on_its_way() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    sort_qty(&mut app, &ctx, &format!("{} qty", icons::SORT_ASCENDING));
    assert_eq!(tab_order(&mut app), Some((1, true, vec![0, 2, 1])));

    click_in_results(&mut app, &ctx, "naam");
    assert!(app.sort.is_some(), "the naam sort is on its way");
    click_in_results(&mut app, &ctx, &format!("{} qty", icons::SORT_DESCENDING));
    assert_eq!(
        tab_order(&mut app),
        None,
        "the qty click turned the order off"
    );
    assert_eq!(app.sort, None, "and retired the naam ask");

    std::thread::sleep(Duration::from_millis(200));
    app.drain_sorts();
    assert_eq!(tab_order(&mut app), None, "the naam answer found no ask");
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
    assert_eq!(tab_order(&mut app), None, "and no order landed");
    assert!(no_run_sent(&sent), "and nothing re-ran");
}

// a tab holds one order, so it belongs to the set it was computed for: drawn through another set
// of the same tab it permutes rows nobody sorted, in the grid, in the viewer and in the file.
#[test]
fn a_set_shows_the_order_it_was_sorted_in() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    second_set(&mut app);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    app.tab = ResultsTab::Set(1);
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        drawn_at(&drawn, "ada") < drawn_at(&drawn, "cy")
            && drawn_at(&drawn, "cy") < drawn_at(&drawn, "bo"),
        "the second set keeps its own order: {drawn:?}"
    );
    assert!(
        !names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "and no arrow: {drawn:?}"
    );

    app.cell = vec![None, Some(Selection { row: 0, col: 0 })];
    let shown = viewer(&mut app);
    assert!(names(&shown, "ada"), "the viewer of that row: {shown:?}");

    let (written, rows) = export_of(&mut app, Format::Csv, "Q-25-other-set.csv");
    assert_eq!(written, "naam,qty\r\nada,9\r\ncy,7\r\nbo,8\r\n");
    assert_eq!(rows, 3, "the rows it wrote");
}

// a header click in a set that was never sorted starts ascending: cycling from the order of
// another set turns it descending, or off.
#[test]
fn a_header_click_in_another_set_starts_ascending() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    second_set(&mut app);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    app.tab = ResultsTab::Set(1);
    sort_qty(&mut app, &ctx, "qty");

    assert_eq!(tab_order(&mut app), Some((1, false, vec![1, 2, 0])));
    let (written, _) = export_of(&mut app, Format::Csv, "Q-25-second-set.csv");
    assert_eq!(written, "naam,qty\r\ncy,7\r\nbo,8\r\nada,9\r\n");
}

// a pinned set is a result tab of its own: sorting it orders the pinned rows, and the ask is
// answered for that slot instead of being dropped as another set's.
#[test]
fn sorting_a_pinned_set_orders_that_pinned_set() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    app.tabs.pin(0);

    let ctx = egui::Context::default();
    app.tab = ResultsTab::Pinned(0);
    sort_qty(&mut app, &ctx, "qty");

    assert_eq!(tab_order(&mut app), Some((1, false, vec![1, 2, 0])));
    let (written, rows) = export_of(&mut app, Format::Csv, "Q-25-pinned.csv");
    assert_eq!(written, "naam,qty\r\nbo,1\r\nada,2\r\ncy,3\r\n");
    assert_eq!(rows, 3, "the pinned rows");
}

// the viewer shows the cell the grid handed back, which counts display rows: reading it as a row of
// the set shows the cell of another row than the one the user clicked.
#[test]
fn the_cell_viewer_shows_the_cell_under_the_sorted_row() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    app.cell = vec![Some(Selection { row: 0, col: 0 })];

    let drawn = viewer(&mut app);
    assert!(names(&drawn, "bo"), "the first row on screen: {drawn:?}");
    assert!(
        !names(&drawn, "cy"),
        "not the row that was there before: {drawn:?}"
    );
}

// the copy menu takes the set the user sees: writing the rows as they came from the server hands
// over a clipboard whose order does not match the grid.
#[test]
fn a_copy_puts_the_sorted_rows_on_the_clipboard() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");

    assert_eq!(
        copy_of(&mut app, Format::Csv),
        "naam,qty\r\nbo,1\r\nada,2\r\ncy,3\r\n"
    );
}

// an export of a sorted set that writes the rows as they came from the server hands the user a file
// whose order does not match what they copied, saw and exported.
#[test]
fn an_export_writes_the_rows_in_the_order_the_tab_shows_them() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");

    let (written, rows) = export_of(&mut app, Format::Csv, "Q-25-sorted.csv");
    assert_eq!(written, "naam,qty\r\nbo,1\r\nada,2\r\ncy,3\r\n");
    assert_eq!(rows, 3, "the display rows it wrote");
}

// a tab that ran again has no order to show: an arrow left in its header invites a click that turns
// a sort off that is already off, and its rows come back in the order the server sent them.
#[test]
fn running_the_tab_again_clears_its_order_and_its_arrow() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    assert!(tab_order(&mut app).is_some(), "the tab is sorted");

    app.run(QUERY.to_owned());
    sent_execute(&sent);
    rows_of(&mut app, &events, rows());
    finish_query(&mut app, &events);

    assert_eq!(tab_order(&mut app), None, "the run cleared its order");
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        names(&drawn, "qty") && !names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "and the header is drawn without an arrow: {drawn:?}"
    );
}
