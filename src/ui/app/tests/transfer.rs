use std::path::{Path, PathBuf};
use std::time::Duration;

use egui_kittest::kittest::Queryable;
use zeroize::Zeroizing;

use super::*;
use crate::store::secrets::account;
use crate::store::settings::SecretStore;
use crate::store::transfer::{self, Entry};
use crate::store::vault::Vault;
use crate::store::vault::tests::{CHEAP, TempDir};
use crate::ui::app::passwords::AfterUnlock;
use crate::ui::transfer::{
    EXPORT, EXPORT_PASSWORD, EXPORT_TITLE, ExportAction, IMPORT, INCLUDE_PASSWORDS, ImportAction,
    MISMATCH, OPEN, REPEAT_PASSWORD,
};
use crate::ui::unlock::{UNLOCK, UNLOCK_TITLE, UnlockAction};
use crate::ui::welcome::MASTER;

/// The master password of the test vaults.
const MASTER_PASSWORD: &str = "master-secret";

/// The export password of the test files.
const EXPORT_SECRET: &str = "export-secret";

/// How long a test waits for a thread of the app.
const WAIT: Duration = Duration::from_secs(20);

/// Where the save dialog of the export dialog test points.
static EXPORT_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Where the save dialog of the locked-vault export test points.
static LOCKED_EXPORT_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Which file the open dialog of the vault import picks.
static IMPORT_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// What `slot` holds.
fn path_in(slot: &Mutex<Option<PathBuf>>) -> Option<PathBuf> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Points `slot` at `path`.
fn point(slot: &Mutex<Option<PathBuf>>, path: &Path) {
    *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(path.to_owned());
}

/// The save dialog of the export dialog test.
fn export_path(_: &str) -> Option<PathBuf> {
    path_in(&EXPORT_PATH)
}

/// The save dialog of the locked-vault export test.
fn locked_export_path(_: &str) -> Option<PathBuf> {
    path_in(&LOCKED_EXPORT_PATH)
}

/// The open dialog of the vault import.
fn import_path() -> Option<PathBuf> {
    path_in(&IMPORT_PATH)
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

/// Takes in the threads of the app until no key derivation and no export password work runs.
fn finish_work(app: &mut App) {
    let started = Instant::now();
    while app.secrets.job.is_some() || app.transfer.busy() {
        assert!(started.elapsed() < WAIT, "the work never ended");
        std::thread::sleep(Duration::from_millis(5));
        app.poll_vault_job();
        app.poll_transfer_job();
    }
}

/// Types `text` into the field labelled `label`.
fn type_into(harness: &mut egui_kittest::Harness<'_, App>, label: &str, text: &str) {
    harness.get_by_label(label).focus();
    harness.run_steps(1);
    harness.get_by_label(label).type_text(text);
    harness.run_steps(1);
}

/// A harness on `app`, its theme installed.
fn harness_on(app: App) -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_context_setup(theme::install)
        .build_eframe(|_| app)
}

/// A store file in `dir` holding `profiles`.
fn store_with(dir: &TempDir, profiles: &[Profile]) -> Store {
    let store = Store::open(&dir.0.join("store.sqlite")).expect("store file");
    for profile in profiles {
        store.save_profile(profile).expect("profile");
    }
    store
}

/// Writes a profiles file at `path` holding `entries`, sealed with [`EXPORT_SECRET`] when any of
/// them carries a password.
fn write_file(path: &Path, entries: &[Entry]) {
    let sealed = entries.iter().any(|entry| entry.password.is_some());
    let seal = sealed.then_some((EXPORT_SECRET, CHEAP));
    let bytes = transfer::write(entries, seal).expect("file");
    std::fs::write(path, bytes).expect("written");
}

/// `profile` as it travels, with `password`.
fn entry(profile: Profile, password: Option<&str>) -> Entry {
    Entry {
        profile: Profile {
            id: None,
            ..profile
        },
        confirm_writes: BTreeMap::new(),
        password: password.map(|password| Zeroizing::new(password.to_owned())),
    }
}

// One password field lets a typo seal the file with a password nobody knows; a dialog that writes
// on a mismatch hands the user a file they cannot open on the other PC.
#[test]
fn the_export_dialog_with_passwords_asks_the_export_password_twice_and_refuses_a_mismatch() {
    let dir = TempDir::new("export-dialog");
    let store = store_with(
        &dir,
        &[profile(Some(4901), "", "orders", Environment::Test, true)],
    );
    seed_password(4901, "secret");
    let file = dir.0.join("out.osprey-profiles");
    point(&EXPORT_PATH, &file);
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    app.transfer.dialog.save_file = export_path;
    app.reload_profiles();
    app.apply_tree_action(TreeAction::Export(vec![4901]));
    let mut harness = harness_on(app);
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

// An export that reads the passwords of a locked vault without unlocking it writes a file with
// every password silently missing.
#[test]
fn an_export_with_passwords_from_a_locked_vault_unlocks_it_first() {
    let dir = TempDir::new("export-locked");
    let store = store_with(
        &dir,
        &[profile(Some(4905), "", "orders", Environment::Test, true)],
    );
    store
        .set_secret_store(SecretStore::Vault)
        .expect("the choice");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP)
        .expect("vault file")
        .store(&[(&account(4905), "vault-secret")])
        .expect("password");
    let file = dir.0.join("out.osprey-profiles");
    point(&LOCKED_EXPORT_PATH, &file);
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    app.transfer.dialog.save_file = locked_export_path;
    app.reload_profiles();
    app.open_export(vec![4905]);

    app.answer_export(ExportAction::Export {
        ids: vec![4905],
        password: Some(Zeroizing::new(EXPORT_SECRET.to_owned())),
    });
    assert!(matches!(
        app.secrets.unlock,
        Some((_, AfterUnlock::Export(..)))
    ));
    assert!(!file.exists(), "nothing is written before the unlock");
    app.answer_unlock(UnlockAction::Unlock(Zeroizing::new(
        MASTER_PASSWORD.to_owned(),
    )));
    finish_work(&mut app);

    let mut bundle = transfer::read(&std::fs::read(&file).expect("written")).expect("a file");
    bundle.unseal(EXPORT_SECRET).expect("opens");
    assert_eq!(
        bundle.entries[0].password.as_deref().map(String::as_str),
        Some("vault-secret")
    );
}

// A dialog that previews or saves after a wrong export password imports the profiles without
// their passwords, or with the wrong ones.
#[test]
fn a_wrong_export_password_imports_nothing() {
    let dir = TempDir::new("import-wrong");
    let store = store_with(&dir, &[]);
    let file = dir.0.join("in.osprey-profiles");
    write_file(
        &file,
        &[entry(
            profile(None, "", "orders", Environment::Test, true),
            Some("secret"),
        )],
    );
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    let before = super::store(&app).profiles().expect("profiles");

    app.import_file(&file);
    app.answer_import(ImportAction::Unseal(Zeroizing::new("wrong".to_owned())));
    finish_work(&mut app);
    assert!(
        app.transfer
            .import
            .as_ref()
            .is_some_and(|dialog| dialog.choices().is_empty()),
        "no preview after a wrong password"
    );
    app.answer_import(ImportAction::Import);

    assert_eq!(super::store(&app).profiles().expect("profiles"), before);
}

/// Imports the one profile of the file at `file` into the app of `harness`, opening it with
/// [`EXPORT_SECRET`] when sealed, choosing replace for it in the preview.
fn import_replacing(harness: &mut egui_kittest::Harness<'_, App>, file: &Path) {
    harness.state_mut().import_file(file);
    harness.run_steps(2);
    if harness.query_by_label(OPEN).is_some() {
        type_into(harness, EXPORT_PASSWORD, EXPORT_SECRET);
        harness.get_by_label(OPEN).click();
        harness.run_steps(1);
        run_until(harness, |app| !app.transfer.busy());
        harness.run_steps(1);
    }
    harness.get_by_role(egui::accesskit::Role::ComboBox).click();
    harness.run_steps(2);
    harness.get_by_label("replace").click();
    harness.run_steps(2);
    harness.get_by_label(IMPORT).click();
    harness.run_steps(2);
}

// A replace that keeps the password of a profile now pointed at another host sends it there; one
// that keeps the password typed this session connects with the old one instead of the file's.
#[test]
fn a_replace_erases_a_password_of_another_server_and_overrides_a_typed_one() {
    let dir = TempDir::new("import-replace");
    let moved = profile(Some(4903), "", "orders", Environment::Test, true);
    let typed = profile(Some(4904), "", "billing", Environment::Test, true);
    let store = store_with(&dir, &[moved.clone(), typed.clone()]);
    seed_password(4903, "old");
    seed_password(4904, "old-billing");
    let (mut app, _workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    app.reload_profiles();
    app.session_passwords.insert(4904, "typed".to_owned());
    let mut harness = harness_on(app);
    harness.run_steps(2);

    let elsewhere = dir.0.join("moved.osprey-profiles");
    let mut moved_cfg = moved.cfg.clone();
    moved_cfg.host = "elsewhere.example.test".to_owned();
    let moved = Profile {
        cfg: moved_cfg,
        ..moved
    };
    write_file(&elsewhere, &[entry(moved, None)]);
    import_replacing(&mut harness, &elsewhere);
    assert_eq!(stored_password(4903), None);

    let sealed = dir.0.join("billing.osprey-profiles");
    write_file(&sealed, &[entry(typed, Some("from-file"))]);
    import_replacing(&mut harness, &sealed);
    assert_eq!(stored_password(4904).as_deref(), Some("from-file"));
    assert!(!harness.state().session_passwords.contains_key(&4904));
}

/// A vault store in `dir`, locked, with one profile saved before, so the imported one gets an id
/// that differs from its index in the file; the app imports `server` with `password` through
/// File → Import profiles…, the export password and the vault unlock. Returns the harness and the
/// id the imported profile got.
fn import_into_vault(
    dir: &TempDir,
    server: Profile,
    password: &str,
) -> (egui_kittest::Harness<'static, App>, i64) {
    let store = store_with(
        dir,
        &[profile(None, "", "already here", Environment::Test, true)],
    );
    store
        .set_secret_store(SecretStore::Vault)
        .expect("the choice");
    Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    let name = server.name.clone();
    let file = dir.0.join("in.osprey-profiles");
    write_file(&file, &[entry(server, Some(password))]);
    point(&IMPORT_PATH, &file);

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
    type_into(&mut harness, EXPORT_PASSWORD, EXPORT_SECRET);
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
        .find(|profile| profile.name == name)
        .and_then(|profile| profile.id)
        .expect("imported");
    (harness, id)
}

/// What the vault in `dir` holds for profile `id`.
fn in_vault(dir: &TempDir, id: i64) -> Option<String> {
    Vault::unlock(&dir.vault(), MASTER_PASSWORD)
        .expect("vault opens")
        .password(&account(id))
        .expect("read")
}

// An import that leaves the passwords out of the vault, or writes them under the file index or an
// id the profile did not get, makes every imported profile ask its password again.
#[test]
fn importing_a_file_with_passwords_into_a_locked_vault_unlocks_it_once_and_writes_them() {
    let dir = TempDir::new("import-vault");
    let server = profile(None, "imported", "orders", Environment::Test, true);

    let (_harness, id) = import_into_vault(&dir, server, "secret");

    assert_eq!(in_vault(&dir, id).as_deref(), Some("secret"));
}

// A password that reached the vault but is not read on connect still asks the user.
#[test]
#[ignore = "needs the SQL Server of MSSQL_TEST_*"]
fn an_imported_vault_password_connects_to_the_live_server_without_a_prompt() {
    let port: u16 = std::env::var("MSSQL_TEST_PORT")
        .expect("MSSQL_TEST_PORT")
        .parse()
        .expect("a port");
    assert_ne!(port, 1433, "port 1433 is a tunnel to a real server");
    let dir = TempDir::new("import-live");
    let base = profile(None, "imported", "live sql", Environment::Test, true);
    let server = Profile {
        cfg: ConnConfig {
            host: std::env::var("MSSQL_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
            port,
            ..base.cfg.clone()
        },
        ..base
    };
    let password = std::env::var("MSSQL_TEST_PASSWORD").expect("MSSQL_TEST_PASSWORD");
    let (mut harness, id) = import_into_vault(&dir, server, &password);

    harness
        .state_mut()
        .apply_tree_action(TreeAction::Connect(id));
    assert!(harness.state().password_prompt.is_none(), "no prompt");
    run_until(&mut harness, |app| {
        app.link(id)
            .is_some_and(|link| link.session.server.is_some())
    });
}
