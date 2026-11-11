use super::sort::{copy_of, export_of, free_query_tab, sort_qty, tab_order};
use super::*;
use crate::model::export::Format;
use crate::ui::app::sort::order_of;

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
    app.tabs.active().sets[0] = names_and_quantities();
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
        if app.filtering.is_none() {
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

    assert_eq!(shown(&mut app), Some(vec![2, 0, 3]));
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
