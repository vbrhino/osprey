use super::table_tabs::{click_in_results, table_tab};
use super::*;
use crate::db::catalog::TableDetails;
use crate::ui::details_view::Details;

/// The `TableDetails` commands the app sent since the last look, by request id.
fn detail_requests(sent: &Receiver<Command>) -> Vec<u64> {
    sent.try_iter()
        .filter_map(|command| match command {
            Command::TableDetails { request_id, .. } => Some(request_id),
            _ => None,
        })
        .collect()
}

// Asking again on every frame of the Details view hammers the server for a table that has not
// changed; asking never leaves the view blank.
#[test]
fn the_details_view_asks_once_and_keeps_the_answer_of_the_tab_that_asked() {
    let (mut app, sent, events) = app_on_test_channels();
    table_tab(&mut app, &sent, &events);
    let ctx = egui::Context::default();

    click_in_results(&mut app, &ctx, "Details");
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    let asked = detail_requests(&sent);
    assert_eq!(asked.len(), 1, "one request for any number of frames");
    assert_eq!(app.tabs.active().details, Some(Details::Loading(asked[0])));

    events
        .send(Event::TableDetails {
            request_id: asked[0] + 1,
            details: Box::default(),
        })
        .unwrap();
    app.drain_events();
    assert_eq!(
        app.tabs.active().details,
        Some(Details::Loading(asked[0])),
        "an answer to another request is not this tab's"
    );

    events
        .send(Event::TableDetails {
            request_id: asked[0],
            details: Box::new(TableDetails::default()),
        })
        .unwrap();
    app.drain_events();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    assert_eq!(
        app.tabs.active().details,
        Some(Details::Ready(Box::default()))
    );
    assert!(detail_requests(&sent).is_empty(), "and no second request");
}
