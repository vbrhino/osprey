//! Typing in the connections panel finds an object in its tree.

use egui_kittest::kittest::Queryable;

use super::*;

/// The tables the fixture's tree lists: `paa5` hits two of them and misses the third.
const TABLES: [(&str, &str); 3] = [
    ("dbo", "GBVPAA01"),
    ("dbo", "GBVPAA52"),
    ("dbo", "GBVPAA51"),
];

/// The next `Explore` the tree sent, stepping over the other commands a connection sends.
fn next_explore(sent: &Receiver<Command>) -> (u64, Node) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Explore { request_id, node } => Some((request_id, node)),
            _ => None,
        })
        .expect("the tree asks for a node")
}

/// Frames until the panels draw `wanted`: a branch opens on a tween, and the rows under it only
/// make room a few pixels a frame.
fn settle(app: &mut App, ctx: &egui::Context, wanted: &str) {
    for _ in 0..40 {
        let drawn = frame(app, ctx, Vec::new());
        if names(&drawn, wanted) {
            return;
        }
    }
    panic!("{wanted} never reaches the panels");
}

/// The window of these tests: an open, read-only SQL connection on `Sales` whose object tree lists
/// three tables under one closed schema, and a query tab on it whose grid answered.
fn window(cc: &mut eframe::CreationContext<'_>) -> App {
    let store = Store::open_in_memory().expect("in-memory store");
    let (mut app, workers) = app_on_workers(Some(store), None);
    theme::install(&cc.egui_ctx);

    let (sent, events) = connect(
        &mut app,
        &workers,
        stored_profile(Environment::Test, true),
        "Sales",
    );
    let (request_id, node) = next_explore(&sent);
    events
        .send(Event::Explored {
            request_id,
            node,
            items: vec![item("Sales")],
        })
        .expect("the databases");
    app.drain_events();

    // the database row starts closed: a click opens it and the tree asks what it holds
    settle(&mut app, &cc.egui_ctx, "Sales");
    let sales = text_center(&cc.egui_ctx, |ui| app.show_panels(ui), "Sales");
    frame(&mut app, &cc.egui_ctx, press_and_release(sales));
    let (request_id, node) = next_explore(&sent);
    assert!(
        matches!(node, Node::Contents { .. }),
        "the tree asks the database for its contents: {node:?}"
    );
    events
        .send(Event::Contents {
            request_id,
            database: "Sales".to_owned(),
            objects: TABLES
                .iter()
                .map(|(schema, name)| DbObject {
                    schema: (*schema).to_owned(),
                    name: (*name).to_owned(),
                    kind: ObjectKind::Table,
                    rows: None,
                })
                .collect(),
        })
        .expect("the contents");
    app.drain_events();
    settle(&mut app, &cc.egui_ctx, "dbo");

    let tab = app.tabs.active();
    tab.profile_id = Some(STORED_PROFILE);
    tab.sets.push(Arc::new(chunk(2, 3, "x")));
    app
}

/// That window in a harness of its own.
fn harness() -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_eframe(window)
}

/// The text the last frame painted.
fn drawn(harness: &egui_kittest::Harness<'_, App>) -> Vec<String> {
    text_of(&harness.output().shapes)
}

/// Types `text` one key at a time, then gives the tree the frames its reveal needs.
fn type_text(harness: &mut egui_kittest::Harness<'_, App>, text: &str) {
    for letter in text.chars() {
        harness.event(egui::Event::Text(letter.to_string()));
        harness.run_steps(1);
    }
    harness.run_steps(3);
}

/// Whether the speed search overlay is on the screen, counting hits or missing them.
fn searching(harness: &egui_kittest::Harness<'_, App>) -> bool {
    drawn(harness)
        .iter()
        .any(|text| text == "1 / 2" || text.starts_with("no match in loaded databases"))
}

// a click in the tree hands its keys to the speed search: typing `paa5` shows the overlay and lands
// the tree on the table it hits, in a schema the user never opened.
#[test]
fn typing_in_the_tree_after_a_click_finds_the_object() {
    let mut harness = harness();
    harness.run_steps(3);
    harness.get_by_label_contains("dbo").click();
    harness.run_steps(2);
    type_text(&mut harness, "paa5");
    let drawn = drawn(&harness);
    assert!(
        drawn.iter().any(|text| text == "1 / 2"),
        "the overlay counts the hits: {drawn:?}"
    );
    assert!(
        names(&drawn, "GBVPAA51"),
        "the tree lists the hit: {drawn:?}"
    );
}

// the editor owns the keys while it has the keyboard: the same letters typed there are SQL, and the
// tree behind them is not searched.
#[test]
fn typing_with_the_editor_focused_does_not_search_the_tree() {
    let mut harness = harness();
    harness.run_steps(3);
    harness.get_by_label_contains("dbo").click();
    harness.run_steps(2);
    harness.get_by_role(egui::Role::MultilineTextInput).click();
    harness.run_steps(2);
    type_text(&mut harness, "paa5");
    let text = harness.state_mut().tabs.active().editor.text.clone();
    assert!(
        text.contains("paa5"),
        "the editor took the letters as SQL: {text:?}"
    );
    assert!(!searching(&harness), "no overlay: {:?}", drawn(&harness));
}

// a click in the grid takes the panel's keys back: typing after it finds nothing in the tree.
#[test]
fn typing_after_a_click_in_the_grid_does_not_search_the_tree() {
    let mut harness = harness();
    harness.run_steps(3);
    harness.get_by_label_contains("dbo").click();
    harness.run_steps(2);
    harness
        .get_all_by_label("x")
        .next()
        .expect("a grid cell")
        .click();
    harness.run_steps(2);
    type_text(&mut harness, "paa5");
    assert!(!searching(&harness), "no overlay: {:?}", drawn(&harness));
}

// a box inside the panel keeps the panel tree-active and takes the typed text itself: a search that
// read the same keys edits the query twice and shows hits the box already hid.
#[test]
fn typing_in_a_box_of_the_panel_does_not_start_a_search() {
    let mut harness = harness();
    harness.run_steps(3);
    harness
        .get_all_by_role(egui::Role::TextInput)
        .next()
        .expect("the box that filters connections")
        .click();
    harness.run_steps(2);
    type_text(&mut harness, "paa5");
    assert_eq!(harness.state().tree_filter, "paa5", "the box took the text");
    assert!(!searching(&harness), "and the search stayed off");
}
