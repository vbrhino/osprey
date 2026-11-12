use super::sort::{click_in_results, copy_of, export_of, free_query_tab, sort_qty, tab_order};
use super::*;
use crate::model::export::Format;
use crate::ui::app::sort::order_of;
use crate::ui::grid::Selection;
use crate::ui::icons;

/// A `naam`/`qty` set of four rows: Ada 3, bob 1, cAt 2, dan 5. The text `a` is in all rows but bob,
/// in capitals and in lowercase.
fn names_and_quantities() -> ResultSet {
    let mut set = ResultSet::new(
        [("naam", "nvarchar"), ("qty", "int")]
            .map(|(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .to_vec(),
    );
    for value in ["Ada", "3", "bob", "1", "cAt", "2", "dan", "5"] {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    set
}

/// A free query tab holding [`names_and_quantities`].
fn tab_of_four(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>) {
    free_query_tab(app, sent, events);
    app.tabs.active().sets[0] = Arc::new(names_and_quantities());
}

fn ctrl_f() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}

/// Opens the box with Ctrl+F, types `text` into it and waits for the filter thread to answer;
/// returns what the last frame drew.
fn filter_by(app: &mut App, ctx: &egui::Context, text: &str) -> Vec<String> {
    frame_of(|ui| app.show_results(ui), ctx, vec![ctrl_f()]);
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    frame_of(
        |ui| app.show_results(ui),
        ctx,
        vec![egui::Event::Text(text.to_owned())],
    );
    await_filter(app, ctx)
}

/// Draws frames until the app no longer waits for a filter thread, and fails the test if it
/// always does.
fn await_filter(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        app.drain_filters();
        let drawn = frame_of(|ui| app.show_results(ui), ctx, Vec::new());
        if app.filtering.is_none() && app.filter_wait.is_none() {
            return drawn;
        }
        if Instant::now() >= deadline {
            panic!("the filter thread never answered");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The source rows the grid draws, in order.
fn shown(app: &mut App) -> Option<Vec<u32>> {
    let tab = app.tabs.active();
    order_of(tab, app.sorted_slot, app.filtered.as_ref(), app.tab).map(<[u32]>::to_vec)
}

// the box is the whole feature: Ctrl+F has to open it, the text has to reach a thread, and the box has to
// say how many of the rows it keeps. A compare that is case-sensitive would drop `Ada` and `cAt`.
#[test]
fn ctrl_f_filters_rows_ignoring_case_and_counts_them() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);

    let ctx = egui::Context::default();
    let drawn = filter_by(&mut app, &ctx, "a");

    assert_eq!(shown(&mut app), Some(vec![0, 2, 3]));
    assert!(
        names(&drawn, "3 of 4"),
        "the box counts the rows: {drawn:?}"
    );
    assert!(!names(&drawn, "bob"), "the grid hides the rest: {drawn:?}");
}

// closing the box must give back every row in the order the tab had: a filter that replaces the
// sort order drops the sort, and one that is not dropped keeps rows hidden.
#[test]
fn escape_closes_the_filter_and_restores_the_sorted_order() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    let sorted = tab_order(&mut app);
    assert_eq!(shown(&mut app), Some(vec![1, 2, 0, 3]));

    filter_by(&mut app, &ctx, "a");
    assert_eq!(shown(&mut app), Some(vec![2, 0, 3]));

    frame_of(|ui| app.show_results(ui), &ctx, vec![esc()]);
    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(shown(&mut app), Some(vec![1, 2, 0, 3]));
    assert_eq!(tab_order(&mut app), sorted, "the sort was never touched");
    assert!(names(&drawn, "bob"), "every row is back: {drawn:?}");
}

// a header click on a filtered set sorts the rows the filter keeps, not all of them, and keeps the
// filter: a filter computed in the old order would draw the kept rows unsorted.
#[test]
fn sorting_a_filtered_set_orders_the_kept_rows() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    filter_by(&mut app, &ctx, "a");

    sort_qty(&mut app, &ctx, "qty");
    await_filter(&mut app, &ctx);

    let drawn = frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(shown(&mut app), Some(vec![2, 0, 3]));
    assert!(
        names(&drawn, &format!("{} qty", icons::SORT_ASCENDING)),
        "the header still says the rows run by qty: {drawn:?}"
    );
}

// copy and export are what the user sees: a filter the clipboard and the file ignore hands over rows
// that were hidden.
#[test]
fn copy_and_export_follow_the_filter() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    filter_by(&mut app, &ctx, "a");

    let copied = copy_of(&mut app, Format::Csv);
    assert_eq!(copied.lines().count(), 4, "header and three rows: {copied}");
    assert!(!copied.contains("bob"), "{copied}");
    assert!(
        copied.find("cAt") < copied.find("Ada") && copied.find("Ada") < copied.find("dan"),
        "the sorted order is kept: {copied}"
    );

    let (written, rows) = export_of(&mut app, Format::Csv, "filtered.csv");
    assert_eq!(rows, 3);
    assert!(!written.contains("bob"), "{written}");
}

/// A free query tab of `rows` rows `r<n>`, `1`.
fn tab_of_many(app: &mut App, sent: &Receiver<Command>, events: &Sender<Event>, rows: usize) {
    free_query_tab(app, sent, events);
    let mut set = ResultSet::new(
        [("naam", "nvarchar"), ("qty", "int")]
            .map(|(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .to_vec(),
    );
    for row in 0..rows {
        for value in [format!("r{row}"), "1".to_owned()] {
            set.push_cell(|text| {
                text.push_str(&value);
                true
            })
            .unwrap();
        }
    }
    app.tabs.active().sets[0] = Arc::new(set);
}

// the card names the display `1 204 000`: a thousands separator that is missing or in the wrong place
// shows a number the user misreads, and the box says `…` while the thread has not answered.
#[test]
fn the_count_groups_thousands_and_waits_with_a_placeholder() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_many(&mut app, &sent, &events, 1_204);
    let ctx = egui::Context::default();

    frame_of(|ui| app.show_results(ui), &ctx, vec![ctrl_f()]);
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let waiting = frame_of(
        |ui| app.show_results(ui),
        &ctx,
        vec![egui::Event::Text("r".to_owned())],
    );
    assert!(names(&waiting, "… of 1 204"), "{waiting:?}");

    let drawn = await_filter(&mut app, &ctx);
    assert!(names(&drawn, "1 204 of 1 204"), "{drawn:?}");
}

// emptying the text is a way to clear too: a box that keeps its last answer after the text is gone
// leaves rows hidden with nothing on screen saying why.
#[test]
fn emptying_the_text_shows_every_row_again() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    filter_by(&mut app, &ctx, "a");
    assert_eq!(shown(&mut app), Some(vec![0, 2, 3]));

    let backspace = egui::Event::Key {
        key: egui::Key::Backspace,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    frame_of(|ui| app.show_results(ui), &ctx, vec![backspace]);
    let drawn = await_filter(&mut app, &ctx);

    assert_eq!(shown(&mut app), None);
    assert!(names(&drawn, "bob"), "{drawn:?}");
}

// the close button clears the filter like Esc does.
#[test]
fn the_close_button_shows_every_row_again() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    filter_by(&mut app, &ctx, "a");

    click_in_results(&mut app, &ctx, icons::X);
    let drawn = await_filter(&mut app, &ctx);

    assert_eq!(shown(&mut app), None);
    assert!(names(&drawn, "bob"), "{drawn:?}");
}

// text typed in two bursts before the pause is filtered once, by the whole text: an answer for the
// first burst applied to the second shows rows that do not contain what the box says.
#[test]
fn the_rows_kept_are_those_of_the_final_text() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    filter_by(&mut app, &ctx, "a");
    assert_eq!(shown(&mut app), Some(vec![0, 2, 3]));

    frame_of(
        |ui| app.show_results(ui),
        &ctx,
        vec![egui::Event::Text("d".to_owned())],
    );
    await_filter(&mut app, &ctx);

    assert_eq!(shown(&mut app), Some(vec![0]), "rows containing `ad`");
}

// rows that still stream in are not all there: an answer over the rows so far would drop the rest,
// so nothing is filtered until the query is done.
#[test]
fn nothing_is_filtered_while_the_query_streams() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    app.tabs.active().status = Status::Running { rows: 4 };
    let ctx = egui::Context::default();

    filter_by(&mut app, &ctx, "a");

    assert_eq!(shown(&mut app), None);
}

// Ctrl+F belongs to a result set: on the plan there is nothing to filter, and an open box that does
// nothing is a lie. Pressing it again must keep the text and the filter.
#[test]
fn ctrl_f_opens_only_on_a_set_and_keeps_the_text() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();

    app.tab = ResultsTab::Plan;
    frame_of(|ui| app.open_filter_on_shortcut(ui), &ctx, vec![ctrl_f()]);
    assert!(app.filter_box.is_none(), "no box on the plan");

    app.tab = ResultsTab::Set(0);
    filter_by(&mut app, &ctx, "a");
    frame_of(|ui| app.show_results(ui), &ctx, vec![ctrl_f()]);
    await_filter(&mut app, &ctx);
    assert_eq!(shown(&mut app), Some(vec![0, 2, 3]));
}

// the selected cell is a display row: under a filter it must read the row the filter shows there, not
// the row of the same number in the unfiltered set.
#[test]
fn the_cell_viewer_reads_the_row_the_filter_shows() {
    let (mut app, sent, events) = app_on_test_channels();
    tab_of_four(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "qty");
    filter_by(&mut app, &ctx, "a");

    app.cell = vec![Some(Selection { row: 0, col: 0 })];
    let drawn = texts(|ui| app.show_cell_viewer(ui));

    assert!(names(&drawn, "cAt"), "{drawn:?}");
}
