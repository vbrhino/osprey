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

/// What the console area of `app` draws: the strip of a generated tab, or its editor.
fn console(app: &mut App) -> Vec<String> {
    texts(|ui| {
        let _ = app.show_console(ui);
    })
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

// a generated tab that keeps its multiline editor takes a third of the window from the value the
// user opened the tab to read.
#[test]
fn a_key_tab_draws_one_strip_and_no_editor() {
    let mut app = on_key_tab();
    assert_eq!(
        console(&mut app)
            .iter()
            .filter(|shown| shown.starts_with("HGETALL "))
            .collect::<Vec<_>>()
            .as_slice(),
        ["HGETALL shop:customer:1"],
        "the command that ran stands on the strip"
    );

    let mut harness = window(app);
    harness.run_steps(2);
    assert!(
        harness.query_by_label(CONSOLE).is_some(),
        "the strip is one button named {CONSOLE}"
    );
    assert!(!editor_open(&harness), "no editor above the grid");
}

// a strip that is only a label leaves no way back to the buffer: the command cannot be corrected.
#[test]
fn clicking_the_strip_unfolds_the_editor() {
    let mut harness = window(on_key_tab());
    harness.run_steps(2);

    harness.get_by_label(CONSOLE).click();
    harness.run_steps(3);

    assert!(editor_open(&harness), "the buffer is on the screen");
    assert!(
        harness.query_by_label(CONSOLE).is_none(),
        "the strip is gone while the buffer is open"
    );
    assert_eq!(
        harness.state_mut().tabs.active().editor.text,
        "HGETALL shop:customer:1",
        "the unfolded buffer holds the command"
    );
}

// an index tab shows the request it runs, not its body: the request line is what says which index
// and which verb the hits came from, and it has to be readable, not only painted.
#[test]
fn an_index_tab_names_its_request_and_keeps_its_search_bar() {
    let mut harness = window(on_index_tab());
    harness.run_steps(2);

    let values: Vec<String> = harness
        .root()
        .children_recursive()
        .filter_map(|node| node.accesskit_node().value())
        .collect();
    assert!(
        values.iter().any(|value| value == "GET /orders/_search"),
        "the request line is named, its body is not: {values:?}"
    );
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

    let command = format!("HGETALL {key}");
    let tail: String = command.chars().skip(command.chars().count() - 8).collect();
    let shown = console(&mut app)
        .into_iter()
        .find(|text| text.starts_with("HGETALL "))
        .expect("the strip draws the command");
    assert!(shown.contains('…'), "{shown} is not cut in the middle");
    assert!(
        shown.starts_with("HGETALL shop:cust"),
        "{shown} is cut at the start"
    );
    assert!(shown.ends_with(&tail), "{shown} loses the end of {command}");
    assert!(
        shown.chars().count() < command.chars().count(),
        "{shown} is not shorter than {command}"
    );
}
