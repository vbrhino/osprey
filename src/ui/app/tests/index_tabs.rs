use super::es::{answer_listing, es_profile, open_es};
use super::sort::rows_of;
use super::table_tabs::{click_in_results, results_at, right_click_in, typed, typed_set};
use super::view::{COPY_AS_JSON, NO_HIT};
use super::*;
use crate::es::index_query::IndexQuery;
use crate::sql::table_query::{Filter, FilterOp};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

/// The connection the index tab runs on.
const PROFILE: i64 = 31;

/// The index the tab searches.
const INDEX: &str = "orders";

/// The mapping of [`INDEX`]: field and ES type. `name` is full text without a keyword sub-field.
const MAPPING: [(&str, &str); 5] = [
    ("created", "date"),
    ("customer_id", "integer"),
    ("name", "text"),
    ("status", "keyword"),
    ("total", "double"),
];

/// The mapping as the translator takes it.
fn types() -> BTreeMap<String, String> {
    MAPPING
        .iter()
        .map(|(field, es_type)| ((*field).to_owned(), (*es_type).to_owned()))
        .collect()
}

/// Two hits as the ES thread shapes them: every string a `keyword`, every number a `double`, the
/// nested `lines` array the raw JSON of what it holds.
fn hits() -> ResultSet {
    typed_set(
        &[
            ("_id", "keyword"),
            ("created", "keyword"),
            ("customer_id", "double"),
            ("name", "keyword"),
            ("status", "keyword"),
            ("total", "double"),
            ("lines", "keyword"),
        ],
        &[
            "1",
            "2026-01-02",
            "42",
            "Klant 42",
            "paid",
            "9.5",
            r#"[{"sku":"BK-001","qty":2},{"sku":"LK-020","qty":1}]"#,
            "2",
            "2026-02-03",
            "7",
            "Klant 7",
            "open",
            "3",
            "[]",
        ],
    )
}

/// The scripts of the `Execute`s and the indices of the `ListFields` sent since the last look.
fn sent_since(sent: &Receiver<EsCommand>) -> (Vec<String>, Vec<(u64, String)>) {
    let (mut scripts, mut fields) = (Vec::new(), Vec::new());
    for command in sent.try_iter() {
        match command {
            EsCommand::Execute { script, .. } => scripts.push(script),
            EsCommand::ListFields { request_id, index } => fields.push((request_id, index)),
            _ => {}
        }
    }
    (scripts, fields)
}

/// The search of the tab on screen.
fn search_of(app: &mut App) -> IndexQuery {
    app.tabs
        .active()
        .index()
        .cloned()
        .expect("a tab searching an index")
}

/// `query` as the request the tab must write and run, typed by [`MAPPING`].
fn request(query: &IndexQuery) -> String {
    query.console(&types()).expect("a request")
}

/// A connected app on the index tab of [`INDEX`]: its mapping answered, its first search answered
/// with [`hits`], and everything it sent taken off the channel.
fn index_tab(app: &mut App, sent: &Receiver<EsCommand>, events: &Sender<Event>) {
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Indices(IndexTreeAction::Open(INDEX.to_owned())),
    });
    let (_, fields) = sent_since(sent);
    let [(request_id, _)] = fields.as_slice() else {
        panic!("one mapping asked for: {fields:?}");
    };
    events
        .send(Event::EsListed {
            request_id: *request_id,
            index: Some(INDEX.to_owned()),
            items: mapping_items(),
        })
        .expect("the mapping answer");
    app.drain_events();
    rows_of(app, events, hits());
    finish_query(app, events);
}

/// The mapping of [`INDEX`] as a listing answers it.
fn mapping_items() -> Vec<Item> {
    MAPPING
        .iter()
        .map(|(name, detail)| Item {
            name: (*name).to_owned(),
            detail: (*detail).to_owned(),
        })
        .collect()
}

/// A click on [`INDEX`] in the tree.
fn open_index(app: &mut App) {
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Indices(IndexTreeAction::Open(INDEX.to_owned())),
    });
}

/// An app connected to a fake ES thread, on the index tab of [`INDEX`].
fn on_index_tab() -> (App, Receiver<EsCommand>, Sender<Event>) {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(PROFILE, true));
    index_tab(&mut app, &sent, &events);
    (app, sent, events)
}

/// The chip a header's menu adds for `field`, typed into with `value`.
fn chip_typed(app: &mut App, ctx: &egui::Context, field: &str, value: &str) {
    let header = results_at(app, ctx, field);
    frame_of(|ui| app.show_results(ui), ctx, right_click_in(header));
    click_in_results(app, ctx, "Filter on column");
    frame_of(|ui| app.show_results(ui), ctx, Vec::new());
    frame_of(|ui| app.show_results(ui), ctx, typed(value));
}

// an index tab draws a document grid: a nested array shows what it holds, in the count of its own
// field name; a tab that forgot that shows the JSON of every `lines` array and pushes the rest of
// the row out of the window.
#[test]
fn an_index_tab_shows_a_nested_array_as_what_it_holds() {
    let (mut app, _sent, _events) = on_index_tab();
    let drawn = texts(|ui| app.show_results(ui));
    assert!(drawn.iter().any(|shown| shown == "2 lines"), "{drawn:?}");
    assert!(drawn.iter().any(|shown| shown == "0 lines"), "{drawn:?}");
    assert!(
        !drawn.iter().any(|shown| shown.contains("BK-001")),
        "the raw JSON stays out of the grid: {drawn:?}"
    );
    // the id of a hit names the row rather than holding a field of it, and a count says what the cell
    // holds without being one: both read weak, as the row numbers beside them do
    let weak = egui::Context::default()
        .global_style()
        .visuals
        .weak_text_color();
    let painted = colored(|ui| app.show_results(ui));
    assert!(
        painted
            .iter()
            .any(|(text, color)| text == "2 lines" && *color == weak),
        "the count of a nested array is not weak text: {painted:?}"
    );
    assert_eq!(
        painted
            .iter()
            .filter(|(text, color)| text == "1" && *color == weak)
            .count(),
        2,
        "the row number and the id of the first hit read alike: {painted:?}"
    );
}

// a tab opened straight from the tree has no mapping, and without one `customer_id = 42` goes out
// as the string "42" and a text field cannot be told from a keyword; asked on every open, the
// thread lists the same mapping over and over.
#[test]
fn opening_an_index_asks_its_mapping_once() {
    let (mut app, sent, _events) = on_index_tab();

    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Indices(IndexTreeAction::Open(INDEX.to_owned())),
    });

    let (scripts, fields) = sent_since(&sent);
    assert_eq!(fields, [], "the answered mapping is kept");
    assert_eq!(scripts.len(), 1, "the search runs again");
}

// the box and the chips are only worth what they run: a request built without the mapping sends
// `"42"`, and a tab that took its own written request for a hand edit loses its bar.
#[test]
fn enter_in_the_search_box_runs_the_typed_request_and_keeps_the_bar() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "customer_id", "42");

    let search = results_at(&mut app, &ctx, "Search all fields");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(search));
    frame_of(|ui| app.show_results(ui), &ctx, typed("paid"));
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    frame_of(|ui| app.show_results(ui), &ctx, vec![enter]);

    let mut expected = IndexQuery::new(INDEX);
    expected.search = "paid".to_owned();
    let mut chip = Filter::new("customer_id", "integer");
    chip.value = "42".to_owned();
    expected.filters.push(chip);
    let (scripts, _) = sent_since(&sent);
    assert_eq!(scripts, [request(&expected)]);
    assert!(scripts[0].contains("\"customer_id\": 42"), "{}", scripts[0]);
    assert_eq!(app.tabs.active().editor.text, request(&expected));
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert_eq!(
        app.tabs.active().index(),
        Some(&expected),
        "the tab keeps its search"
    );
}

// a value the translator refuses must not reach the cluster: `customer_id = abc` would match
// nothing and the empty grid would say there are no such orders.
#[test]
fn a_chip_the_translator_refuses_says_so_and_sends_nothing() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "customer_id", "abc");

    click_in_results(&mut app, &ctx, "Apply");

    assert_eq!(sent_since(&sent).0, Vec::<String>::new(), "nothing runs");
    assert!(
        status_says(&mut app, "filter on customer_id: abc is not a number"),
        "the reason is in the status line"
    );
}

// the tab holds at most 1000 of the index's hits: ordering those on screen would hide the rest, so
// the header has to reach the request, and the next click has to turn it around.
#[test]
fn a_header_click_orders_the_search_on_the_server() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();

    let header = results_at(&mut app, &ctx, "total");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    let mut expected = IndexQuery::new(INDEX);
    expected.order = Some(("total".to_owned(), false));
    assert_eq!(sent_since(&sent).0, [request(&expected)]);
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);

    let header = results_at(&mut app, &ctx, &format!("{} total", icons::SORT_ASCENDING));
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    expected.order = Some(("total".to_owned(), true));
    assert_eq!(sent_since(&sent).0, [request(&expected)]);
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);

    let header = results_at(&mut app, &ctx, &format!("{} total", icons::SORT_DESCENDING));
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));
    let (scripts, _) = sent_since(&sent);
    assert_eq!(
        scripts,
        [request(&IndexQuery::new(INDEX))],
        "the third click drops the order"
    );
    assert!(!scripts[0].contains("\"sort\""), "{}", scripts[0]);
}

// a full-text field has no order the server can sort on: kept on the tab, that order would refuse
// every later Apply with a reason that names a click the user has forgotten.
#[test]
fn a_full_text_header_says_it_cannot_sort_and_keeps_no_order() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();

    let header = results_at(&mut app, &ctx, "name");
    frame_of(|ui| app.show_results(ui), &ctx, click_in(header));

    assert_eq!(sent_since(&sent).0, Vec::<String>::new(), "nothing runs");
    assert!(status_says(
        &mut app,
        "\"name\" is full text and cannot be sorted"
    ));
    assert_eq!(search_of(&mut app).order, None);
}

// the grid calls a date a `keyword` (it only sees JSON strings): a chip that took the grid's type
// would offer `contains` on a date, which the translator refuses.
#[test]
fn a_header_chip_takes_the_mapping_types_default_operator_and_the_keyboard() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();

    let header = results_at(&mut app, &ctx, "created");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(header));
    click_in_results(&mut app, &ctx, "Filter on column");

    let chips = search_of(&mut app).filters;
    assert_eq!(chips.len(), 1);
    assert_eq!(
        (chips[0].column.as_str(), chips[0].op),
        ("created", FilterOp::AtLeast)
    );
    assert_eq!(
        app.filter_focus,
        Some(0),
        "its value box takes the keyboard"
    );
    assert_eq!(
        sent_since(&sent).0,
        Vec::<String>::new(),
        "nothing runs yet"
    );
}

// `Exclude this value` has to keep the value out: a NotEquals that lands in `filter` asks for the
// very orders the user meant to hide.
#[test]
fn exclude_this_value_runs_the_cell_as_must_not() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "paid");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, "Exclude this value");

    let mut expected = IndexQuery::new(INDEX);
    expected
        .filters
        .push(Filter::on_value("status", "keyword", Some("paid"), true));
    assert_eq!(search_of(&mut app), expected);
    let (scripts, _) = sent_since(&sent);
    assert_eq!(scripts, [request(&expected)]);
    assert!(scripts[0].contains("must_not"), "{}", scripts[0]);
}

// a number cell reads `42` in the grid, which calls it a double: a chip typed by the grid would send
// `42.0` or `"42"`, and Filter on this value wired to Exclude would hide the very customer.
#[test]
fn filter_on_this_value_runs_the_cell_typed_by_the_mapping() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();

    let cell = results_at(&mut app, &ctx, "42");
    frame_of(|ui| app.show_results(ui), &ctx, right_click_in(cell));
    click_in_results(&mut app, &ctx, "Filter on this value");

    let mut expected = IndexQuery::new(INDEX);
    expected.filters.push(Filter::on_value(
        "customer_id",
        "integer",
        Some("42"),
        false,
    ));
    assert_eq!(search_of(&mut app), expected);
    let (scripts, _) = sent_since(&sent);
    assert_eq!(scripts, [request(&expected)]);
    assert!(
        scripts[0].contains("\"customer_id\": 42\n"),
        "{}",
        scripts[0]
    );
    assert!(!scripts[0].contains("must_not"), "{}", scripts[0]);
}

// `_id` is in no mapping: a chip that took the grid's `keyword` would default to contains, which
// the translator refuses for a field it has no type for, so the first column could never filter.
#[test]
fn a_chip_on_a_field_the_mapping_lacks_runs() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "_id", "1");

    click_in_results(&mut app, &ctx, "Apply");

    let mut expected = IndexQuery::new(INDEX);
    let mut chip = Filter::new("_id", "");
    chip.value = "1".to_owned();
    expected.filters.push(chip);
    assert_eq!(sent_since(&sent).0, [request(&expected)]);
}

// an index expanded in the tree already has its mapping: asking again lists it twice, and a tab
// that ignored the tree's listing would send `"42"` until its own answer came.
#[test]
fn an_index_the_tree_listed_is_typed_by_the_trees_mapping() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(PROFILE, true));
    answer_listing(&mut app, &sent, &events, INDEX);
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_panels(ui), &ctx, Vec::new());
    let caret = text_center(&ctx, |ui| app.show_panels(ui), icons::CARET_RIGHT);
    frame_of(|ui| app.show_panels(ui), &ctx, click_in(caret));
    let (_, fields) = sent_since(&sent);
    let [(request_id, _)] = fields.as_slice() else {
        panic!("the tree asks for the mapping: {fields:?}");
    };
    events
        .send(Event::EsListed {
            request_id: *request_id,
            index: Some(INDEX.to_owned()),
            items: mapping_items(),
        })
        .expect("the mapping answer");
    app.drain_events();

    open_index(&mut app);
    assert_eq!(sent_since(&sent).1, [], "the tree's mapping is used");
    rows_of(&mut app, &events, hits());
    finish_query(&mut app, &events);
    chip_typed(&mut app, &ctx, "customer_id", "42");
    click_in_results(&mut app, &ctx, "Apply");

    let (scripts, _) = sent_since(&sent);
    assert_eq!(scripts.len(), 1);
    assert!(
        scripts[0].contains("\"customer_id\": 42\n"),
        "{}",
        scripts[0]
    );
}

// a failed listing kept as pending is never asked again, and the tab sends grid types for good.
#[test]
fn a_failed_mapping_is_asked_again_on_the_next_open() {
    let (mut app, workers) = app_on_es_workers();
    let (sent, events, _cancel) = open_es(&mut app, &workers, es_profile(PROFILE, true));
    open_index(&mut app);
    let (_, fields) = sent_since(&sent);
    let [(request_id, _)] = fields.as_slice() else {
        panic!("one mapping asked for: {fields:?}");
    };
    events
        .send(Event::EsListFailed {
            request_id: *request_id,
            index: Some(INDEX.to_owned()),
            message: "boom".to_owned(),
        })
        .expect("the failure");
    app.drain_events();
    finish_query(&mut app, &events);

    open_index(&mut app);

    assert_eq!(sent_since(&sent).1.len(), 1, "the mapping is asked again");
}

// a reconnect may reach another cluster or a remapped index: a mapping kept across it types the
// chips by fields that are no longer there.
#[test]
fn a_reconnect_forgets_the_mapping() {
    let (mut app, sent, events) = on_index_tab();
    events
        .send(Event::Connected {
            server: "Elasticsearch 8.15.0".to_owned(),
        })
        .expect("the connected answer");
    app.drain_events();

    open_index(&mut app);

    assert_eq!(sent_since(&sent).1.len(), 1, "the mapping is asked again");
}

// Clear is the way back to every document: a Clear that kept the search text, or touched no chip
// of an index tab, runs the narrowed request again.
#[test]
fn clear_drops_the_chips_and_the_search_and_runs_the_bare_request() {
    let (mut app, sent, _events) = on_index_tab();
    let ctx = egui::Context::default();
    chip_typed(&mut app, &ctx, "customer_id", "42");
    if let Some(query) = app.tabs.active().index_mut() {
        query.search = "paid".to_owned();
    }

    click_in_results(&mut app, &ctx, "Clear");

    assert_eq!(search_of(&mut app), IndexQuery::new(INDEX));
    assert_eq!(sent_since(&sent).0, [request(&IndexQuery::new(INDEX))]);
}

/// The query ids of the `IndexDetails` commands sent since the last look.
fn details_asked(sent: &Receiver<EsCommand>) -> Vec<u64> {
    sent.try_iter()
        .filter_map(|command| match command {
            EsCommand::IndexDetails { query_id, index } if index == INDEX => Some(query_id),
            _ => None,
        })
        .collect()
}

/// The events of an answer to details asked under `query_id`: one set with one row, then the end.
fn details_answer(events: &Sender<Event>, query_id: u64) {
    let columns = typed_set(&[("property", "keyword")], &["Documents"]);
    for event in [
        Event::ResultStarted {
            query_id,
            set_index: 0,
            columns: columns.columns().to_vec(),
        },
        Event::Rows {
            query_id,
            set_index: 0,
            rows: columns,
        },
        Event::QueryDone {
            query_id,
            elapsed: Duration::ZERO,
            total_rows: 1,
        },
    ] {
        events.send(event).expect("the details answer");
    }
}

// Details asked again on every frame, no Details slot on an index tab, or the answer drawn into
// the tab's hits instead of its Details slot.
#[test]
fn index_details_are_asked_once_and_drawn_apart_from_the_hits() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();

    click_in_results(&mut app, &ctx, "Details");
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let asked = details_asked(&sent);
    let [query_id] = asked.as_slice() else {
        panic!("one ask for the details: {asked:?}");
    };

    details_answer(&events, *query_id);
    app.drain_events();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());

    text_center(&ctx, |ui| app.show_results(ui), "Documents");
    assert_eq!(app.tabs.active().sets.len(), 1, "the hits stay alone");
    assert!(details_asked(&sent).is_empty(), "and no second ask");
}

// A failure that sticks forever, or one asked again on every frame; a reconnect keeping details of
// a cluster that may be another one.
#[test]
fn failed_index_details_are_asked_again_by_a_click_and_forgotten_on_reconnect() {
    let (mut app, sent, events) = on_index_tab();
    let ctx = egui::Context::default();
    click_in_results(&mut app, &ctx, "Details");
    let [query_id] = details_asked(&sent)[..] else {
        panic!("one ask for the details");
    };

    events
        .send(Event::QueryFailed {
            query_id,
            message: "boom".to_owned(),
        })
        .expect("the failure");
    app.drain_events();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert!(
        details_asked(&sent).is_empty(),
        "a failure is not retried by itself"
    );

    click_in_results(&mut app, &ctx, "Details");
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let [query_id] = details_asked(&sent)[..] else {
        panic!("a click asks again");
    };
    details_answer(&events, query_id);
    app.drain_events();

    events
        .send(Event::Connected {
            server: "Elasticsearch 8.15.0".to_owned(),
        })
        .expect("the connected answer");
    app.drain_events();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    assert_eq!(
        details_asked(&sent).len(),
        1,
        "details of the old cluster are asked again"
    );
}

/// Clicks the grid cell that shows `wanted`, which is how a hit gets picked.
fn pick_hit(app: &mut App, wanted: &str) {
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), wanted);
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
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

/// An arrow key pressed while the pointer is over the grid.
fn arrow(key: egui::Key, over: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(over),
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

// a picked hit is read as a document, not as the cell that was clicked: every field of it on a
// line of its own, in the order the search answered them, and the nested `lines` array as a table
// of its items rather than the JSON of the cell.
#[test]
fn the_pane_shows_the_picked_hit_as_a_document() {
    let (mut app, _sent, _events) = on_index_tab();
    pick_hit(&mut app, "Klant 42");

    let shown = texts(|ui| app.show_results(ui));
    for wanted in [
        "created:",
        "customer_id:",
        "name:",
        "status:",
        "total:",
        "lines [2 items]",
        "sku",
        "qty",
        "\"BK-001\"",
        "\"Klant 42\"",
    ] {
        assert!(
            shown.iter().any(|text| text == wanted),
            "`{wanted}`: {shown:?}"
        );
    }
    assert!(
        !shown.iter().any(|text| text == NO_HIT),
        "the pane has a hit to show: {shown:?}"
    );
}

// the pane follows the hit the grid moves to: a pane that keeps the document it first read answers
// a question the user stopped asking.
#[test]
fn the_pane_follows_the_hit_the_arrow_key_moves_to() {
    let (mut app, _sent, _events) = on_index_tab();
    let ctx = egui::Context::default();
    frame_of(|ui| app.show_results(ui), &ctx, Vec::new());
    let at = text_center(&ctx, |ui| app.show_results(ui), "Klant 42");
    frame_of(|ui| app.show_results(ui), &ctx, press_and_release(at));
    frame_of(
        |ui| app.show_results(ui),
        &ctx,
        arrow(egui::Key::ArrowDown, at),
    );

    let shown = texts(|ui| app.show_results(ui));
    assert!(
        shown.iter().any(|text| text == "\"Klant 7\""),
        "the pane moved to the next hit: {shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text == "\"Klant 42\""),
        "and left the one it was on: {shown:?}"
    );
}

// `Copy as JSON` is the way out of the pane: the clipboard has to hold the whole `_source` of the
// picked hit, with its nested lines, not the text of the cell that was clicked.
#[test]
fn copy_as_json_puts_the_source_of_the_hit_on_the_clipboard() {
    let (mut app, _sent, _events) = on_index_tab();
    pick_hit(&mut app, "Klant 42");

    let mut harness = window(app);
    harness.run_steps(2);
    harness
        .get_by_label(&format!("{} {COPY_AS_JSON}", icons::COPY))
        .click();
    let mut copied = None;
    for _ in 0..4 {
        harness.step();
        copied = copied.or_else(|| {
            harness
                .output()
                .platform_output
                .commands
                .iter()
                .find_map(|command| match command {
                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                })
        });
    }
    assert_eq!(
        serde_json::from_str::<Value>(&copied.expect("a copy reaches the clipboard"))
            .expect("the copy is JSON"),
        json!({
            "created": "2026-01-02",
            "customer_id": 42,
            "name": "Klant 42",
            "status": "paid",
            "total": 9.5,
            "lines": [{"sku": "BK-001", "qty": 2}, {"sku": "LK-020", "qty": 1}],
        })
    );
}
