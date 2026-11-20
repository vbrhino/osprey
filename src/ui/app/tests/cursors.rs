//! The cursor over the parts of the window that take a click.

use egui_kittest::kittest::{NodeT, Queryable};

use super::redis::{answer_first_scan, open_redis, redis_profile};
use super::*;
use crate::ui::theme;

/// The table the object tree of the fixture holds: one schema, one table, so one row of the object
/// tree is enough to reach.
const TABLE: &str = "orders";

/// The next `Explore` the tree sent, stepping over the other commands a connection sends.
fn next_explore(sent: &Receiver<Command>) -> (u64, Node) {
    sent.try_iter()
        .find_map(|command| match command {
            Command::Explore { request_id, node } => Some((request_id, node)),
            _ => None,
        })
        .expect("the tree asks for a node")
}

/// Frames until the panels draw `wanted`: a branch opens on a tween and the scroll area only makes
/// room for the rows below it a few pixels a frame.
fn settle(app: &mut App, ctx: &egui::Context, wanted: &str) {
    for _ in 0..40 {
        let drawn = frame(app, ctx, Vec::new());
        if drawn
            .iter()
            .any(|text| text == wanted || name_of(text) == wanted)
        {
            return;
        }
    }
    panic!("{wanted} never reaches the panels");
}

/// The window of these tests: an open, read-only SQL connection on `Sales` whose object tree is
/// open to one table, and a query tab whose grid answered with two columns.
fn sql_window(cc: &mut eframe::CreationContext<'_>) -> App {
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
    assert!(
        matches!(node, Node::Databases),
        "the tree asks its databases"
    );
    events
        .send(Event::Explored {
            request_id,
            node: Node::Databases,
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
            objects: vec![DbObject {
                schema: "pay".to_owned(),
                name: TABLE.to_owned(),
                kind: ObjectKind::Table,
                rows: None,
            }],
        })
        .expect("the contents");
    app.drain_events();

    // the schema row starts closed too: a click lists the objects under it
    settle(&mut app, &cc.egui_ctx, "pay");
    let pay = text_center(&cc.egui_ctx, |ui| app.show_panels(ui), "pay");
    frame(&mut app, &cc.egui_ctx, press_and_release(pay));
    settle(&mut app, &cc.egui_ctx, TABLE);

    let tab = app.tabs.active();
    tab.profile_id = Some(STORED_PROFILE);
    tab.sets.push(Arc::new(chunk(2, 3, "x")));
    app
}

/// That window in a harness of its own.
fn sql_harness() -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_eframe(sql_window)
}

/// The window of the key tree: an open Redis connection whose scan brought one key.
fn redis_window(cc: &mut eframe::CreationContext<'_>) -> App {
    let store = Store::open_in_memory().expect("in-memory store");
    let (mut app, workers) = app_on_kv_worker_store(Some(store), None);
    theme::install(&cc.egui_ctx);
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "3"));
    answer_first_scan(&mut app, &sent, &events, "cache-hit-count", "string");
    app
}

/// That window in a harness of its own.
fn redis_harness() -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_eframe(redis_window)
}

/// The centre of the one node `harness` names `needle` with role `role`: the tree names its rows by
/// the text they show, and a row carries a kind glyph in front of it.
fn place(harness: &egui_kittest::Harness<App>, role: egui::Role, needle: &str) -> egui::Pos2 {
    harness
        .query_all_by_label_contains(needle)
        .find(|node| node.accesskit_node().role() == role)
        .unwrap_or_else(|| panic!("{needle} is a {role:?} on the screen"))
        .rect()
        .center()
}

/// The cursor `harness` reports with its pointer resting on `at`.
fn cursor_at(harness: &mut egui_kittest::Harness<App>, at: egui::Pos2) -> egui::CursorIcon {
    harness.hover_at(at);
    harness.run_steps(1);
    harness.output().platform_output.cursor_icon
}

// A row that opens a table, the header that opens a database and the pill that opens the health
// list all take a click: egui's arrow over them says nothing of it.
#[test]
fn the_tree_and_the_bar_hand_the_cursor_to_what_they_let_you_click() {
    let mut harness = sql_harness();
    harness.run_steps(3);

    let row = place(&harness, egui::Role::Label, TABLE);
    let database = harness
        .query_all_by_label_contains("Sales")
        .find(|node| node.accesskit_node().role() == egui::Role::DisclosureTriangle)
        .expect("the database row opens with an arrow")
        .rect();
    let pill = harness
        .get_by_label("Server health unknown")
        .rect()
        .center();
    for (what, at) in [
        ("the table row", row),
        // the arrow is what the header draws at the left of its row, and the whole row toggles it
        (
            "the arrow of its database",
            egui::pos2(database.min.x + 4.0, database.center().y),
        ),
        ("the health pill", pill),
    ] {
        assert_eq!(
            cursor_at(&mut harness, at),
            egui::CursorIcon::PointingHand,
            "{what} says it takes a click"
        );
    }
}

// a row that keeps egui's text-selection I-beam offers to select the name instead of opening it,
// which is what `.selectable(false)` on a clickable tree row is for.
#[test]
fn a_tree_row_never_offers_the_text_cursor() {
    let mut harness = sql_harness();
    harness.run_steps(3);
    let row = place(&harness, egui::Role::Label, TABLE);
    assert_ne!(
        cursor_at(&mut harness, row),
        egui::CursorIcon::Text,
        "the object row is not selectable text"
    );

    let mut harness = redis_harness();
    harness.run_steps(3);
    let key = place(&harness, egui::Role::Label, "cache-hit-count");
    assert_eq!(
        cursor_at(&mut harness, key),
        egui::CursorIcon::PointingHand,
        "a key of the Redis tree opens its value"
    );
}

// a header sorts its column while a cell only selects it: a hand over the cell would promise the
// click of a link, and an arrow over the header hides that the column can be sorted.
#[test]
fn the_grid_hands_its_header_and_keeps_the_arrow_on_its_cells() {
    let mut harness = sql_harness();
    harness.run_steps(3);

    let header = harness
        .get_by_role_and_label(egui::Role::Button, "c0")
        .rect();
    let cell = egui::pos2(header.center().x, header.max.y + 4.0);
    let edge = egui::pos2(header.max.x + 4.0, header.center().y);

    assert_eq!(
        cursor_at(&mut harness, header.center()),
        egui::CursorIcon::PointingHand,
        "the column header sorts"
    );
    assert_eq!(
        cursor_at(&mut harness, cell),
        egui::CursorIcon::Default,
        "a cell only selects"
    );
    assert_eq!(
        cursor_at(&mut harness, edge),
        egui::CursorIcon::ResizeColumn,
        "the edge between two headers resizes"
    );
}

// a lock that asked for the hand promises a click it never takes: it only says why this connection
// cannot write.
#[test]
fn a_decorative_glyph_keeps_the_arrow() {
    let mut harness = sql_harness();
    harness.run_steps(3);

    let locks: Vec<egui::Pos2> = harness
        .query_all_by_role_and_label(egui::Role::Label, "Read only")
        .map(|node| node.rect().center())
        .collect();
    assert_eq!(locks.len(), 2, "the tree and the bar each show the lock");
    for at in locks {
        assert_eq!(
            cursor_at(&mut harness, at),
            egui::CursorIcon::Default,
            "the lock takes no click"
        );
    }
}
