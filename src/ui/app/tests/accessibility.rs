use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::sql::table_query::{Filter, TableQuery};
use crate::ui::tabs::TabSource;

/// The name every icon-only button of the window has to carry: spelled out here, because the
/// names are what a screen reader says and what a test clicks.
const NAMED: [&str; 8] = [
    "Settings",
    "Close tab",
    "New tab",
    "Remove filter",
    "Close result",
    "Pin result",
    "Favorite",
    "Remove favorite",
];

/// Whether `label` is nothing but Phosphor glyphs: what a screen reader reads out of a button
/// nobody named.
fn only_glyphs(label: &str) -> bool {
    !label.is_empty()
        && label
            .chars()
            .all(|glyph| ('\u{e000}'..='\u{f8ff}').contains(&glyph))
}

/// The labels of every button of `root` and its descendants.
fn button_labels(root: egui_kittest::Node<'_>) -> Vec<String> {
    root.children_recursive()
        .filter(|node| node.accesskit_node().role() == egui::Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

/// What every button and label of `root` and its descendants is named: a button's label, a label's
/// value. The text runs inside a label repeat its glyph and are no name of their own.
fn all_labels(root: egui_kittest::Node<'_>) -> Vec<String> {
    root.children_recursive()
        .filter_map(|node| match node.accesskit_node().role() {
            egui::Role::Button => node.accesskit_node().label(),
            egui::Role::Label => node.accesskit_node().value(),
            _ => None,
        })
        .collect()
}

/// A worker handle whose thread is not there: the connection of the fixture has a thread it never
/// asks anything of.
fn dead_handle() -> WorkerHandle {
    let (commands, sent) = mpsc::channel();
    let (events, received) = mpsc::channel();
    drop((sent, events));
    WorkerHandle {
        commands,
        events: received,
        cancel: Arc::new(AtomicBool::new(false)),
        allowance: Arc::new(AtomicU64::new(u64::MAX)),
    }
}

/// The app of the harness: an in-memory store, the fake keychain, and a window holding every part
/// that carries an icon-only button — the bar of an open connection, a tab with a result set and a
/// pinned set, a filter chip on the table it browses, and two rows in the query log of that
/// connection, one starred and one not.
fn app_with_every_button(cc: &mut eframe::CreationContext<'_>) -> App {
    let store = Store::open_in_memory().expect("in-memory store");
    seed_stored_profile(&store);
    store
        .save_profile(&profile(Some(2), "", "idle", Environment::Test, false))
        .expect("a profile without a connection");
    let key = test_key("reporting");
    store
        .record_query(&key, "SELECT 1", now_ms())
        .expect("a logged query");
    store
        .record_query(&key, "SELECT 2", now_ms())
        .expect("a second logged query");
    let starred = store
        .history(&key, "", HISTORY_LIMIT)
        .expect("the log of the connection")
        .into_iter()
        .find(|entry| entry.sql == "SELECT 1")
        .expect("the row that gets starred")
        .id;
    store
        .set_history_favorite(starred, true)
        .expect("the row is starred");

    let mut app = App::with_env(&cc.egui_ctx, store, fake_keychain());
    let mut link = new_link(dead_handle(), stored_profile(Environment::Test, true));
    link.session.server = Some(SERVER.to_owned());
    link.session.context = Some(key);
    app.links.push(link);

    let mut table = TableQuery::new("reporting", "dbo", "orders");
    let mut filter = Filter::new("naam", "nvarchar");
    filter.value = "ada".to_owned();
    table.filters.push(filter);
    let sql = table.sql().expect("a finished filter has SQL");
    let tab = app.tabs.active();
    tab.profile_id = Some(STORED_PROFILE);
    tab.sets.push(Arc::new(chunk(2, 3, "x")));
    tab.editor.set_text(sql);
    tab.source = TabSource::Table(table);
    app.tabs.pin(0);
    app
}

/// That app in a window the whole layout fits in; kittest's own check also asks the filter chip's
/// operator combo and value box for a name, which are no buttons and no part of this card.
fn harness() -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_eframe(app_with_every_button)
}

// An icon-only button nobody named is read out as its glyph and is not found by its name, and one
// the fixture stopped drawing is a button no test looks at: the walk has to find every name and no
// label of private-use characters.
#[test]
fn every_icon_button_of_the_window_carries_its_name() {
    let mut harness = harness();
    harness.run_steps(3);

    let labels = button_labels(harness.root());
    for name in NAMED {
        assert!(
            labels.iter().any(|label| label == name),
            "{name} is a named button: {labels:?}"
        );
    }
    let unnamed: Vec<&str> = labels
        .iter()
        .filter(|label| only_glyphs(label))
        .map(String::as_str)
        .collect();
    assert!(
        unnamed.is_empty(),
        "buttons named only by their glyph: {unnamed:?}"
    );
}

// A gear that answers only to its glyph stays out of reach of a screen reader and of a test: the
// name is in the tree of an open connection, and the click on it brings the window it opens.
#[test]
fn the_settings_gear_is_found_by_its_name_and_opens_the_window() {
    let mut harness = harness();
    harness.run_steps(3);

    harness.get_by_label("Settings").click();
    harness.run_steps(3);

    assert!(
        harness
            .root()
            .children_recursive()
            .any(|node| node.accesskit_node().role() == egui::Role::Window
                && node.accesskit_node().label().as_deref() == Some("Settings")),
        "the settings window is on the screen"
    );
}

// A lock or a plug named by its glyph alone is read out as a private-use character: the tree of an
// open, read-only profile has to name them by meaning, and no node of any role may be glyph-only.
#[test]
fn the_profile_tree_names_its_lock_and_plugs_by_meaning() {
    let mut harness = harness();
    harness.run_steps(3);

    let labels = all_labels(harness.root());
    for name in ["Read only", "Connected", "Not connected", "Filter"] {
        assert!(
            labels.iter().any(|label| label == name),
            "{name} is a named node: {labels:?}"
        );
    }
    let unnamed: Vec<&str> = labels
        .iter()
        .filter(|label| only_glyphs(label))
        .map(String::as_str)
        .collect();
    assert!(
        unnamed.is_empty(),
        "nodes named only by a glyph: {unnamed:?}"
    );
}
