use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::store::secrets::profile_account;
use crate::store::settings::SecretStore;
use crate::store::vault::Vault;
use crate::store::vault::tests::{CHEAP, TempDir};
use crate::ui::unlock::{UNLOCK_TITLE, UnlockAction};
use crate::ui::welcome::{CONTINUE, MASTER, REPEAT, TITLE};

/// The master password of the test vaults.
const MASTER_PASSWORD: &str = "master-secret";

/// A keychain probe that says what WSL says.
fn no_os_keychain() -> Result<(), SecretError> {
    Err(SecretError("no default store has been set".to_owned()))
}

/// A store file in `dir`, holding the password profiles `ids`.
fn file_store(dir: &TempDir, ids: &[i64]) -> Store {
    let store = Store::open(&dir.0.join("store.sqlite")).expect("store file");
    for id in ids {
        let name = format!("p{id}");
        store
            .save_profile(&profile(Some(*id), "", &name, Environment::Test, true))
            .expect("profile");
    }
    store
}

/// An app on `store` whose vault derives keys cheaply.
fn app_on(store: Store) -> (App, Workers) {
    let (mut app, workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    (app, workers)
}

fn toggled(harness: &egui_kittest::Harness<'_, App>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

// Without the dialog on first start a WSL user lands on the OS keychain that cannot store anything;
// preselecting it there makes Continue pick the one store that fails.
#[test]
fn the_first_start_shows_the_welcome_with_the_vault_selected_when_the_os_keychain_fails() {
    let dir = TempDir::new("welcome");
    let (mut app, _workers) = app_on(file_store(&dir, &[]));
    app.secrets.os_probe = no_os_keychain;
    app.welcome_if_unchosen();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(2);

    harness.get_by_label(TITLE);
    assert!(toggled(&harness, "Osprey vault"));
    assert!(!toggled(&harness, "OS keychain"));

    for field in [MASTER, REPEAT] {
        harness.get_by_label(field).focus();
        harness.run_steps(1);
        harness.get_by_label(field).type_text(MASTER_PASSWORD);
        harness.run_steps(1);
    }
    harness.get_by_label(CONTINUE).click();
    harness.run_steps(2);

    let app = harness.state();
    assert!(app.secrets.welcome.is_none(), "the dialog closes");
    assert_eq!(
        store(app).secret_store().expect("choice"),
        Some(SecretStore::Vault)
    );
    assert!(app.secrets.vault.is_some(), "the new vault is open");
    assert!(dir.vault().is_file());
}

// A connect that goes on without the vault reads no password and fails on the server; a Cancel
// that still connects ignores the user.
#[test]
fn connecting_with_a_locked_vault_shows_the_unlock_modal_and_cancel_stops_the_connect() {
    let dir = TempDir::new("locked");
    let store = file_store(&dir, &[4701]);
    store.set_secret_store(SecretStore::Vault).expect("vault");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    let (mut app, workers) = app_on(store);
    app.reload_profiles();
    app.apply_tree_action(TreeAction::Connect(4701));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(2);

    harness.get_by_label(UNLOCK_TITLE);
    harness.get_by_label(crate::ui::unlock::CANCEL).click();
    harness.run_steps(2);

    let app = harness.state();
    assert!(app.secrets.unlock.is_none());
    assert!(app.secrets.vault.is_none());
    assert!(workers.last().is_none(), "no connection was started");
    assert!(app.links.is_empty());
}

// An unlock that drops the connect it was asked for makes the user click twice; a wrong master
// password that closes the modal or connects anyway hides the mistake.
#[test]
fn the_right_master_password_resumes_the_connect_with_the_vault_password() {
    let dir = TempDir::new("resume");
    let store = file_store(&dir, &[4702]);
    store.set_secret_store(SecretStore::Vault).expect("vault");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP)
        .expect("vault file")
        .store(&[(profile_account(4702), "secret".to_owned())])
        .expect("password");
    let (mut app, workers) = app_on(store);
    app.reload_profiles();
    app.apply_tree_action(TreeAction::Connect(4702));

    app.answer_unlock(UnlockAction::Unlock("wrong-master".to_owned().into()));
    assert!(
        app.secrets.unlock.is_some(),
        "a wrong password keeps asking"
    );
    assert!(workers.last().is_none());

    app.answer_unlock(UnlockAction::Unlock(MASTER_PASSWORD.to_owned().into()));

    assert!(app.secrets.unlock.is_none());
    let (sent, _events) = workers.last().expect("the connect resumed");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect goes out") else {
        panic!("the worker is asked to connect");
    };
    assert_eq!(cfg.password, "secret");
}

// A move that deletes from the keychain as it goes loses passwords when a later write fails; one
// that leaves them behind keeps a copy the user meant to leave.
#[test]
fn switching_from_the_os_keychain_to_the_vault_moves_every_password_then_deletes_the_old_ones() {
    let dir = TempDir::new("move");
    let store = file_store(&dir, &[4703, 4704]);
    store.set_secret_store(SecretStore::Os).expect("os");
    seed_password(4703, "secret-a");
    seed_password(4704, "secret-b");
    let (mut app, _workers) = app_on(store);

    app.switch_store(
        Some(SecretStore::Os),
        SecretStore::Vault,
        Some(MASTER_PASSWORD.to_owned().into()),
    )
    .expect("switch");

    assert_eq!(stored_password(4703), None);
    assert_eq!(stored_password(4704), None);
    let vault = Vault::unlock(&dir.vault(), MASTER_PASSWORD).expect("vault");
    assert_eq!(
        vault
            .password(&profile_account(4703))
            .expect("a")
            .as_deref(),
        Some("secret-a")
    );
    assert_eq!(
        vault
            .password(&profile_account(4704))
            .expect("b")
            .as_deref(),
        Some("secret-b")
    );
    assert_eq!(app.secrets.store, SecretStore::Vault);
    assert_eq!(
        super::store(&app).secret_store().expect("choice"),
        Some(SecretStore::Vault)
    );
}

// A failed vault write that still deletes from the keychain, or still switches the store, leaves
// the user with passwords in neither.
#[cfg(unix)]
#[test]
fn a_vault_that_cannot_be_written_leaves_the_os_keychain_complete_and_the_store_unchanged() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("move-fail");
    let store = file_store(&dir, &[4705]);
    store.set_secret_store(SecretStore::Os).expect("os");
    seed_password(4705, "secret-a");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    let (mut app, _workers) = app_on(store);
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o500)).expect("read-only");

    let failed = app.switch_store(
        Some(SecretStore::Os),
        SecretStore::Vault,
        Some(MASTER_PASSWORD.to_owned().into()),
    );
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o700)).expect("writable");

    assert!(failed.is_err());
    assert_eq!(stored_password(4705).as_deref(), Some("secret-a"));
    assert_eq!(app.secrets.store, SecretStore::Os);
    assert_eq!(
        super::store(&app).secret_store().expect("choice"),
        Some(SecretStore::Os)
    );
}

// A keychain refusal halfway that keeps the passwords written before it leaves strays in the
// keychain; one that empties the vault anyway loses the password that did not move.
#[test]
fn a_refused_keychain_write_takes_back_the_earlier_ones_and_keeps_the_vault_complete() {
    let dir = TempDir::new("move-back");
    let store = file_store(&dir, &[4706, 4707]);
    store.set_secret_store(SecretStore::Vault).expect("vault");
    let vault = Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    vault
        .store(&[
            (profile_account(4706), "secret-a".to_owned()),
            (profile_account(4707), "secret-b".to_owned()),
        ])
        .expect("passwords");
    BROKEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(4707);
    let (mut app, _workers) = app_on(store);
    app.secrets.vault = Some(vault);

    let failed = app
        .switch_store(Some(SecretStore::Vault), SecretStore::Os, None)
        .expect_err("4707 is refused");

    assert!(failed.starts_with("p4707:"), "{failed}");
    assert_eq!(
        stored_password(4706),
        None,
        "the earlier write is taken back"
    );
    let vault = Vault::unlock(&dir.vault(), MASTER_PASSWORD).expect("vault");
    assert_eq!(vault.entries().expect("entries").0.len(), 2);
    assert_eq!(app.secrets.store, SecretStore::Vault);
}
