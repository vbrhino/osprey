use super::*;

/// A two-column, two-row set whose cells all hold different text.
fn sample_set() -> ResultSet {
    let mut set = ResultSet::new(columns(2));
    for value in ["one", "two", "three", "four"] {
        set.push_cell(|text| {
            text.push_str(value);
            true
        })
        .unwrap();
    }
    set
}

// probe: does a click on a grid cell reach the selection the app keeps?
#[test]
fn probe_click_selects_a_cell() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.session.sets = vec![sample_set()];
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), "three");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
    assert_eq!(app.cell[0], Some(Selection { row: 1, col: 0 }));
}
