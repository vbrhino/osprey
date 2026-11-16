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

/// A window on the form of a saved profile that points at `environment` and writes as `read_only`
/// says.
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

/// The index of the text field drawn on the row of the label `label`: the form is a grid, so its
/// field is the input that starts right of the label and stands in its row. The label the form drew
/// is the last one, over whatever the panels behind the modal show.
fn field_index(harness: &egui_kittest::Harness<'_, App>, label: &str) -> usize {
    let row = harness
        .get_all_by_label(label)
        .last()
        .expect("the form draws its label")
        .rect();
    harness
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .position(|field| {
            let rect = field.rect();
            rect.min.x > row.min.x && (rect.center().y - row.center().y).abs() < row.height()
        })
        .expect("the form draws a field on the row of its label")
}

/// Types `text` into the field of the label `label`.
fn type_field(harness: &mut egui_kittest::Harness<'_, App>, label: &str, text: &str) {
    let index = field_index(harness, label);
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
// production, which is the mistake the card is about.
#[test]
fn pointing_a_new_profile_at_production_ticks_read_only_again() {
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
}

// a form that will not let the user untick read only again, or one that writes the tick back on
// Save, forces the safe choice on someone who has a reason not to take it.
#[test]
fn unticking_read_only_after_production_saves_the_profile_writable() {
    let mut harness = new_form();
    pick_environment(&mut harness, "local", "prod");
    harness.get_by_label(READ_ONLY_BOX).click();
    harness.run_steps(2);
    assert!(
        !ticked(&harness, READ_ONLY_BOX),
        "the box answers the click again"
    );

    type_field(&mut harness, "Name", "live");
    type_field(&mut harness, "Host", "prod.example.test");
    type_field(&mut harness, "User", "sa");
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
}

// a form that re-ticks the box of a profile the store already has takes a choice the user made
// there, on a profile that may well be the one they write to on purpose.
#[test]
fn pointing_a_saved_profile_at_production_leaves_its_read_only_choice_alone() {
    let mut harness = edit_form(5301, Environment::Test, false);
    assert!(
        !ticked(&harness, READ_ONLY_BOX),
        "the saved profile is writable, as the store has it"
    );

    pick_environment(&mut harness, "tst", "prod");
    assert!(
        !ticked(&harness, READ_ONLY_BOX),
        "moving it to prod leaves the choice the store holds"
    );
}
