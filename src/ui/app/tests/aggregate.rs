use super::sort::{free_query_tab, sort_qty};
use super::*;

/// A connected free query tab showing the `naam`/`qty` rows, drawn once so its slot state exists.
fn shown() -> (App, egui::Context) {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    (app, ctx)
}

/// Selects the block from `from` to `to` (row, col) and draws a frame, which starts its thread.
fn select(app: &mut App, ctx: &egui::Context, from: (usize, usize), to: (usize, usize)) {
    app.cell[0] = Some(Selection {
        row: from.0,
        col: from.1,
    });
    app.extent[0] = Some(Selection {
        row: to.0,
        col: to.1,
    });
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
}

/// The status text once the thread has answered.
fn answered(app: &mut App) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    while app
        .aggregate
        .as_ref()
        .is_some_and(|(_, result)| result.is_none())
    {
        app.drain_aggregates();
        assert!(
            Instant::now() < deadline,
            "the aggregate thread never answered"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    app.aggregate_text().unwrap_or_default()
}

// the thread's answer has to reach the status line, a frame must not wait for it (a scan of a
// million cells inline stalls the UI), a block dragged up and to the left is the same block, and
// ending the block or leaving its result tab hides the text.
#[test]
fn the_status_line_shows_the_block_after_its_thread_answers() {
    let (mut app, ctx) = shown();
    select(&mut app, &ctx, (2, 1), (0, 1));
    assert_eq!(app.aggregate_text().as_deref(), Some("computing…"));

    assert_eq!(
        answered(&mut app),
        "count 3 · distinct 3 · sum 6 · avg 2 · min 1 · max 3"
    );

    select(&mut app, &ctx, (2, 1), (1, 0));
    assert_eq!(answered(&mut app), "count 4 · distinct 4");

    app.tab = ResultsTab::Set(1);
    assert_eq!(app.aggregate_text(), None);
    app.tab = ResultsTab::Set(0);

    app.extent[0] = None;
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert_eq!(app.aggregate_text(), None);
}

// a block replaced before the first thread answers: the late answer of the old block must not be
// filed under the new one.
#[test]
fn an_answer_for_a_replaced_block_is_dropped() {
    let (mut app, ctx) = shown();
    select(&mut app, &ctx, (0, 1), (2, 1));
    select(&mut app, &ctx, (0, 1), (0, 1));
    assert_eq!(
        answered(&mut app),
        "count 1 · distinct 1 · sum 3 · avg 3 · min 3 · max 3"
    );
    std::thread::sleep(Duration::from_millis(100));
    app.drain_aggregates();
    assert_eq!(
        app.aggregate_text().as_deref(),
        Some("count 1 · distinct 1 · sum 3 · avg 3 · min 3 · max 3")
    );
}

// a sort moves the cells under the same display rows: the old sum would stay on screen.
#[test]
fn sorting_recomputes_the_block() {
    let (mut app, ctx) = shown();
    select(&mut app, &ctx, (0, 1), (1, 1));
    assert!(answered(&mut app).contains("sum 4"));

    sort_qty(&mut app, &ctx, "qty");
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(answered(&mut app).contains("sum 3"));
}
