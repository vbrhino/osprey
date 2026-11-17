use super::super::export::menu_label;
use super::es::{es_profile, open_es};
use super::sort::rows_of;
use super::table_tabs::{click_in_results, results_at, right_click_in, typed_set};
use super::views::{RESET_VIEW, VIEW};
use super::*;
use crate::es::index_query::IndexQuery;
use crate::sql::table_query::Filter;

/// The connection the index tab runs on.
const PROFILE: i64 = 31;

/// The index the tab searches.
const INDEX: &str = "orders";

/// The cluster an Elasticsearch connection names its saved views by.
const SERVER: &str = "https://example.test:9200";

/// The hits of [`INDEX`]: the id of each hit, its customer, its name and its status.
fn hits() -> ResultSet {
    typed_set(
        &[
            ("_id", "keyword"),
            ("customer_id", "double"),
            ("name", "keyword"),
            ("status", "keyword"),
        ],
        &[
            "1", "42", "Klant 42", "paid", //
            "2", "7", "Klant 7", "open",
        ],
    )
}

/// The mapping of [`INDEX`] as a listing answers it.
fn mapping_items() -> Vec<Item> {
    [
        ("customer_id", "integer"),
        ("name", "text"),
        ("status", "keyword"),
    ]
    .iter()
    .map(|(name, detail)| Item {
        name: (*name).to_owned(),
        detail: (*detail).to_owned(),
    })
    .collect()
}

/// A click on [`INDEX`] in the index tree.
fn open_index(app: &mut App) {
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Indices(IndexTreeAction::Open(INDEX.to_owned())),
    });
}

/// An app connected to a fake Elasticsearch thread, on the index tab of [`INDEX`] with its hits on
/// screen and everything it sent taken off the channel.
fn on_index_tab() -> (App, Receiver<EsCommand>, Sender<Event>) {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(PROFILE, true));
    open_index(&mut app);
    let asked = sent.try_iter().find_map(|command| match command {
        EsCommand::ListFields { request_id, .. } => Some(request_id),
        _ => None,
    });
    events
        .send(Event::EsListed {
            request_id: asked.expect("the mapping asked for"),
            index: Some(INDEX.to_owned()),
            items: mapping_items(),
        })
        .expect("the mapping answer");
    app.drain_events();
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);
    (app, sent, events)
}

/// Takes everything the app sent to its Elasticsearch thread since the last look.
fn forget(sent: &Receiver<EsCommand>) {
    sent.try_iter().for_each(drop);
}

/// The searches the app sent since the last look.
fn searches(sent: &Receiver<EsCommand>) -> Vec<String> {
    sent.try_iter()
        .filter_map(|command| match command {
            EsCommand::Execute { script, .. } => Some(script),
            _ => None,
        })
        .collect()
}

/// Leaves `field` out of the grid through the menu of its header.
fn hide(app: &mut App, ctx: &egui::Context, field: &str) {
    let header = results_at(app, ctx, field);
    frame_of(|ui| app.show_results(ui), ctx, right_click_in(header));
    click_in_results(app, ctx, "Hide column");
}

/// The `status = paid` chip the menu of the `paid` cell adds, which runs the search again; its hits
/// are answered, so the tab is back to showing rows.
fn filter_on_paid(
    app: &mut App,
    ctx: &egui::Context,
    sent: &Receiver<EsCommand>,
    events: &Sender<Event>,
) {
    let cell = results_at(app, ctx, "paid");
    frame_of(|ui| app.show_results(ui), ctx, right_click_in(cell));
    click_in_results(app, ctx, "Filter on this value");
    forget(sent);
    rows_of(app, events, hits());
    finish_query(app, events);
}

/// Writes what the tabs owe the store, as the frame that comes a second after the last change would.
fn write_now(app: &mut App) {
    app.index_views.changed = Some(Instant::now() - Duration::from_secs(2));
    app.save_index_views_when_due(&egui::Context::default());
}

/// Whether the results area draws `field`.
fn draws(app: &mut App, field: &str) -> bool {
    texts(|ui| app.show_results(ui))
        .iter()
        .any(|shown| shown == field)
}

// the view is the whole point of keeping it: an index that reopens with its hidden field back and
// its chip gone asks for every document again and shows a column the user put away.
#[test]
fn a_reopened_index_keeps_the_field_it_hid_and_the_chip_it_filtered_on() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();

    hide(&mut app, &ctx, "customer_id");
    assert!(!draws(&mut app, "customer_id"), "the field left the grid");
    filter_on_paid(&mut app, &ctx, &sent, &events);
    write_now(&mut app);

    app.tabs.close_active();
    open_index(&mut app);

    let mut wanted = IndexQuery::new(INDEX);
    wanted
        .filters
        .push(Filter::on_value("status", "keyword", Some("paid"), false));
    assert_eq!(
        app.tabs.active().index(),
        Some(&wanted),
        "the chip is back on the tab"
    );
    let asked = searches(&sent);
    let [script] = asked.as_slice() else {
        panic!("the reopened index runs one search");
    };
    assert!(
        script.contains("\"term\"") && script.contains("paid"),
        "and runs it: {script}"
    );
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);
    assert!(draws(&mut app, "status"), "the fields it keeps are drawn");
    assert!(
        !draws(&mut app, "customer_id"),
        "and the hidden one stays out"
    );
}

/// Where this frame of `ctx` draws the `row`th button named `glyph`, counting in the order the
/// menu draws its rows.
fn caret_at(ctx: &egui::Context, app: &mut App, glyph: &str, row: usize) -> egui::Pos2 {
    let output = ctx.run_ui(window_input(Vec::new()), |ui| app.show_results(ui));
    let drawn = output.shapes.clone();
    output.drop_without_applying_deltas();
    drawn
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == glyph)
        })
        .map(|clipped| clipped.shape.visual_bounding_rect().center())
        .nth(row)
        .unwrap_or_else(|| panic!("{row} + 1 `{glyph}` buttons are drawn"))
}

/// Where the results area draws `field`, or the end of what it draws when it does not draw it.
fn at(drawn: &[String], field: &str) -> usize {
    drawn
        .iter()
        .position(|shown| shown == field)
        .unwrap_or(usize::MAX)
}

// the order the user put the fields in is part of what the index reopens as: keeping only the
// fields they left out draws them again in the order the index happened to answer them.
#[test]
fn a_reopened_index_draws_its_fields_in_the_order_they_were_put_in() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();

    click_in_results(&mut app, &ctx, &menu_label(icons::EYE, VIEW));
    // the menu lists the fields as the hits have them: move `customer_id` in front of `_id`
    let up = caret_at(&ctx, &mut app, icons::CARET_UP, 1);
    frame_of(|ui| app.show_results(ui), &ctx, click_in(up));
    write_now(&mut app);

    app.tabs.close_active();
    open_index(&mut app);
    forget(&sent);
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);

    let drawn = texts(|ui| app.show_results(ui));
    assert!(
        at(&drawn, "customer_id") < at(&drawn, "_id"),
        "the field the user moved stays in front: {drawn:?}"
    );
}

// `Reset view` that only clears the tab leaves the store's row to bring the old view back on the
// next open, which is the opposite of what the entry says.
#[test]
fn reset_view_draws_every_field_again_and_forgets_the_saved_one() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();

    hide(&mut app, &ctx, "customer_id");
    filter_on_paid(&mut app, &ctx, &sent, &events);
    write_now(&mut app);
    assert!(
        store(&app)
            .index_view(SERVER, INDEX)
            .expect("the view of the index")
            .is_some(),
        "the store holds what the tab left"
    );

    click_in_results(&mut app, &ctx, &menu_label(icons::EYE, VIEW));
    click_in_results(&mut app, &ctx, RESET_VIEW);
    forget(&sent);
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);

    assert!(draws(&mut app, "customer_id"), "every field is drawn again");
    assert_eq!(
        app.tabs.active().index(),
        Some(&IndexQuery::new(INDEX)),
        "no chip and no order are left on the tab"
    );
    assert_eq!(
        store(&app)
            .index_view(SERVER, INDEX)
            .expect("the view of the index"),
        None,
        "and the store has nothing to bring back"
    );
}

// a store that refuses the write must not cost the user the change they just made: the tab keeps
// hiding the field and keeps searching, and the store is only said about.
#[test]
fn a_store_that_refuses_the_view_leaves_the_tab_working() {
    let (mut app, sent, events) = on_index_tab();
    store(&app)
        .conn()
        .execute(
            "CREATE TRIGGER index_views_refuse BEFORE INSERT ON index_views \
             BEGIN SELECT RAISE(ABORT, 'the store is read only'); END",
            [],
        )
        .expect("a trigger refusing every view");
    let ctx = egui::Context::default();

    hide(&mut app, &ctx, "customer_id");
    write_now(&mut app);

    assert!(
        status_says(&mut app, "index view is not saved"),
        "the refusal is said in the status line"
    );
    assert!(
        !draws(&mut app, "customer_id"),
        "the tab still hides the field it was told to"
    );

    filter_on_paid(&mut app, &ctx, &sent, &events);
    assert!(
        !draws(&mut app, "customer_id"),
        "and keeps hiding it through the next search"
    );
}
