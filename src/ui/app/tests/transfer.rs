use std::path::PathBuf;
use std::time::Duration;

use egui_kittest::kittest::Queryable;
use zeroize::Zeroizing;

use super::*;
use crate::store::secrets::account;
use crate::store::settings::SecretStore;
use crate::store::transfer::{self, Entry};
use crate::store::vault::Vault;
use crate::store::vault::tests::{CHEAP, TempDir};
use crate::ui::transfer::{
    EXPORT, EXPORT_PASSWORD, EXPORT_TITLE, IMPORT, INCLUDE_PASSWORDS, MISMATCH, OPEN,
    REPEAT_PASSWORD,
};
use crate::ui::unlock::{UNLOCK, UNLOCK_TITLE};
use crate::ui::welcome::MASTER;

/// The master password of the test vault.
const MASTER_PASSWORD: &str = "master-secret";

/// How long a test waits for a thread of the app.
const WAIT: Duration = Duration::from_secs(20);

/// Where the save dialog of the export test points.
static EXPORT_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Which file the open dialog of the import test picks.
static IMPORT_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The save dialog of the export test.
fn export_path(_: &str) -> Option<PathBuf> {
    EXPORT_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The open dialog of the import test.
fn import_path() -> Option<PathBuf> {
    IMPORT_PATH
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Runs frames until `done` holds for the app, failing after [`WAIT`].
fn run_until(harness: &mut egui_kittest::Harness<'_, App>, done: impl Fn(&App) -> bool) {
    let started = Instant::now();
    while !done(harness.state()) {
        assert!(started.elapsed() < WAIT, "the app never got there");
        std::thread::sleep(Duration::from_millis(10));
        harness.run_steps(1);
    }
}

/// Types `text` into the field labelled `label`.
fn type_into(harness: &mut egui_kittest::Harness<'_, App>, label: &str, text: &str) {
    harness.get_by_label(label).focus();
    harness.run_steps(1);
    harness.get_by_label(label).type_text(text);
    harness.run_steps(1);
}

// One password field lets a typo seal the file with a password nobody knows; a dialog that writes
// on a mismatch hands the user a file they cannot open on the other PC.
#[test]
fn the_export_dialog_with_passwords_asks_the_export_password_twice_and_refuses_a_mismatch() {
    let dir = TempDir::new("export-dialog");
    let store = Store::open(&dir.0.join("store.sqlite")).expect("store file");
    store
        .save_profile(&profile(Some(4901), "", "orders", Environment::Test, true))
        .expect("profile");
    seed_password(4901, "secret");
    let file = dir.0.join("out.osprey-profiles");
    *EXPORT_PATH.lock().unwrap_or_else(PoisonError::into_inner) = Some(file.clone());
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    app.transfer.dialog.save_file = export_path;
    app.reload_profiles();
    app.apply_tree_action(TreeAction::Export(vec![4901]));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(2);

    harness.get_by_label(EXPORT_TITLE);
    assert!(harness.query_by_label(EXPORT_PASSWORD).is_none());
    harness.get_by_label(INCLUDE_PASSWORDS).click();
    harness.run_steps(2);
    type_into(&mut harness, EXPORT_PASSWORD, "export");
    type_into(&mut harness, REPEAT_PASSWORD, "export-x");
    harness.get_by_label(EXPORT).click();
    harness.run_steps(2);

    harness.get_by_label(MISMATCH);
    assert!(!file.exists(), "a mismatch writes nothing");

    type_into(&mut harness, EXPORT_PASSWORD, "-x");
    harness.get_by_label(EXPORT).click();
    harness.run_steps(1);
    run_until(&mut harness, |app| app.transfer.export.is_none());

    let mut bundle = transfer::read(&std::fs::read(&file).expect("written")).expect("a file");
    bundle
        .unseal("export-x")
        .expect("the repeated password seals");
    assert_eq!(
        bundle.entries[0].password.as_deref().map(String::as_str),
        Some("secret")
    );
}

// An import that leaves the passwords out of the vault, or writes them under ids the profiles
// did not get, makes every imported profile ask its password again.
#[test]
#[ignore = "needs the SQL Server of MSSQL_TEST_*"]
fn importing_a_file_with_passwords_into_a_vault_store_writes_the_vault_and_connects_without_a_prompt()
 {
    let port: u16 = std::env::var("MSSQL_TEST_PORT")
        .expect("MSSQL_TEST_PORT")
        .parse()
        .expect("a port");
    assert_ne!(port, 1433, "port 1433 is a tunnel to a real server");
    let dir = TempDir::new("import-live");
    let store = Store::open(&dir.0.join("store.sqlite")).expect("store file");
    store
        .set_secret_store(SecretStore::Vault)
        .expect("the choice");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    let server = Profile {
        cfg: ConnConfig {
            host: std::env::var("MSSQL_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
            port,
            ..profile(None, "", "", Environment::Test, true).cfg
        },
        ..profile(None, "imported", "live sql", Environment::Test, true)
    };
    let password = std::env::var("MSSQL_TEST_PASSWORD").expect("MSSQL_TEST_PASSWORD");
    let entry = Entry {
        profile: server,
        confirm_writes: BTreeMap::new(),
        password: Some(Zeroizing::new(password.clone())),
    };
    let file = dir.0.join("live.osprey-profiles");
    let bytes = transfer::write(&[entry], Some(("export-secret", CHEAP))).expect("file");
    std::fs::write(&file, bytes).expect("written");
    *IMPORT_PATH.lock().unwrap_or_else(PoisonError::into_inner) = Some(file);

    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(move |cc| {
            let mut app = App::with_env(&cc.egui_ctx, store, fake_keychain());
            app.secrets.cost = CHEAP;
            app.transfer.dialog.open_file = import_path;
            app
        });
    harness.run_steps(2);
    harness.get_by_label("File").click();
    harness.run_steps(3);
    harness
        .get_by_label(super::super::transfer::IMPORT_PROFILES)
        .click();
    harness.run_steps(2);
    type_into(&mut harness, EXPORT_PASSWORD, "export-secret");
    harness.get_by_label(OPEN).click();
    harness.run_steps(1);
    run_until(&mut harness, |app| !app.transfer.busy());
    harness.run_steps(1);
    harness.get_by_label(IMPORT).click();
    harness.run_steps(2);

    harness.get_by_label(UNLOCK_TITLE);
    type_into(&mut harness, MASTER, MASTER_PASSWORD);
    harness.get_by_label(UNLOCK).click();
    harness.run_steps(1);
    run_until(&mut harness, |app| {
        app.secrets.job.is_none() && app.secrets.unlock.is_none()
    });

    let id = super::store(harness.state())
        .profiles()
        .expect("profiles")
        .iter()
        .find(|profile| profile.name == "live sql")
        .and_then(|profile| profile.id)
        .expect("imported");
    let stored = Vault::unlock(&dir.vault(), MASTER_PASSWORD)
        .expect("vault opens")
        .password(&account(id))
        .expect("read");
    assert_eq!(stored, Some(password));

    harness
        .state_mut()
        .apply_tree_action(TreeAction::Connect(id));
    assert!(harness.state().password_prompt.is_none(), "no prompt");
    run_until(&mut harness, |app| {
        app.link(id)
            .is_some_and(|link| link.session.server.is_some())
    });
}
