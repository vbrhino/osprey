use egui_kittest::kittest::{NodeT, Queryable};

use super::*;

/// The box that keeps a connection from writing.
const READ_ONLY_BOX: &str = "Read only";

/// A window on an app whose tree opened the form of a new profile.
fn new_form() -> egui_kittest::Harness<'static, App> {
    let (mut app, _workers) = app_on_test_workers();
    app.apply_tree_action(TreeAction::New {
        folder: String::new(),
    });
    form_window(app)
}

/// A window on the form of a saved profile that points at `environment` and writes as it is told.
fn edit_form(
    id: i64,
    environment: Environment,
    read_only: bool,
) -> egui_kittest::Harness<'static, App> {
    let (mut app, _workers) = app_on_test_workers();
    save_profile(
        &mut app,
        &profile(Some(id), "", "live", environment, read_only),
    );
    app.apply_tree_action(TreeAction::Edit(id));
    form_window(app)
}

/// The app behind a window that draws its open form.
fn form_window(app: App) -> egui_kittest::Harness<'static, App> {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// Whether the box labelled `label` is ticked.
fn ticked(harness: &egui_kittest::Harness<'_, App>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// Opens the Environment selector, whose button reads `from`, and picks the entry `to`.
fn pick_environment(harness: &mut egui_kittest::Harness<'_, App>, from: &str, to: &str) {
    harness
        .get_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox && node.value().as_deref() == Some(from)
        })
        .click();
    harness.run_steps(2);
    harness.get_by_label(to).click();
    harness.run_steps(2);
}

/// Types `text` into the `index`th text field of the window: the form's own fields follow the two
/// filter boxes the panels behind it hold.
fn type_field(harness: &mut egui_kittest::Harness<'_, App>, index: usize, text: &str) {
    harness
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(index)
        .expect("the field")
        .focus();
    harness.run_steps(1);
    harness
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(index)
        .expect("the field")
        .type_text(text);
    harness.run_steps(2);
}

// a new profile pointed at a live server and left writable runs its first accidental UPDATE against
// production; a form that re-ticks the box of a saved profile takes a choice the user made there.
#[test]
fn a_new_profile_switched_to_production_is_read_only_again_and_a_saved_one_keeps_its_choice() {
    let mut harness = new_form();
    assert!(
        ticked(&harness, READ_ONLY_BOX),
        "a new profile starts on the safe side"
    );

    harness.get_by_label(READ_ONLY_BOX).click();
    harness.run_steps(2);
    assert!(
        !ticked(&harness, READ_ONLY_BOX),
        "the box answers the click"
    );

    pick_environment(&mut harness, "local", "prod");
    assert!(
        ticked(&harness, READ_ONLY_BOX),
        "pointing a new profile at prod ticks it again"
    );

    // the user's own no stands: the profile is saved writable
    harness.get_by_label(READ_ONLY_BOX).click();
    harness.run_steps(2);
    type_field(&mut harness, 2, "live");
    type_field(&mut harness, 4, "prod.example.test");
    type_field(&mut harness, 6, "sa");
    harness.get_by_label("Save").click();
    harness.run_steps(2);

    let saved = harness
        .state()
        .profiles
        .iter()
        .find(|profile| profile.name == "live")
        .expect("the form saved the profile");
    assert_eq!(saved.environment, Environment::Production);
    assert!(
        !saved.cfg.read_only,
        "the box unticked after prod is saved unticked"
    );

    let harness = edit_form(5301, Environment::Production, false);
    assert!(
        !ticked(&harness, READ_ONLY_BOX),
        "editing a writable prod profile leaves it writable"
    );
}
