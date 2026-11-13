use std::time::Duration;

use egui_kittest::kittest::{NodeT, Queryable};
use zeroize::Zeroizing;

use super::*;
use crate::store::secrets::account;
use crate::store::settings::SecretStore;
use crate::store::vault::Vault;
use crate::store::vault::tests::{CHEAP, TempDir};
use crate::ui::app::passwords::{AfterUnlock, Lookup, VAULT_RESET};
use crate::ui::password_prompt::{PromptAction, SAVE_IN, SESSION_ONLY};
use crate::ui::unlock::{ChangeAction, UNLOCK_TITLE, UnlockAction};
use crate::ui::welcome::{CONTINUE, MASTER, REPEAT, TITLE, WelcomeAction};

/// The master password of the test vaults.
const MASTER_PASSWORD: &str = "master-secret";

/// How long a test waits for a key derivation.
const DERIVE_WAIT: Duration = Duration::from_secs(10);

/// A keychain probe that says what WSL says.
fn no_os_keychain() -> Result<(), SecretError> {
    Err(SecretError("no default store has been set".to_owned()))
}

/// A keychain probe of a system whose keychain works.
fn os_keychain_works() -> Result<(), SecretError> {
    Ok(())
}

fn master(text: &str) -> Zeroizing<String> {
    Zeroizing::new(text.to_owned())
}

/// A store file in `dir`, holding the password profiles `ids` named `p<id>`.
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

/// A store file in `dir` with `choice` made, holding the password profiles `ids`.
fn chosen_store(dir: &TempDir, ids: &[i64], choice: SecretStore) -> Store {
    let store = file_store(dir, ids);
    store.set_secret_store(choice).expect("choice");
    store
}

/// A vault in `dir` sealed with [`MASTER_PASSWORD`], holding `passwords` by profile id.
fn vault_with(dir: &TempDir, passwords: &[(i64, &str)]) -> Vault {
    let vault = Vault::create(&dir.vault(), MASTER_PASSWORD, CHEAP).expect("vault file");
    let accounts: Vec<String> = passwords.iter().map(|(id, _)| account(*id)).collect();
    let entries: Vec<(&str, &str)> = accounts
        .iter()
        .zip(passwords)
        .map(|(account, (_, password))| (account.as_str(), *password))
        .collect();
    vault.store(&entries).expect("passwords");
    vault
}

/// What the vault in `dir` holds for profile `id`, opened with [`MASTER_PASSWORD`].
fn in_vault(dir: &TempDir, id: i64) -> Option<String> {
    Vault::unlock(&dir.vault(), MASTER_PASSWORD)
        .expect("vault opens")
        .password(&account(id))
        .expect("read")
}

/// An app on `store` whose vault derives keys cheaply, its profiles read into the tree.
fn app_on(store: Store) -> (App, Workers) {
    let (mut app, workers) = app_on_workers(Some(store), None);
    app.secrets.cost = CHEAP;
    app.reload_profiles();
    (app, workers)
}

/// Waits until the key derivation the app started has been taken in.
fn finish_derive(app: &mut App) {
    let started = Instant::now();
    while app.secrets.job.is_some() {
        assert!(
            started.elapsed() < DERIVE_WAIT,
            "the derivation never ended"
        );
        std::thread::sleep(Duration::from_millis(5));
        app.poll_vault_job();
    }
}

fn toggled(harness: &egui_kittest::Harness<'_, App>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// The app as `App::new` starts it, on `store`, the fake keychain and a probe that says `probe`.
fn started(
    store: Store,
    probe: fn() -> Result<(), SecretError>,
) -> egui_kittest::Harness<'static, App> {
    egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(move |cc| {
            let mut app = App::with_env(&cc.egui_ctx, store, fake_keychain());
            app.secrets.os_probe = probe;
            app.secrets.cost = CHEAP;
            app
        })
}

// Without the dialog on first start a WSL user lands on the OS keychain that cannot store anything;
// preselecting it there makes Continue pick the one store that fails.
#[test]
fn the_first_start_shows_the_welcome_with_the_vault_selected_when_the_os_keychain_fails() {
    let dir = TempDir::new("welcome");
    let mut harness = started(file_store(&dir, &[]), no_os_keychain);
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
    let waited = Instant::now();
    while harness.state().secrets.job.is_some() || harness.state().secrets.welcome.is_some() {
        assert!(waited.elapsed() < DERIVE_WAIT, "the dialog never closed");
        harness.run_steps(1);
    }

    let app = harness.state();
    assert_eq!(
        super::store(app).secret_store().expect("choice"),
        Some(SecretStore::Vault)
    );
    assert!(app.secrets.vault.is_some(), "the new vault is open");
    assert!(dir.vault().is_file());
}

// A dialog on every start nags the user who already chose; one on a store in memory asks a
// question whose answer is lost with the store.
#[test]
fn a_made_choice_or_a_store_in_memory_shows_no_welcome() {
    let dir = TempDir::new("no-welcome");
    let mut chosen = started(chosen_store(&dir, &[], SecretStore::Os), no_os_keychain);
    chosen.run_steps(2);
    assert!(chosen.query_by_label(TITLE).is_none());

    let memory = Store::open_in_memory().expect("in memory");
    let mut harness = started(memory, no_os_keychain);
    harness.run_steps(2);
    assert!(harness.query_by_label(TITLE).is_none());
}

// The upgrade path: a user whose passwords are in a working keychain and who picks the vault on
// first start loses every one of them if the move does not start from the keychain.
#[test]
fn choosing_the_vault_on_first_start_moves_the_keychain_passwords_into_it() {
    let dir = TempDir::new("upgrade");
    let (mut app, _workers) = app_on(file_store(&dir, &[4710]));
    app.secrets.os_probe = os_keychain_works;
    seed_password(4710, "secret-a");

    app.answer_welcome(WelcomeAction::Choose(
        SecretStore::Vault,
        Some(master(MASTER_PASSWORD)),
    ));
    finish_derive(&mut app);

    assert_eq!(in_vault(&dir, 4710).as_deref(), Some("secret-a"));
    assert_eq!(stored_password(4710), None);
    assert_eq!(app.secrets.store, Some(SecretStore::Vault));
}

// A connect that goes on without the vault reads no password and fails on the server; a Cancel
// that still connects ignores the user.
#[test]
fn connecting_with_a_locked_vault_shows_the_unlock_modal_and_cancel_stops_the_connect() {
    let dir = TempDir::new("locked");
    let store = chosen_store(&dir, &[4701], SecretStore::Vault);
    vault_with(&dir, &[]);
    let (mut app, workers) = app_on(store);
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
    let store = chosen_store(&dir, &[4702], SecretStore::Vault);
    vault_with(&dir, &[(4702, "secret")]);
    let (mut app, workers) = app_on(store);
    app.apply_tree_action(TreeAction::Connect(4702));

    app.answer_unlock(UnlockAction::Unlock(master("wrong-master")));
    finish_derive(&mut app);
    assert!(
        app.secrets.unlock.is_some(),
        "a wrong password keeps asking"
    );
    assert!(workers.last().is_none());

    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    assert!(app.secrets.unlock.is_none());
    let (sent, _events) = workers.last().expect("the connect resumed");
    let Command::Connect(cfg) = sent.try_recv().expect("Connect goes out") else {
        panic!("the worker is asked to connect");
    };
    assert_eq!(cfg.password, "secret");
}

// A password typed into the profile form while the vault is locked must land in the vault once it
// is unlocked; the form already said it was saved.
#[test]
fn a_password_saved_while_the_vault_is_locked_is_stored_after_the_unlock() {
    let dir = TempDir::new("save-locked");
    let store = chosen_store(&dir, &[4711], SecretStore::Vault);
    vault_with(&dir, &[]);
    let (mut app, _workers) = app_on(store);

    app.save(
        profile(Some(4711), "", "p4711", Environment::Test, true),
        Some("secret".to_owned()),
    );
    assert!(matches!(
        app.secrets.unlock,
        Some((_, AfterUnlock::Save(4711, _)))
    ));
    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    assert_eq!(in_vault(&dir, 4711).as_deref(), Some("secret"));
}

// A deleted profile whose vault entry is never removed keeps its password in the vault for good.
#[test]
fn a_profile_deleted_while_the_vault_is_locked_loses_its_entry_at_the_unlock() {
    let dir = TempDir::new("erase-locked");
    let store = chosen_store(&dir, &[4712, 4713], SecretStore::Vault);
    vault_with(&dir, &[(4712, "gone"), (4713, "kept")]);
    let (mut app, _workers) = app_on(store);

    app.delete(4712);
    app.ask_unlock(AfterUnlock::Switch(SecretStore::Vault));
    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    assert_eq!(in_vault(&dir, 4712), None);
    assert_eq!(in_vault(&dir, 4713).as_deref(), Some("kept"));
}

// A reset that keeps the old vault in memory, or the queued deletes, writes into a file that is
// gone; one that keeps asking for the old master password asks for one that no longer exists.
#[test]
fn a_reset_deletes_the_vault_and_asks_for_a_new_master_password() {
    let dir = TempDir::new("reset");
    let store = chosen_store(&dir, &[4714], SecretStore::Vault);
    let vault = vault_with(&dir, &[(4714, "secret")]);
    let (mut app, _workers) = app_on(store);
    app.secrets.vault = Some(vault);
    app.secrets.erase_on_unlock.push(4714);
    app.ask_unlock(AfterUnlock::Switch(SecretStore::Vault));

    app.answer_unlock(UnlockAction::Reset);

    assert!(!dir.vault().exists());
    assert!(app.secrets.vault.is_none());
    assert!(app.secrets.erase_on_unlock.is_empty());
    let (unlock, _) = app.secrets.unlock.as_ref().expect("the modal stays");
    assert!(format!("{unlock:?}").contains("create: true"), "{unlock:?}");
    assert!(status_says(&mut app, VAULT_RESET));
}

// A wrong current password that closes the modal hides the failure; a change that keeps the old
// key in memory seals the next write with it, and the new password no longer opens the file.
#[test]
fn a_changed_master_password_keeps_working_for_the_next_write() {
    let dir = TempDir::new("change");
    let store = chosen_store(&dir, &[4715], SecretStore::Vault);
    let vault = vault_with(&dir, &[]);
    let (mut app, _workers) = app_on(store);
    app.secrets.vault = Some(vault);
    app.apply_settings_action(SettingsAction::ChangeMasterPassword);

    app.answer_change_master(ChangeAction::Change {
        current: master("wrong-master"),
        new: master("master-next"),
    });
    finish_derive(&mut app);
    assert!(app.secrets.change_master.is_some(), "the modal stays open");

    app.answer_change_master(ChangeAction::Change {
        current: master(MASTER_PASSWORD),
        new: master("master-next"),
    });
    finish_derive(&mut app);
    assert!(app.secrets.change_master.is_none());
    app.write_password(4715, "secret".to_owned())
        .expect("write");

    let reopened = Vault::unlock(&dir.vault(), "master-next").expect("the new master opens");
    assert_eq!(
        reopened.password(&account(4715)).expect("read").as_deref(),
        Some("secret")
    );
}

// A move that deletes from the keychain as it goes loses passwords when a later write fails; one
// that leaves them behind keeps a copy the user meant to leave.
#[test]
fn switching_from_the_os_keychain_to_the_vault_moves_every_password_then_deletes_the_old_ones() {
    let dir = TempDir::new("move");
    let store = chosen_store(&dir, &[4703, 4704], SecretStore::Os);
    seed_password(4703, "secret-a");
    seed_password(4704, "secret-b");
    let (mut app, _workers) = app_on(store);
    let target = vault_with(&dir, &[]);

    app.switch_store(Some(SecretStore::Os), SecretStore::Vault, Some(target))
        .expect("switch");

    assert_eq!(stored_password(4703), None);
    assert_eq!(stored_password(4704), None);
    assert_eq!(in_vault(&dir, 4703).as_deref(), Some("secret-a"));
    assert_eq!(in_vault(&dir, 4704).as_deref(), Some("secret-b"));
    assert_eq!(app.secrets.store, Some(SecretStore::Vault));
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
    let store = chosen_store(&dir, &[4705], SecretStore::Os);
    seed_password(4705, "secret-a");
    let target = vault_with(&dir, &[]);
    let (mut app, _workers) = app_on(store);
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o500)).expect("read-only");

    let failed = app.switch_store(Some(SecretStore::Os), SecretStore::Vault, Some(target));
    std::fs::set_permissions(&dir.0, std::fs::Permissions::from_mode(0o700)).expect("writable");

    assert!(failed.is_err());
    assert_eq!(stored_password(4705).as_deref(), Some("secret-a"));
    assert_eq!(app.secrets.store, Some(SecretStore::Os));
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
    let store = chosen_store(&dir, &[4706, 4707], SecretStore::Vault);
    let vault = vault_with(&dir, &[(4706, "secret-a"), (4707, "secret-b")]);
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
    assert_eq!(in_vault(&dir, 4706).as_deref(), Some("secret-a"));
    assert_eq!(in_vault(&dir, 4707).as_deref(), Some("secret-b"));
    assert_eq!(app.secrets.store, Some(SecretStore::Vault));
}

// Leaving a locked vault must wait for its master password: a switch that runs before the unlock
// finds nothing to move, one dropped after it never changes the store.
#[test]
fn leaving_a_locked_vault_unlocks_it_first_and_then_moves_its_passwords() {
    let dir = TempDir::new("leave-locked");
    let store = chosen_store(&dir, &[4716], SecretStore::Vault);
    vault_with(&dir, &[(4716, "secret")]);
    let (mut app, _workers) = app_on(store);

    app.answer_welcome(WelcomeAction::Choose(SecretStore::Os, None));
    assert!(matches!(
        app.secrets.unlock,
        Some((_, AfterUnlock::Switch(SecretStore::Os)))
    ));
    assert_eq!(app.secrets.store, Some(SecretStore::Vault));

    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    assert_eq!(stored_password(4716).as_deref(), Some("secret"));
    assert_eq!(in_vault(&dir, 4716), None);
    assert_eq!(app.secrets.store, Some(SecretStore::Os));
}

// The session store keeps nothing on disk: passwords leaving the keychain must sit in memory
// before the keychain loses them, and a connect under it must ask instead of reading anything.
#[test]
fn switching_to_the_session_store_keeps_the_passwords_in_memory_and_asks_on_connect() {
    let dir = TempDir::new("session");
    let store = chosen_store(&dir, &[4717], SecretStore::Os);
    seed_password(4717, "secret");
    let (mut app, _workers) = app_on(store);

    app.switch_store(Some(SecretStore::Os), SecretStore::Session, None)
        .expect("switch");

    assert_eq!(
        app.session_passwords.get(&4717).map(String::as_str),
        Some("secret")
    );
    assert_eq!(stored_password(4717), None);
    assert!(matches!(
        app.read_password(4717),
        Lookup::Ask {
            note: SESSION_ONLY,
            error: None
        }
    ));
}

/// An app on a vault store in `dir` whose vault is open and holds nothing, for profile `id`.
fn vault_app(dir: &TempDir, id: i64) -> (App, Workers) {
    let store = chosen_store(dir, &[id], SecretStore::Vault);
    vault_with(dir, &[]);
    let (mut app, workers) = app_on(store);
    app.secrets.vault = Some(Vault::unlock(&dir.vault(), MASTER_PASSWORD).expect("vault opens"));
    (app, workers)
}

/// Answers the prompt of profile `id` with "secret", saving it or not, and returns the event
/// channel of the worker that opened.
fn connect_typing(app: &mut App, workers: &Workers, id: i64, save: bool) -> Sender<Event> {
    app.apply_tree_action(TreeAction::Connect(id));
    app.answer_password(PromptAction::Connect("secret".to_owned(), save));
    workers
        .last()
        .expect("the typed password opened a worker")
        .1
}

/// Tells the app that the connection of the worker behind `events` opened.
fn opened(app: &mut App, events: &Sender<Event>) {
    events
        .send(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        })
        .expect("worker alive");
    app.drain_events();
}

// A typed password that is saved before the server accepted it stores a wrong one for good, and one
// that never reaches the vault leaves the owner typing it for every connection.
#[test]
fn a_saved_password_reaches_the_vault_only_after_the_connection_opened() {
    let dir = TempDir::new("save-after-connect");
    let (mut app, workers) = vault_app(&dir, 4801);

    let events = connect_typing(&mut app, &workers, 4801, true);
    assert_eq!(
        in_vault(&dir, 4801),
        None,
        "nothing is stored before the server answered"
    );
    opened(&mut app, &events);

    assert_eq!(in_vault(&dir, 4801).as_deref(), Some("secret"));
    app.disconnect_link(4801);
    app.apply_tree_action(TreeAction::Connect(4801));
    assert!(app.password_prompt.is_none(), "the reopen asks nothing");
}

// A refused login must leave the store as it was: a wrong password in the vault is asked for no
// more, so the user could never correct it from the prompt.
#[test]
fn a_failed_connect_stores_nothing_even_when_save_was_checked() {
    let dir = TempDir::new("save-failed");
    let (mut app, workers) = vault_app(&dir, 4802);

    let events = connect_typing(&mut app, &workers, 4802, true);
    events
        .send(Event::ConnectFailed {
            message: "login failed".to_owned(),
        })
        .expect("worker alive");
    app.drain_events();

    assert_eq!(in_vault(&dir, 4802), None);
    assert!(app.save_when_open.is_empty());
}

// An unchecked box is a promise: the password lives for this run only, and a new session asks again.
#[test]
fn an_unchecked_save_keeps_the_password_for_the_session_only() {
    let dir = TempDir::new("save-unchecked");
    let (mut app, workers) = vault_app(&dir, 4803);

    let events = connect_typing(&mut app, &workers, 4803, false);
    opened(&mut app, &events);
    app.disconnect_link(4803);
    app.apply_tree_action(TreeAction::Connect(4803));

    assert!(app.password_prompt.is_none(), "the session copy answers");
    assert_eq!(in_vault(&dir, 4803), None);
    let (mut fresh, _workers) = vault_app(&dir, 4803);
    fresh.apply_tree_action(TreeAction::Connect(4803));
    assert!(fresh.password_prompt.is_some(), "a new session asks again");
}

// The session store has nowhere to save to: a checkbox there promises something that never happens.
#[test]
fn the_session_store_offers_no_save_checkbox_and_a_vault_does() {
    let dir = TempDir::new("save-offer");
    let (mut app, _workers) = app_on(chosen_store(&dir, &[4804], SecretStore::Session));
    app.apply_tree_action(TreeAction::Connect(4804));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    assert!(harness.query_by_label_contains(SAVE_IN).is_none());

    let (mut app, _workers) = vault_app(&TempDir::new("save-offer-vault"), 4805);
    app.apply_tree_action(TreeAction::Connect(4805));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    assert!(toggled(&harness, "Save in Osprey vault"));
}

// Unlocking once must be enough: a modal on every profile of the session makes the owner type the
// master password again and again.
#[test]
fn three_profiles_in_a_row_unlock_the_vault_once() {
    let dir = TempDir::new("unlock-once");
    let store = chosen_store(&dir, &[4806, 4807, 4808], SecretStore::Vault);
    vault_with(&dir, &[(4806, "a"), (4807, "b"), (4808, "c")]);
    let (mut app, _workers) = app_on(store);

    app.apply_tree_action(TreeAction::Connect(4806));
    assert!(app.secrets.unlock.is_some(), "the first one asks");
    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    for id in [4807, 4808] {
        app.apply_tree_action(TreeAction::Connect(id));
        assert!(app.secrets.unlock.is_none(), "profile {id} asks nothing");
    }
}

/// A harness showing the password prompt of profile `id` in a vault app, `password` typed.
fn vault_prompt(dir: &TempDir, id: i64) -> egui_kittest::Harness<'static, App> {
    let (mut app, _workers) = vault_app(dir, id);
    app.apply_tree_action(TreeAction::Connect(id));
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_accessibility_check(false)
        .with_context_setup(theme::install)
        .build_eframe(|_| app);
    harness.run_steps(3);
    harness.event(egui::Event::Text("secret".to_owned()));
    harness.run_steps(2);
    harness
}

// A checkbox not wired to the answer saves against the user's choice or never saves.
#[test]
fn the_save_checkbox_decides_whether_the_prompt_asks_for_a_save() {
    let dir = TempDir::new("save-checkbox");
    let mut checked = vault_prompt(&dir, 4809);
    checked
        .get_by_label(crate::ui::password_prompt::CONNECT)
        .click();
    checked.run_steps(3);
    assert!(checked.state().save_when_open.contains(&4809));

    let mut unchecked = vault_prompt(&dir, 4810);
    unchecked.get_by_label("Save in Osprey vault").click();
    unchecked.run_steps(2);
    unchecked
        .get_by_label(crate::ui::password_prompt::CONNECT)
        .click();
    unchecked.run_steps(3);
    assert!(unchecked.state().save_when_open.is_empty());
}

// A vault locked between prompt and connect must unlock once and then still take the password.
#[test]
fn a_vault_locked_when_the_connection_opens_is_unlocked_once_and_then_written() {
    let dir = TempDir::new("save-locked");
    let (mut app, workers) = vault_app(&dir, 4811);
    let events = connect_typing(&mut app, &workers, 4811, true);
    app.secrets.vault = None;

    opened(&mut app, &events);
    assert!(app.secrets.unlock.is_some(), "the unlock modal asks");
    app.answer_unlock(UnlockAction::Unlock(master(MASTER_PASSWORD)));
    finish_derive(&mut app);

    assert_eq!(in_vault(&dir, 4811).as_deref(), Some("secret"));
    assert!(app.secrets.unlock.is_none());
    assert!(!app.links.is_empty(), "the connection stays open");
}
