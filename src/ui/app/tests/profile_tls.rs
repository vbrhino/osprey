use egui_kittest::kittest::{NodeT, Queryable};

use super::*;

/// The TLS box of a SQL Server profile.
const SQL_TLS: &str = "Encrypt connection (TLS)";

/// The box that trusts any certificate.
const TRUST: &str = "Trust server certificate";

/// A window on an app that already ran `action`, its form open.
fn after(action: TreeAction) -> egui_kittest::Harness<'static, App> {
    let (mut app, _workers) = app_on_test_workers();
    app.apply_tree_action(action);
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness
}

/// A window on the form of a new profile, as the tree's New opens it.
fn new_form() -> egui_kittest::Harness<'static, App> {
    after(TreeAction::New {
        folder: String::new(),
    })
}

/// Picks `kind` in the Kind selector, which shows SQL Server on a new profile. A tree row names its
/// kind the same way, so the query has to say it wants the selector.
fn pick(harness: &mut egui_kittest::Harness<'_, App>, kind: &str) {
    harness
        .get_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().as_deref() == Some("SQL Server")
        })
        .click();
    harness.run_steps(2);
    harness.get_by_label(kind).click();
    harness.run_steps(2);
}

/// Types `host` into the Host field: the fifth text field of the window, which also holds search
/// fields behind the form.
fn type_host(harness: &mut egui_kittest::Harness<'_, App>, host: &str) {
    let field = harness
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(4)
        .expect("the host field");
    field.focus();
    harness.run_steps(1);
    harness
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(4)
        .expect("the host field")
        .type_text(host);
    harness.run_steps(2);
}

/// Whether the box labelled `label` is ticked.
fn ticked(harness: &egui_kittest::Harness<'_, App>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

// A SQL Server default that follows a Redis profile, or a TLS box that vanishes on Redis, sends a
// plain server a TLS handshake that cannot be switched off.
#[test]
fn a_new_redis_profile_shows_tls_off_and_no_trust_box() {
    let mut harness = new_form();
    pick(&mut harness, "Redis");

    assert!(!ticked(&harness, "TLS"));
    assert!(harness.query_by_label(TRUST).is_none());
}

// An https address left plain, or an http one left encrypted, fails on the first connect.
#[test]
fn a_new_elasticsearch_profile_follows_the_scheme_of_its_host() {
    let mut harness = new_form();
    pick(&mut harness, "Elasticsearch");
    type_host(&mut harness, "https://x.example.test");
    assert!(ticked(&harness, "TLS"));

    let mut harness = new_form();
    pick(&mut harness, "Elasticsearch");
    type_host(&mut harness, "http://x.example.test");
    assert!(!ticked(&harness, "TLS"));
}

// The SQL Server default stays on, under the label that says what the box is.
#[test]
fn a_new_sql_profile_shows_encrypt_connection_checked() {
    let harness = new_form();

    assert!(ticked(&harness, SQL_TLS));
}

// The new-profile default must not rewrite a stored choice when the form opens.
#[test]
fn a_saved_redis_profile_with_tls_keeps_it_checked() {
    let (mut app, _workers) = app_on_test_workers();
    let mut profile = new_redis();
    profile.cfg.encrypt = true;
    save_profile(&mut app, &profile);
    app.apply_tree_action(TreeAction::Edit(7));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);

    assert!(ticked(&harness, "TLS"));
}

// A copy that drops the source's TLS connects differently from the profile it was copied from.
#[test]
fn a_duplicate_keeps_the_tls_of_its_source() {
    let (mut app, _workers) = app_on_test_workers();
    let mut profile = new_redis();
    profile.cfg.encrypt = true;
    save_profile(&mut app, &profile);
    app.apply_tree_action(TreeAction::Duplicate(7));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);

    assert!(ticked(&harness, "TLS"));
}

// A trust box shown with TLS off does nothing; one that stays ticked after TLS goes off saves a
// trust nobody can see.
#[test]
fn the_trust_box_follows_the_tls_box() {
    let mut harness = new_form();
    assert!(harness.query_by_label(TRUST).is_some());

    harness.get_by_label(SQL_TLS).click();
    harness.run_steps(2);
    assert!(harness.query_by_label(TRUST).is_none());

    harness.get_by_label(SQL_TLS).click();
    harness.run_steps(2);
    assert!(
        !ticked(&harness, TRUST),
        "trust is cleared while TLS is off"
    );
}

/// A saved Redis profile with id 7, TLS off.
fn new_redis() -> Profile {
    Profile {
        id: Some(7),
        kind: Kind::Redis,
        name: "cache".to_owned(),
        environment: Environment::Test,
        ai_local_only: false,
        folder: String::new(),
        cfg: ConnConfig {
            host: "example.test".to_owned(),
            port: 6379,
            database: None,
            user: String::new(),
            password: String::new(),
            trust_cert: false,
            encrypt: false,
            read_only: true,
            auth: Auth::None,

            ..ConnConfig::default()
        },
        color: None,
    }
}
