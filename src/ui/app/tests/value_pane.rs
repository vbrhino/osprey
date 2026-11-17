//! The pane beside the grid that shows the picked cell of a key (Y-40).

use egui_kittest::kittest::Queryable;

use super::redis::{answer_first_scan, open_redis, redis_profile};
use super::sort::{sort_qty, tab_order};
use super::view::{HIDE_VALUE, SHOW_VALUE, VALUE_PANEL};
use super::*;

/// The connection the key tab of this file opens on.
const PROFILE: i64 = 43;

/// The key its tab shows, as `examples/seed_fixtures.rs` seeds it.
const KEY: &str = "shop:customer:1";

/// The fields of that key: the city is the cell the tests pick.
const FIELDS: [(&str, &str); 2] = [("name", "Klant 1"), ("city", "Antwerpen")];

/// An app on a fake Redis thread, on the key tab of [`KEY`], with its fields read in.
fn on_key_tab() -> App {
    on_key_tab_in(Store::open_in_memory().expect("in memory store"))
}

/// The same, on `store`, so a test can read back what the pane saved.
fn on_key_tab_in(store: Store) -> App {
    let (mut app, workers) = app_on_kv_worker_store(Some(store), None);
    let (sent, events, _cancel) =
        open_redis(&mut app, &workers, redis_profile(PROFILE, false, "0"));
    answer_first_scan(&mut app, &sent, &events, KEY, "hash");
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Keys(KeyTreeAction::Open(KEY.to_owned())),
    });
    let query_id = match sent
        .try_iter()
        .find(|command| matches!(command, KvCommand::ReadKey { .. }))
    {
        Some(KvCommand::ReadKey { query_id, .. }) => query_id,
        _ => panic!("opening a key asks its thread for a page"),
    };
    ship_fields(&events, query_id);
    app.drain_events();
    app
}

/// Ships the page of a key read the way the Redis thread does: the `field | value` rows of the key,
/// the page that says how many entries it holds, and the end of the read.
fn ship_fields(events: &Sender<Event>, query_id: u64) {
    let columns: Vec<ColumnMeta> = [("field", ""), ("value", "")]
        .map(|(name, type_name)| ColumnMeta {
            name: name.to_owned(),
            type_name: type_name.to_owned(),
        })
        .to_vec();
    let mut set = ResultSet::new(columns.clone());
    for (field, value) in FIELDS {
        for cell in [field, value] {
            set.push_cell(|text| {
                text.push_str(cell);
                true
            })
            .expect("a cell inside the arena");
        }
    }
    events
        .send(Event::ResultStarted {
            query_id,
            set_index: 0,
            columns,
        })
        .expect("the set opens");
    events
        .send(Event::Rows {
            query_id,
            set_index: 0,
            rows: set,
        })
        .expect("the page arrives");
    events
        .send(Event::KeyPage {
            query_id,
            entries: FIELDS.len() as u64,
            total: Some(FIELDS.len() as u64),
            next: None,
        })
        .expect("the page ends");
    events
        .send(Event::QueryDone {
            query_id,
            elapsed: Duration::from_millis(1),
            total_rows: FIELDS.len() as u64,
        })
        .expect("the read is done");
}

/// `app` in a window of its own, three frames in.
fn window(app: App) -> egui_kittest::Harness<'static, App> {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(crate::ui::theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// Clicks the cell of the grid that shows `wanted`, in the results area of `app`.
fn pick(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
}

// the pane shows the cell the grid holds picked, in the shape it has: what the field holds, and
// what kind of thing it is and how big, without the user opening another window for it.
#[test]
fn the_picked_cell_of_a_key_shows_in_the_pane() {
    let mut app = on_key_tab();
    pick(&mut app, "Antwerpen");

    let harness = window(app);

    let pane = harness.get_by_label("text · 9 B").rect();
    let drawn = harness
        .get_all_by_label("Antwerpen")
        .map(|node| node.rect())
        .collect::<Vec<_>>();
    assert!(
        drawn
            .iter()
            .any(|value| value.left() >= pane.left() - 1.0 && value.top() > pane.top()),
        "the pane draws the value under its own heading: {drawn:?} by {pane:?}"
    );
}

// the pane reads the row of the set behind the row the grid draws: a header click orders a key
// tab's rows, and the picked row is then a display row, not the row the value came from.
#[test]
fn the_pane_reads_the_row_behind_the_order_the_grid_draws_in() {
    let mut app = on_key_tab();
    let ctx = egui::Context::default();
    sort_qty(&mut app, &ctx, "field");
    assert_eq!(
        tab_order(&mut app),
        Some((0, false, vec![1, 0])),
        "city before name"
    );

    pick(&mut app, "Antwerpen");
    let shown = texts(|ui| app.show_results(ui));
    assert!(
        shown.iter().any(|text| text == "text · 9 B"),
        "the pane shows the city of the row it draws there: {shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text == "text · 7 B"),
        "the pane shows the row above the order: {shown:?}"
    );
}

// the pane follows the cell the grid moves to: a pane that keeps the value of the cell it first
// showed answers a question the user stopped asking.
#[test]
fn the_pane_follows_the_cell_the_grid_moves_to() {
    let mut app = on_key_tab();
    pick(&mut app, "Klant 1");

    pick(&mut app, "Antwerpen");
    let shown = texts(|ui| app.show_results(ui));
    assert!(shown.iter().any(|text| text == "text · 9 B"), "{shown:?}");
    assert!(
        !shown.iter().any(|text| text == "text · 7 B"),
        "the pane still names the cell before this one: {shown:?}"
    );
}

// a pane folded away leaves a strip that brings it back, and the choice is the store's for the next
// start; a pane that cannot be folded takes the grid's room from the user who wants it back.
#[test]
fn the_pane_folds_to_a_strip_that_brings_it_back() {
    let mut app = on_key_tab();
    pick(&mut app, "Antwerpen");
    let mut harness = window(app);
    harness.run_steps(2);

    harness.get_by_label(HIDE_VALUE).click();
    harness.run_steps(3);
    assert!(harness.query_by_label(HIDE_VALUE).is_none());
    assert!(harness.query_by_label(SHOW_VALUE).is_some());
    assert!(
        store(harness.state())
            .panel_collapsed(VALUE_PANEL)
            .expect("folded"),
        "the fold is the next start's"
    );

    harness.get_by_label(SHOW_VALUE).click();
    harness.run_steps(3);
    assert!(harness.query_by_label(HIDE_VALUE).is_some());
    assert!(
        !store(harness.state())
            .panel_collapsed(VALUE_PANEL)
            .expect("unfolded")
    );
}

// the width the user dragged the pane to is the width the next start draws, and it is written once,
// when the drag ends: a pane that measures itself every frame writes the store every frame, and one
// that measures itself wrong drifts a little on every start.
#[test]
fn the_pane_starts_at_the_stored_width_and_saves_it_only_when_it_moves() {
    let saved = Store::open_in_memory().expect("in memory store");
    saved.set_value_pane_width(500.0).expect("a dragged width");
    let app = on_key_tab_in(saved);
    assert_eq!(app.value_width, 500.0, "the width the store saved");

    let mut harness = window(app);
    harness.run_steps(4);
    assert_eq!(harness.state().value_width, 500.0, "nobody dragged it");
    assert_eq!(
        store(harness.state())
            .value_pane_width()
            .expect("nothing written"),
        500.0
    );
}
