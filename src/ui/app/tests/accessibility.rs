use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::sql::table_query::{Filter, TableQuery};
use crate::store::history::HistoryEntry;

/// Whether `label` is nothing but Phosphor glyphs: what a screen reader reads out of a button
/// nobody named.
fn only_glyphs(label: &str) -> bool {
    !label.is_empty()
        && label
            .chars()
            .all(|glyph| ('\u{e000}'..='\u{f8ff}').contains(&glyph))
}

/// The labels of the buttons of `root` and its descendants that carry glyphs alone.
fn glyph_named_buttons(root: egui_kittest::Node<'_>) -> Vec<String> {
    root.children_recursive()
        .filter_map(|node| {
            let info = node.accesskit_node();
            (info.role() == egui::Role::Button)
                .then(|| info.label().filter(|label| only_glyphs(label)))
                .flatten()
        })
        .collect()
}

/// The app of the harness: an in-memory store and the fake keychain, and a window holding every
/// part that carries an icon-only button — a tab with a result set and a pinned set, a filter chip
/// on the table it browses, and a starred row in the query log.
fn app_with_every_button(cc: &mut eframe::CreationContext<'_>) -> App {
    let store = Store::open_in_memory().expect("in-memory store");
    let mut app = App::with_env(&cc.egui_ctx, store, fake_keychain());
    let mut table = TableQuery::new("reporting", "dbo", "orders");
    let mut filter = Filter::new("naam", "nvarchar");
    filter.value = "ada".to_owned();
    table.filters.push(filter);
    let sql = table.sql().expect("a finished filter has SQL");
    let tab = app.tabs.active();
    tab.sets.push(chunk(2, 3, "x"));
    tab.editor.set_text(sql);
    tab.table = Some(table);
    app.tabs.pin(0);
    app.history.set_entries(vec![HistoryEntry {
        id: 1,
        sql: "SELECT 1".to_owned(),
        last_run: 0,
        run_count: 1,
        favorite: true,
    }]);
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

// an icon-only button nobody named is read out as its glyph and is not found by its name: no
// button of the window may carry a label of private-use characters alone.
#[test]
fn no_button_of_the_window_is_named_only_by_its_glyph() {
    let mut harness = harness();
    harness.run_steps(3);

    let unnamed = glyph_named_buttons(harness.root());
    assert!(
        unnamed.is_empty(),
        "buttons named only by their glyph: {unnamed:?}"
    );
}

// a gear that answers only to its glyph stays out of reach of a screen reader and of a test: the
// name is in the tree, and the click on it brings the window it opens.
#[test]
fn the_settings_gear_is_found_by_its_name_and_opens_the_window() {
    let mut harness = harness();
    harness.run_steps(3);

    harness.get_by_label(SETTINGS_NAME).click();
    harness.run_steps(3);

    assert!(harness.state().settings_open, "the click opened settings");
    assert!(
        harness
            .root()
            .children_recursive()
            .any(|node| node.accesskit_node().label().as_deref() == Some("New")),
        "the settings window is on the screen"
    );
}
