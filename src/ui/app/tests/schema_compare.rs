use super::*;
use crate::db::catalog::SchemaObject;
use crate::ui::schema_compare::COMPARE;

fn proc(name: &str, text: &str) -> SchemaObject {
    SchemaObject {
        schema: "dbo".to_owned(),
        name: name.to_owned(),
        kind: ObjectKind::Procedure,
        text: text.to_owned(),
    }
}

fn answer(events: &Sender<Event>, request_id: u64, objects: Vec<SchemaObject>) {
    events
        .send(Event::Schema {
            request_id,
            objects,
        })
        .unwrap();
}

// Compare must send one read per side, each under its own id, and an answer must land on the side
// that asked: swapped or merged sides would list a proc as changed that is the same.
#[test]
fn compare_reads_both_sides_and_lists_the_proc_that_differs() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "shop",
    );
    sent.try_iter().for_each(drop);
    let ctx = egui::Context::default();
    app.open_schema_compare();
    frame_of(|ui| app.show_schema_compare(ui.ctx()), &ctx, Vec::new());
    let button = text_center(&ctx, |ui| app.show_schema_compare(ui.ctx()), COMPARE);

    frame_of(
        |ui| app.show_schema_compare(ui.ctx()),
        &ctx,
        click_in(button),
    );

    let reads: Vec<(u64, String)> = sent
        .try_iter()
        .filter_map(|command| match command {
            Command::ReadSchema {
                request_id,
                database,
            } => Some((request_id, database)),
            _ => None,
        })
        .collect();
    assert_eq!(reads.len(), 2, "{reads:?}");
    assert_ne!(reads[0].0, reads[1].0);
    assert_eq!(reads[0].1, "shop");

    answer(&events, reads[0].0, vec![proc("GetOrders", "SELECT *")]);
    answer(&events, reads[1].0, vec![proc("GetOrders", "SELECT id")]);
    app.drain_events();
    let drawn = frame_of(|ui| app.show_schema_compare(ui.ctx()), &ctx, Vec::new());
    assert!(
        drawn
            .iter()
            .any(|text| text == "≠ dbo.GetOrders (procedure)"),
        "{drawn:?}"
    );
}

// A failed read must be told in the window, or the user waits on a comparison that never comes.
#[test]
fn a_failed_read_is_told_in_the_window() {
    let (mut app, workers) = app_on_test_workers();
    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, false),
        "shop",
    );
    sent.try_iter().for_each(drop);
    let ctx = egui::Context::default();
    app.open_schema_compare();
    frame_of(|ui| app.show_schema_compare(ui.ctx()), &ctx, Vec::new());
    let button = text_center(&ctx, |ui| app.show_schema_compare(ui.ctx()), COMPARE);
    frame_of(
        |ui| app.show_schema_compare(ui.ctx()),
        &ctx,
        click_in(button),
    );
    let Some(Command::ReadSchema { request_id, .. }) = sent.try_iter().next() else {
        panic!("no read was sent");
    };

    events
        .send(Event::SchemaFailed {
            request_id,
            message: "permission denied".to_owned(),
        })
        .unwrap();
    app.drain_events();

    let drawn = frame_of(|ui| app.show_schema_compare(ui.ctx()), &ctx, Vec::new());
    assert!(
        drawn
            .iter()
            .any(|text| text == "Reading left failed: permission denied"),
        "{drawn:?}"
    );
}
