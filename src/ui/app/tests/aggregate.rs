use super::sort::free_query_tab;
use super::*;

// the block's aggregate has to come back from its thread into the status line: a status line that
// never reads the answer shows "computing…" for good.
#[test]
fn a_selected_block_shows_its_sum_in_the_status_line() {
    let (mut app, sent, events) = app_on_test_channels();
    free_query_tab(&mut app, &sent, &events);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    app.cell[0] = Some(Selection { row: 0, col: 1 });
    app.extent[0] = Some(Selection { row: 2, col: 1 });
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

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
    let text = app.aggregate_text().unwrap();
    assert!(
        text.contains("count 3") && text.contains("sum 6") && text.contains("avg 2"),
        "{text}"
    );

    app.extent[0] = None;
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert_eq!(app.aggregate_text(), None);
}
