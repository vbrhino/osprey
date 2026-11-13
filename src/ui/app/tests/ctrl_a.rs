use egui_kittest::kittest::Queryable;

use super::es::{es_profile, open_es};
use super::redis::{answer_first_scan, open_redis, redis_profile};
use super::*;
use crate::ui::password_prompt::PasswordPrompt;

type Window = egui_kittest::Harness<'static, App>;

/// `app` in a window, three frames in.
fn window(app: App) -> Window {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(crate::ui::theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// Ctrl+A the two ways a window delivers it: the key alone, and as winit sends it on the
/// owner's keyboard: the physical key of an AZERTY `A`, plus the control character as text.
fn ctrl_a(harness: &mut Window) {
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    run_without_close(harness, 2);
    let key = |pressed| egui::Event::Key {
        key: egui::Key::A,
        physical_key: Some(egui::Key::Q),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::COMMAND));
    harness.event(key(true));
    harness.event(egui::Event::Text("\u{1}".to_owned()));
    harness.event(key(false));
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    run_without_close(harness, 2);
}

/// Runs `steps` frames one by one; none may ask the window to close.
fn run_without_close(harness: &mut Window, steps: usize) {
    for _ in 0..steps {
        harness.step();
        let closing = harness.output().viewport_output.values().any(|viewport| {
            viewport
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Close))
        });
        assert!(!closing, "Ctrl+A asked the window to close");
    }
}

/// The window still draws its menu bar after the keys: the frames ran and the app did not unwind.
fn still_drawing(harness: &Window) {
    assert!(harness.query_by_label("File").is_some());
}

// Ctrl+A closed the app of the owner: with no widget focused it must do nothing at all.
#[test]
fn ctrl_a_with_nothing_focused_leaves_the_app_running() {
    let (app, _sent, _events) = app_on_test_channels();
    let mut harness = window(app);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A in the SQL editor selects its text: a panic in the editor's own key handling would
// close the window.
#[test]
fn ctrl_a_in_the_sql_editor_leaves_the_app_running() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs
        .active()
        .editor
        .set_text("SELECT 1\nFROM t".to_owned());
    let mut harness = window(app);
    harness.get_by_role(egui::Role::MultilineTextInput).click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A in the filter bar's value box of a table tab.
#[test]
fn ctrl_a_in_the_filter_bar_leaves_the_app_running() {
    let (mut app, _sent, _events) = app_on_test_channels();
    let mut table = crate::sql::table_query::TableQuery::new("reporting", "dbo", "orders");
    let mut filter = crate::sql::table_query::Filter::new("naam", "nvarchar");
    filter.value = "ada".to_owned();
    table.filters.push(filter);
    let tab = app.tabs.active();
    tab.profile_id = Some(STORED_PROFILE);
    tab.sets.push(Arc::new(chunk(3, 20, "value")));
    tab.source = crate::ui::tabs::TabSource::Table(table);
    let mut harness = window(app);
    harness
        .get_all_by_role(egui::Role::TextInput)
        .last()
        .expect("a value box")
        .click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A over a grid with a selected cell.
#[test]
fn ctrl_a_on_a_selected_grid_cell_leaves_the_app_running() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.tabs.active().sets.push(Arc::new(chunk(3, 20, "value")));
    let mut harness = window(app);
    harness
        .get_all_by_label("value")
        .next()
        .expect("a cell")
        .click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A over the index tree of an Elasticsearch connection, with a node focused.
#[test]
fn ctrl_a_in_the_index_tree_leaves_the_app_running() {
    let (mut app, workers) = app_on_es_workers();
    let (_sent, _events, _cancel) = open_es(&mut app, &workers, es_profile(31, true));
    let mut harness = window(app);
    harness.get_by_label("\u{e24a} (no folder)").click();
    harness.run_steps(2);
    harness.get_by_label("search").click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A over the key tree of a Redis connection, with a key focused.
#[test]
fn ctrl_a_in_the_key_tree_leaves_the_app_running() {
    let (mut app, workers) = app_on_kv_workers();
    let (sent, events, _cancel) = open_redis(&mut app, &workers, redis_profile(7, true, "0"));
    answer_first_scan(&mut app, &sent, &events, "config", "hash");
    let mut harness = window(app);
    harness.get_by_label("config").click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
}

// Ctrl+A in the password prompt's field.
#[test]
fn ctrl_a_in_the_password_prompt_leaves_the_app_running() {
    let (mut app, _sent, _events) = app_on_test_channels();
    app.password_prompt = Some(PasswordPrompt::new(
        stored_profile(Environment::Test, false),
        "",
        None,
    ));
    let mut harness = window(app);
    harness.get_by_role(egui::Role::PasswordInput).click();
    harness.run_steps(2);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
    assert!(harness.state().password_prompt.is_some());
}

// Ctrl+A in a field of the profile form.
#[test]
fn ctrl_a_in_the_profile_form_leaves_the_app_running() {
    let (mut app, _workers) = app_on_test_workers();
    app.profile_form = Some(crate::ui::profiles::ProfileForm::new(profile(
        None,
        "",
        "new",
        Environment::Test,
        false,
    )));
    let mut harness = window(app);
    harness.get_by_role(egui::Role::PasswordInput).click();
    harness.run_steps(2);
    ctrl_a(&mut harness);
    still_drawing(&harness);
    assert!(harness.state().profile_form.is_some());
}

// egui's default Ctrl+Q quit shortcut closed the app when a QWERTY keymap turned the owner's
// AZERTY Ctrl+A into Q: no chord may quit, and the app keeps drawing.
#[test]
fn command_q_does_not_quit_the_app() {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .build_eframe(|cc| {
            let store = Store::open_in_memory().expect("in-memory store");
            App::with_env(&cc.egui_ctx, store, Keychain::default())
        });
    harness.run_steps(3);
    assert!(
        harness
            .ctx
            .options(|options| options.quit_shortcuts.is_empty()),
        "the app leaves a quit shortcut on"
    );
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Q);
    run_without_close(&mut harness, 2);
    still_drawing(&harness);
}
