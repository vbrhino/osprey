//! Where the app keeps profile passwords: the store the user chose (OS keychain, Osprey vault or
//! this session only), the dialogs that choose and unlock it, and moving passwords between stores.
//! The rest of the app reads, writes and erases passwords through [`App::read_password`],
//! [`App::write_password`] and [`App::erase_password`] without knowing which store is behind them.
//! Deriving a vault key takes long, so it runs on a thread of its own; the dialogs wait for it.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use zeroize::Zeroizing;

use super::App;
use crate::store::db::Store;
use crate::store::profiles::{Auth, Profile};
use crate::store::secrets::{self, SecretError, account};
use crate::store::settings::SecretStore;
use crate::store::vault::{self, Cost, VAULT_FILE, Vault, VaultError};
use crate::ui::password_prompt::{NO_KEYCHAIN, SESSION_ONLY};
use crate::ui::unlock::{ChangeAction, ChangeMaster, Unlock, UnlockAction};
use crate::ui::welcome::{Welcome, WelcomeAction};

/// Said by the password prompt of a profile the vault holds no password for.
pub(super) const NOT_IN_VAULT: &str = "Not in the vault: kept for this session";

/// Said after the vault was reset.
pub(super) const VAULT_RESET: &str =
    "The vault was deleted: profiles will ask their passwords again";

/// Said when the vault is chosen but there is no data folder to keep it in.
const NO_VAULT_DIR: &str = "vault: the store is not a file, so there is no folder for a vault";

/// Said when the thread deriving the key ended without an answer.
const DERIVE_STOPPED: &str = "vault: the key derivation stopped";

/// The password store of the app and the dialogs around it.
pub(super) struct Secrets {
    /// Where passwords are kept; None until the user chose, which reads as the OS keychain.
    pub(super) store: Option<SecretStore>,
    /// The vault file, next to the store file; None for a store in memory or not on disk.
    pub(super) vault_path: Option<PathBuf>,
    /// The vault once unlocked in this session.
    pub(super) vault: Option<Vault>,
    /// The Argon2id cost of a vault the app creates.
    pub(super) cost: Cost,
    /// Profiles whose vault entry goes once the vault is unlocked: deleted while it was locked.
    pub(super) erase_on_unlock: Vec<i64>,
    /// Whether this system has a usable OS keychain; the welcome dialog shows the answer.
    pub(super) os_probe: fn() -> Result<(), SecretError>,
    /// The first-start dialog opens on the next frame; the probe runs only then.
    pub(super) welcome_due: bool,
    /// The password storage dialog, while it is open.
    pub(super) welcome: Option<Welcome>,
    /// The unlock modal and what waits for the vault, while it is open.
    pub(super) unlock: Option<(Unlock, AfterUnlock)>,
    /// The change of the master password, while its modal is open.
    pub(super) change_master: Option<ChangeMaster>,
    /// The key derivation running now, if any.
    pub(super) job: Option<VaultJob>,
    /// The window, asked to repaint when a derivation ends; known after the first frame.
    ctx: Option<egui::Context>,
}

impl Secrets {
    /// The choice `store` holds and a vault beside its file. A store that is not the file on disk
    /// has no choice and no vault.
    pub(super) fn new(store: Option<&Store>, store_error: bool) -> Self {
        let (chosen, dir) = match store {
            Some(store) if !store_error => (store.secret_store().ok().flatten(), store.dir()),
            _ => (None, None),
        };
        Self {
            store: chosen,
            vault_path: dir.map(|dir| dir.join(VAULT_FILE)),
            vault: None,
            cost: Cost::STANDARD,
            erase_on_unlock: Vec::new(),
            os_probe: secrets::os_status,
            welcome_due: false,
            welcome: None,
            unlock: None,
            change_master: None,
            job: None,
            ctx: None,
        }
    }

    /// The store passwords go to: the choice, else the OS keychain.
    pub(super) fn chosen(&self) -> SecretStore {
        self.store.unwrap_or(SecretStore::Os)
    }

    /// Whether passwords live in a vault that is not unlocked yet.
    pub(super) fn locked(&self) -> bool {
        self.chosen() == SecretStore::Vault && self.vault.is_none()
    }
}

/// What waits for the vault to be unlocked.
pub(super) enum AfterUnlock {
    /// Connect this profile; boxed, the only variant carrying one.
    Connect(Box<Profile>),
    /// Store this password for this profile.
    Save(i64, Zeroizing<String>),
    /// Move every password out of the vault to this store.
    Switch(SecretStore),
    /// Export these profiles with their passwords sealed with this export password.
    Export(Vec<i64>, Zeroizing<String>),
    /// Save the profiles of the open import dialog with their passwords.
    Import,
}

/// A key derivation running on its own thread, and what its vault is for.
pub(super) struct VaultJob {
    result: Receiver<Result<Vault, VaultError>>,
    purpose: Purpose,
}

/// What a derived vault is for.
enum Purpose {
    /// The unlock modal: keep it and do what waited.
    Unlock,
    /// The password storage dialog: move the passwords from `from` into it.
    Switch { from: Option<SecretStore> },
    /// The change of the master password: it replaces the vault of the session.
    ChangeMaster,
}

/// What a password read found.
pub(super) enum Lookup {
    /// The stored password; None when the store holds none.
    Found(Option<String>),
    /// Ask the user, saying `note`; `error` is why the store could not answer.
    Ask {
        note: &'static str,
        error: Option<String>,
    },
    /// The vault is locked: unlock it first.
    Locked,
}

/// A password moving to another store: its profile, by id and name, and the password.
struct Moving {
    id: i64,
    name: String,
    password: Zeroizing<String>,
}

/// The vault at `path` opened with `master`, or a new one sealed with it when there is no file.
fn open_or_create(path: &Path, master: &str, cost: Cost) -> Result<Vault, VaultError> {
    if vault::exists(path) {
        Vault::unlock(path, master)
    } else {
        Vault::create(path, master, cost)
    }
}

impl App {
    /// The password of profile `id` from the chosen store.
    pub(super) fn read_password(&self, id: i64) -> Lookup {
        match self.secrets.chosen() {
            SecretStore::Os => match (self.keychain.password)(id) {
                Ok(password) => Lookup::Found(password),
                Err(error) => Lookup::Ask {
                    note: NO_KEYCHAIN,
                    error: Some(error.to_string()),
                },
            },
            SecretStore::Session => Lookup::Ask {
                note: SESSION_ONLY,
                error: None,
            },
            SecretStore::Vault => match &self.secrets.vault {
                None => Lookup::Locked,
                Some(vault) => match vault.password(&account(id)) {
                    Ok(Some(password)) => Lookup::Found(Some(password)),
                    Ok(None) => Lookup::Ask {
                        note: NOT_IN_VAULT,
                        error: None,
                    },
                    Err(error) => Lookup::Ask {
                        note: SESSION_ONLY,
                        error: Some(error.to_string()),
                    },
                },
            },
        }
    }

    /// The name of the store the password prompt offers to save in; None for the session store.
    pub(super) fn save_offer(&self) -> Option<&'static str> {
        match self.secrets.chosen() {
            SecretStore::Os => Some("OS keychain"),
            SecretStore::Vault => Some("Osprey vault"),
            SecretStore::Session => None,
        }
    }

    /// Stores `password` for profile `id` in the chosen store; a locked vault asks to be unlocked
    /// first and stores it then. The error is what the user is told.
    pub(super) fn write_password(&mut self, id: i64, password: String) -> Result<(), String> {
        let password = Zeroizing::new(password);
        match self.secrets.chosen() {
            SecretStore::Os => (self.keychain.set_password)(id, &password)
                .map_err(|_| super::connection::PASSWORD_NOT_STORED.to_owned()),
            SecretStore::Session => {
                self.session_passwords.insert(id, password.to_string());
                Ok(())
            }
            SecretStore::Vault => match &self.secrets.vault {
                None => {
                    self.ask_unlock(AfterUnlock::Save(id, password));
                    Ok(())
                }
                Some(vault) => vault
                    .store(&[(&account(id), &password)])
                    .map_err(|error| format!("Password not stored: {error}")),
            },
        }
    }

    /// Removes the password of profile `id` from the chosen store; a locked vault loses it once it
    /// is unlocked.
    pub(super) fn erase_password(&mut self, id: i64) -> Result<(), String> {
        self.session_passwords.remove(&id);
        match self.secrets.chosen() {
            SecretStore::Os => (self.keychain.delete_password)(id).map_err(|e| e.to_string()),
            SecretStore::Session => Ok(()),
            SecretStore::Vault => match &self.secrets.vault {
                None => {
                    self.secrets.erase_on_unlock.push(id);
                    Ok(())
                }
                Some(vault) => vault
                    .remove(&[account(id)])
                    .map_err(|error| error.to_string()),
            },
        }
    }

    /// Opens the password storage dialog on the next frame when no store was chosen yet: the first
    /// start, also for users who saved profiles before there was a choice. A store that is not a
    /// file on disk cannot keep the choice, so it asks nothing.
    pub(super) fn welcome_if_unchosen(&mut self) {
        self.secrets.welcome_due =
            self.secrets.store.is_none() && self.secrets.vault_path.is_some();
    }

    /// Opens the password storage dialog with the current choice selected (none on first start).
    pub(super) fn open_welcome(&mut self) {
        let os = (self.secrets.os_probe)().map_err(|error| error.to_string());
        let path = self.secrets.vault_path.as_deref();
        self.secrets.welcome = Some(Welcome::new(
            os,
            self.secrets.store,
            path.is_some(),
            path.is_some_and(vault::exists),
        ));
    }

    /// Opens the modal that asks the master password, with `then` waiting for it.
    pub(super) fn ask_unlock(&mut self, then: AfterUnlock) {
        let Some(path) = self.secrets.vault_path.as_deref() else {
            self.profile_error = Some(NO_VAULT_DIR.to_owned());
            return;
        };
        self.secrets.unlock = Some((Unlock::new(!vault::exists(path)), then));
    }

    /// Draws the password storage dialog, the unlock modal and the change of the master password,
    /// takes in a finished key derivation, and carries out what the user answered.
    pub(super) fn show_secret_dialogs(&mut self, ctx: &egui::Context) {
        self.secrets.ctx = Some(ctx.clone());
        if std::mem::take(&mut self.secrets.welcome_due) {
            self.open_welcome();
        }
        self.poll_vault_job();
        let busy = self.secrets.job.is_some();
        if let Some(answer) = self
            .secrets
            .welcome
            .as_mut()
            .and_then(|w| w.show(ctx, busy))
        {
            self.answer_welcome(answer);
        }
        if let Some(answer) = self
            .secrets
            .unlock
            .as_mut()
            .and_then(|(u, _)| u.show(ctx, busy))
        {
            self.answer_unlock(answer);
        }
        if let Some(answer) = self
            .secrets
            .change_master
            .as_mut()
            .and_then(|c| c.show(ctx, busy))
        {
            self.answer_change_master(answer);
        }
    }

    /// Runs `derive` on a thread of its own for `purpose`; its vault is taken in by
    /// [`App::poll_vault_job`].
    fn derive(
        &mut self,
        purpose: Purpose,
        derive: impl FnOnce() -> Result<Vault, VaultError> + Send + 'static,
    ) {
        let (sender, result) = mpsc::channel();
        let ctx = self.secrets.ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(derive());
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        });
        self.secrets.job = Some(VaultJob { result, purpose });
    }

    /// Takes in the vault of a key derivation that has finished, and does what it was for.
    pub(super) fn poll_vault_job(&mut self) {
        let Some(job) = self.secrets.job.take() else {
            return;
        };
        let derived = match job.result.try_recv() {
            Ok(derived) => derived,
            Err(TryRecvError::Empty) => {
                self.secrets.job = Some(job);
                return;
            }
            Err(TryRecvError::Disconnected) => Err(VaultError::Io(DERIVE_STOPPED.to_owned())),
        };
        match (job.purpose, derived) {
            (Purpose::Unlock, Ok(vault)) => self.unlocked(vault),
            (Purpose::Unlock, Err(error)) => {
                if let Some((unlock, _)) = self.secrets.unlock.as_mut() {
                    unlock.fail(error.to_string());
                }
            }
            (Purpose::Switch { from }, derived) => {
                let to = SecretStore::Vault;
                let switched = derived
                    .map_err(|error| error.to_string())
                    .and_then(|vault| self.switch_store(from, to, Some(vault)));
                self.switched(switched);
            }
            (Purpose::ChangeMaster, Ok(vault)) => {
                self.secrets.vault = Some(vault);
                self.secrets.change_master = None;
            }
            (Purpose::ChangeMaster, Err(error)) => {
                if let Some(change) = self.secrets.change_master.as_mut() {
                    change.fail(error.to_string());
                }
            }
        }
    }

    /// Closes the password storage dialog after a switch, or shows why it failed.
    fn switched(&mut self, switched: Result<(), String>) {
        match (switched, self.secrets.welcome.as_mut()) {
            (Ok(()), _) => self.secrets.welcome = None,
            (Err(error), Some(welcome)) => welcome.fail(error),
            (Err(error), None) => self.profile_error = Some(error),
        }
    }

    /// Carries out the answer to the password storage dialog: moves the passwords to the chosen
    /// store, or keeps the dialog open saying why it could not.
    pub(super) fn answer_welcome(&mut self, answer: WelcomeAction) {
        let WelcomeAction::Choose(to, master) = answer else {
            self.secrets.welcome = None;
            return;
        };
        // On first start the passwords saved so far are in the OS keychain, if it works here.
        let from = self
            .secrets
            .store
            .or_else(|| (self.secrets.os_probe)().ok().map(|()| SecretStore::Os));
        let vault_from = from == Some(SecretStore::Vault);
        if vault_from && to != SecretStore::Vault && self.secrets.locked() {
            self.secrets.welcome = None;
            self.ask_unlock(AfterUnlock::Switch(to));
            return;
        }
        if to == SecretStore::Vault && !vault_from {
            let (Some(path), Some(master)) = (self.secrets.vault_path.clone(), master) else {
                self.switched(Err(NO_VAULT_DIR.to_owned()));
                return;
            };
            let cost = self.secrets.cost;
            self.derive(Purpose::Switch { from }, move || {
                open_or_create(&path, &master, cost)
            });
            return;
        }
        let switched = self.switch_store(from, to, None);
        self.switched(switched);
    }

    /// Carries out the answer to the unlock modal: opens or creates the vault and does what waited
    /// for it, deletes the vault after the confirm, or drops what waited.
    pub(super) fn answer_unlock(&mut self, answer: UnlockAction) {
        let Some(path) = self.secrets.vault_path.clone() else {
            self.secrets.unlock = None;
            return;
        };
        match answer {
            UnlockAction::Cancel => self.secrets.unlock = None,
            UnlockAction::Reset => {
                if let Err(error) = vault::reset(&path) {
                    if let Some((unlock, _)) = self.secrets.unlock.as_mut() {
                        unlock.fail(error.to_string());
                    }
                    return;
                }
                self.secrets.vault = None;
                self.secrets.erase_on_unlock.clear();
                self.profile_error = Some(VAULT_RESET.to_owned());
                if let Some((unlock, _)) = self.secrets.unlock.as_mut() {
                    *unlock = Unlock::new(true);
                }
            }
            UnlockAction::Unlock(master) => {
                let cost = self.secrets.cost;
                self.derive(Purpose::Unlock, move || {
                    open_or_create(&path, &master, cost)
                });
            }
        }
    }

    /// Keeps the vault for the session, removes the entries deleted while it was locked, and does
    /// what waited for it.
    fn unlocked(&mut self, vault: Vault) {
        let erase: Vec<String> = self
            .secrets
            .erase_on_unlock
            .drain(..)
            .map(account)
            .collect();
        if !erase.is_empty()
            && let Err(error) = vault.remove(&erase)
        {
            self.profile_error = Some(error.to_string());
        }
        self.secrets.vault = Some(vault);
        let Some((_, then)) = self.secrets.unlock.take() else {
            return;
        };
        let done = match then {
            AfterUnlock::Connect(profile) => {
                self.connect(*profile);
                Ok(())
            }
            AfterUnlock::Save(id, password) => self.write_password(id, password.to_string()),
            AfterUnlock::Switch(to) => self.switch_store(Some(SecretStore::Vault), to, None),
            AfterUnlock::Export(ids, password) => {
                self.write_profiles_file(ids, Some(password));
                Ok(())
            }
            AfterUnlock::Import => self.finish_import(),
        };
        if let Err(error) = done {
            self.profile_error = Some(error);
        }
    }

    /// Carries out the answer to the change of the master password: the current one opens the
    /// vault, the new one seals it, on a thread of its own.
    pub(super) fn answer_change_master(&mut self, answer: ChangeAction) {
        let (ChangeAction::Change { current, new }, Some(path)) =
            (answer, self.secrets.vault_path.clone())
        else {
            self.secrets.change_master = None;
            return;
        };
        self.derive(Purpose::ChangeMaster, move || {
            let mut vault = Vault::unlock(&path, &current)?;
            vault.change_master(&new)?;
            Ok(vault)
        });
    }

    /// Moves every saved password from store `from` (None: nothing saved yet) to `to`, then makes
    /// `to` the store. `target` is the opened vault when `to` is a vault the passwords were not in.
    /// The old store loses its passwords only after all of them were written and the choice
    /// stored; a failure leaves it as it was and names the profile that failed.
    pub(super) fn switch_store(
        &mut self,
        from: Option<SecretStore>,
        to: SecretStore,
        target: Option<Vault>,
    ) -> Result<(), String> {
        let Some(store) = self.store.as_ref() else {
            return Err(self.store_error.clone().unwrap_or_default());
        };
        let profiles = store.profiles().map_err(|error| error.to_string())?;
        let moving = match from {
            Some(from) if from != to => self.collect(from, &profiles)?,
            _ => Vec::new(),
        };
        self.put(to, target.as_ref(), &moving)?;
        let chosen = self
            .store
            .as_ref()
            .map(|store| store.set_secret_store(to))
            .transpose();
        if let Err(error) = chosen {
            self.undo_put(to, target.as_ref(), &moving);
            return Err(error.to_string());
        }
        if let Some(from) = from.filter(|from| *from != to)
            && let Err(error) = self.drop_moved(from, &moving)
        {
            self.profile_error = Some(format!("the old store kept a password: {error}"));
        }
        if to == SecretStore::Vault {
            if let Some(vault) = target {
                self.secrets.vault = Some(vault);
            }
        } else {
            self.secrets.vault = None;
        }
        self.secrets.store = Some(to);
        self.settings.secret_store = Some(to);
        Ok(())
    }

    /// Every password `from` holds for a profile that signs in with one.
    fn collect(&self, from: SecretStore, profiles: &[Profile]) -> Result<Vec<Moving>, String> {
        let mut moving = Vec::new();
        for profile in profiles.iter().filter(|p| p.cfg.auth != Auth::None) {
            let Some(id) = profile.id else { continue };
            let read = match from {
                SecretStore::Os => (self.keychain.password)(id).map_err(|e| e.to_string()),
                SecretStore::Session => Ok(self.session_passwords.get(&id).cloned()),
                SecretStore::Vault => match &self.secrets.vault {
                    Some(vault) => vault.password(&account(id)).map_err(|e| e.to_string()),
                    None => Err("the vault is locked".to_owned()),
                },
            };
            match read {
                Ok(Some(password)) => moving.push(Moving {
                    id,
                    name: profile.name.clone(),
                    password: Zeroizing::new(password),
                }),
                Ok(None) => {}
                Err(error) => return Err(format!("{}: {error}", profile.name)),
            }
        }
        Ok(moving)
    }

    /// Writes every moving password to `to`: a vault in one write, the keychain one by one, taking
    /// back what it wrote when one fails.
    fn put(
        &mut self,
        to: SecretStore,
        target: Option<&Vault>,
        moving: &[Moving],
    ) -> Result<(), String> {
        if moving.is_empty() {
            return Ok(());
        }
        match to {
            SecretStore::Vault => {
                let vault = target.or(self.secrets.vault.as_ref()).ok_or(NO_VAULT_DIR)?;
                let accounts: Vec<String> = moving.iter().map(|m| account(m.id)).collect();
                let entries: Vec<(&str, &str)> = accounts
                    .iter()
                    .zip(moving)
                    .map(|(account, m)| (account.as_str(), m.password.as_str()))
                    .collect();
                vault.store(&entries).map_err(|error| error.to_string())
            }
            SecretStore::Os => {
                for (done, m) in moving.iter().enumerate() {
                    if let Err(error) = (self.keychain.set_password)(m.id, &m.password) {
                        for written in &moving[..done] {
                            let _ = (self.keychain.delete_password)(written.id);
                        }
                        return Err(format!("{}: {error}", m.name));
                    }
                }
                Ok(())
            }
            SecretStore::Session => {
                for m in moving {
                    self.session_passwords.insert(m.id, m.password.to_string());
                }
                Ok(())
            }
        }
    }

    /// Takes back what [`App::put`] wrote to `to`.
    fn undo_put(&mut self, to: SecretStore, target: Option<&Vault>, moving: &[Moving]) {
        let ids = moving.iter().map(|m| m.id);
        match to {
            SecretStore::Vault => {
                if let Some(vault) = target.or(self.secrets.vault.as_ref()) {
                    let _ = vault.remove(&ids.map(account).collect::<Vec<_>>());
                }
            }
            SecretStore::Os => {
                for id in ids {
                    let _ = (self.keychain.delete_password)(id);
                }
            }
            SecretStore::Session => {
                for id in ids {
                    self.session_passwords.remove(&id);
                }
            }
        }
    }

    /// Removes the moved passwords from the store they left; the first failure is reported after
    /// the others were removed.
    fn drop_moved(&self, from: SecretStore, moving: &[Moving]) -> Result<(), String> {
        match from {
            SecretStore::Vault => match &self.secrets.vault {
                Some(vault) => vault
                    .remove(&moving.iter().map(|m| account(m.id)).collect::<Vec<_>>())
                    .map_err(|error| error.to_string()),
                None => Ok(()),
            },
            SecretStore::Os => {
                let mut first = Ok(());
                for m in moving {
                    if let Err(error) = (self.keychain.delete_password)(m.id)
                        && first.is_ok()
                    {
                        first = Err(format!("{}: {error}", m.name));
                    }
                }
                first
            }
            SecretStore::Session => Ok(()),
        }
    }
}
