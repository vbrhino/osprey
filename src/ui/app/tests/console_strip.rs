//! The one line a generated tab spends on the command it runs (Y-37).

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

use super::es::{es_profile, open_es};
use super::redis::{answer_first_scan, open_redis, redis_profile};
use super::*;
use crate::sql::table_query::TableQuery;
use crate::ui::console_strip::CONSOLE;

/// The connection a generated tab of this file opens on.
const PROFILE: i64 = 41;

/// The key the Redis tab shows.
const KEY: &str = "shop:customer:1";

/// The index the Elasticsearch tab searches.
const INDEX: &str = "orders";

/// How far below the strip the results area may start and still be called directly below it: the
/// row of result tabs and its separator, and nothing else.
const BELOW_THE_STRIP: f32 = 80.0;

/// How much higher the grid sits with the console folded than unfolded: the height of the buffer.
const THE_BUFFERS_HEIGHT: f32 = 100.0;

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

/// Whether the window of `harness` draws the multiline query editor.
fn editor_open(harness: &egui_kittest::Harness<'_, App>) -> bool {
    harness.query_by_role(Role::MultilineTextInput).is_some()
}

/// What the query editor of `harness` holds: the rows of its text box joined, so a wrapped line
/// still reads as one.
fn editor_value(harness: &egui_kittest::Harness<'_, App>) -> String {
    harness
        .get_by_role(Role::MultilineTextInput)
        .children()
        .filter_map(|row| {
            let row = row.accesskit_node();
            (row.role() == Role::TextRun).then(|| row.value()).flatten()
        })
        .collect()
}

/// The command the strip of `harness` names: the value of the node drawn on the strip's own row,
/// left of its `console` button. The query log shows the same command elsewhere in the window, so
/// the row is what tells the strip's copy from the log's.
fn strip_line(harness: &egui_kittest::Harness<'_, App>) -> String {
    let strip = harness.get_by_label(CONSOLE).rect();
    harness
        .root()
        .children_recursive()
        .filter_map(|node| {
            let node = node.accesskit_node();
            let box_ = node.bounding_box()?;
            let (top, bottom, right) = (
                f64::from(strip.top()),
                f64::from(strip.bottom()),
                f64::from(strip.right()),
            );
            (top < box_.y1 && box_.y0 < bottom && box_.x1 < right)
                .then(|| node.value())
                .flatten()
        })
        .max_by_key(|value| value.chars().count())
        .unwrap_or_else(|| panic!("the strip names its command"))
}

/// An app connected to a fake Redis thread, on the key tab of [`KEY`].
fn on_key_tab() -> App {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) =
        open_redis(&mut app, &workers, redis_profile(PROFILE, false, "0"));
    answer_first_scan(&mut app, &sent, &events, KEY, "hash");
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Keys(KeyTreeAction::Open(KEY.to_owned())),
    });
    app
}

/// The same, with a result set of two columns in its tab, so the grid is on the screen.
fn on_key_tab_with_rows() -> App {
    let mut app = on_key_tab();
    app.tabs.active().sets.push(Arc::new(chunk(2, 3, "x")));
    app
}

/// An app connected to a fake Elasticsearch thread, on the index tab of [`INDEX`].
fn on_index_tab() -> App {
    let (mut app, workers) = app_on_es_workers();
    let (_sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(PROFILE, false));
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Indices(IndexTreeAction::Open(INDEX.to_owned())),
    });
    app
}

// a generated tab that keeps its multiline editor, or a strip that leaves the editor's height empty
// under it, takes the window from the value the user opened the tab to read.
#[test]
fn a_key_tab_draws_one_strip_and_no_editor() {
    let mut harness = window(on_key_tab_with_rows());
    harness.run_steps(2);

    assert_eq!(
        strip_line(&harness),
        "HSCAN shop:customer:1 0 COUNT 1000"
    );
    assert!(
        harness.query_by_label(CONSOLE).is_some(),
        "the strip is one button named {CONSOLE}"
    );
    assert!(!editor_open(&harness), "no editor above the grid");

    let strip = harness.get_by_label(CONSOLE).rect();
    let grid = harness.get_by_label("c0").rect();
    let gap = grid.top() - strip.bottom();
    assert!(
        (0.0..BELOW_THE_STRIP).contains(&gap),
        "the grid starts {gap} below the strip, whose bottom is at {}",
        strip.bottom()
    );

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(3);
    let moved = harness.get_by_label("c0").rect().top() - grid.top();
    assert!(
        moved > THE_BUFFERS_HEIGHT,
        "the fold hands the buffer's height to the grid: {moved}"
    );
}

// a strip that is only a label leaves no way back to the buffer, and an unfolded tab that shows
// only the first line of its request hides the body the hits were asked for.
#[test]
fn clicking_the_strip_unfolds_the_full_request() {
    let mut harness = window(on_index_tab());
    harness.run_steps(2);
    assert!(
        !strip_line(&harness).contains("match_all"),
        "the strip shows the request line only"
    );

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(3);

    assert!(editor_open(&harness), "the buffer is on the screen");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "the strip is gone while the buffer is open"
    );
    let shown = editor_value(&harness);
    assert!(
        shown.contains("GET /orders/_search") && shown.contains("match_all"),
        "the buffer shows the whole request: {shown}"
    );
}

// an index tab shows the request it runs, not its body: the request line is what says which index
// and which verb the hits came from, and it has to be named, not only painted.
#[test]
fn an_index_tab_names_its_request_and_keeps_its_search_bar() {
    let mut harness = window(on_index_tab());
    harness.run_steps(2);

    assert_eq!(strip_line(&harness), "GET /orders/_search");
    assert!(
        harness.query_by_label("Apply").is_some(),
        "the filter bar stays below the strip"
    );
    assert!(
        harness
            .root()
            .children_recursive()
            .any(|node| node.accesskit_node().placeholder() == Some("Search all fields")),
        "the search box stays below the strip"
    );
}

// a filter chip writes the request again: a tab that folds only until its first run shows its
// console again, and a tab whose search turned it into a console loses its filters.
#[test]
fn a_regenerated_request_keeps_the_index_tab_folded() {
    let mut harness = window(on_index_tab());
    harness.run_steps(2);

    harness.state_mut().run_index_query();
    harness.run_steps(3);

    assert_eq!(strip_line(&harness), "GET /orders/_search");
    assert!(
        harness.state_mut().tabs.active().index().is_some(),
        "the tab still stands for its index search"
    );
    assert!(!editor_open(&harness), "and it is still folded");
}

// a fold that reaches every tab takes the buffer from the SQL user, who writes their own text.
#[test]
fn a_table_tab_and_a_free_tab_keep_their_editor() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs
        .open_table(APP_PROFILE, TableQuery::new("reporting", "dbo", "orders"));
    let mut harness = window(app);
    harness.run_steps(2);

    assert!(editor_open(&harness), "a table tab keeps its buffer");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "a table tab folds"
    );

    harness.state_mut().tabs.add();
    harness.run_steps(2);
    assert!(editor_open(&harness), "a free tab keeps its buffer");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "a free tab folds"
    );
}

// a tab whose console was typed over folds itself back over what the user wrote, hiding it.
#[test]
fn typing_in_an_unfolded_index_tab_leaves_its_editor_open() {
    let mut harness = window(on_index_tab());
    harness.run_steps(2);

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(2);
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run_steps(2);
    harness.get_by_role(Role::MultilineTextInput).type_text("x");
    harness.run_steps(3);

    assert!(
        harness.state_mut().tabs.active().index().is_none(),
        "the tab is a free console tab now"
    );
    assert!(editor_open(&harness), "and its buffer stays open");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "a free tab never folds"
    );
}

// a key tab has no request it could build again, so a typed key tab is the one place a fold could
// swallow what the user wrote, and the one place a click on the key could overwrite it.
#[test]
fn typing_in_an_unfolded_key_tab_leaves_its_editor_open() {
    let mut harness = window(on_key_tab());
    harness.run_steps(2);

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(2);
    harness.get_by_role(Role::MultilineTextInput).click();
    harness.run_steps(2);
    harness.get_by_role(Role::MultilineTextInput).type_text("x");
    harness.run_steps(3);

    assert!(
        harness.state_mut().tabs.active().key().is_none(),
        "the tab no longer stands for the key it was opened on"
    );
    assert!(editor_open(&harness), "and its buffer stays open");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "a free tab never folds"
    );
}

// a fold kept for the window instead of for the tab unfolds every generated tab at once, or folds
// one back when another was opened.
#[test]
fn every_generated_tab_folds_on_its_own() {
    let mut harness = window(on_key_tab());
    harness.run_steps(2);
    assert!(
        harness.query_by_label(CONSOLE).is_some(),
        "the key tab opens folded"
    );

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(2);
    assert!(editor_open(&harness), "the key tab is unfolded");

    harness.state_mut().apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Keys(KeyTreeAction::Open("shop:config".to_owned())),
    });
    harness.run_steps(2);
    assert_eq!(strip_line(&harness), "TYPE shop:config");
    assert!(!editor_open(&harness), "the key tab opened last is folded");

    harness.state_mut().tabs.select(0);
    harness.run_steps(2);
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "the first tab is still unfolded"
    );
    assert!(editor_open(&harness), "with its buffer on the screen");
}

// a command longer than the strip pushes `console` out of the window and hides the end of the key,
// which is the part that tells two keys apart.
#[test]
fn a_long_command_is_cut_in_the_middle_of_the_strip() {
    let key = format!("shop:customer:{}:z", "a".repeat(200));
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) =
        open_redis(&mut app, &workers, redis_profile(PROFILE, false, "0"));
    answer_first_scan(&mut app, &sent, &events, &key, "hash");
    app.apply_tree_action(TreeAction::Tree {
        profile_id: PROFILE,
        ask: TreeAsk::Keys(KeyTreeAction::Open(key.clone())),
    });
    let mut harness = window(app);
    harness.run_steps(2);

    let command = format!("HSCAN {key} 0 COUNT 1000");
    let shown = strip_line(&harness);
    let tail: String = command.chars().skip(command.chars().count() - 8).collect();
    assert!(shown.starts_with("HSCAN "), "{shown} is not the command");
    assert!(shown.contains('…'), "{shown} is not cut in the middle");
    assert!(!shown.ends_with('…'), "{shown} is cut at the end");
    assert!(shown.ends_with(&tail), "{shown} loses the end of {command}");
    assert!(
        shown.chars().count() < command.chars().count(),
        "{shown} is not shorter than {command}"
    );
}
