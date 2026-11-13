//! Where the app keeps profile passwords: the store the user chose (OS keychain, Osprey vault or
//! this session only), the dialogs that choose and unlock it, and moving passwords between stores.
//! The rest of the app reads, writes and erases passwords through [`App::read_password`],
//! [`App::write_password`] and [`App::erase_password`] without knowing which store is behind them.

use std::path::PathBuf;

use zeroize::{Zeroize, Zeroizing};

use super::App;
use crate::store::db::Store;
use crate::store::profiles::{Auth, Profile};
use crate::store::secrets::{self, SecretError, profile_account};
use crate::store::settings::SecretStore;
use crate::store::vault::{self, Cost, VAULT_FILE, Vault};
use crate::ui::password_prompt::{NO_KEYCHAIN, SESSION_ONLY};
use crate::ui::unlock::{ChangeAction, ChangeMaster, Unlock, UnlockAction};
use crate::ui::welcome::{Welcome, WelcomeAction};

/// Said by the password prompt of a profile the vault holds no password for.
pub(super) const NOT_IN_VAULT: &str =
    "Not in the vault: kept for this session; edit the profile to save it there";

/// Said after the vault was reset.
pub(super) const VAULT_RESET: &str =
    "The vault was deleted: profiles will ask their passwords again";

/// Said when the vault is chosen but there is no data folder to keep it in.
const NO_VAULT_DIR: &str = "vault: the store is not a file, so there is no folder for a vault";

/// The password store of the app and the dialogs around it.
pub(super) struct Secrets {
    /// Where passwords are kept.
    pub(super) store: SecretStore,
    /// The vault file, next to the store file; None for a store in memory.
    pub(super) vault_path: Option<PathBuf>,
    /// The vault once unlocked in this session.
    pub(super) vault: Option<Vault>,
    /// The Argon2id cost of a vault the app creates.
    pub(super) cost: Cost,
    /// Profiles whose vault entry goes once the vault is unlocked: deleted while it was locked.
    pub(super) erase_on_unlock: Vec<i64>,
    /// Whether this system has a usable OS keychain; the welcome dialog shows the answer.
    pub(super) os_probe: fn() -> Result<(), SecretError>,
    /// The password storage dialog, while it is open.
    pub(super) welcome: Option<Welcome>,
    /// The unlock modal and what waits for the vault, while it is open.
    pub(super) unlock: Option<(Unlock, AfterUnlock)>,
    /// The change of the master password, while its modal is open.
    pub(super) change_master: Option<ChangeMaster>,
}

impl Secrets {
    /// The choice `store` holds (the OS keychain until one is made), and a vault beside its file.
    /// A store that is not the file on disk keeps the OS keychain and has no vault.
    pub(super) fn new(store: Option<&Store>, store_error: bool) -> Self {
        let (chosen, dir) = match store {
            Some(store) if !store_error => (
                store
                    .secret_store()
                    .ok()
                    .flatten()
                    .unwrap_or(SecretStore::Os),
                store.dir(),
            ),
            _ => (SecretStore::Os, None),
        };
        Self {
            store: chosen,
            vault_path: dir.map(|dir| dir.join(VAULT_FILE)),
            vault: None,
            cost: Cost::STANDARD,
            erase_on_unlock: Vec::new(),
            os_probe: secrets::os_status,
            welcome: None,
            unlock: None,
            change_master: None,
        }
    }

    /// Whether passwords live in a vault that is not unlocked yet.
    fn locked(&self) -> bool {
        self.store == SecretStore::Vault && self.vault.is_none()
    }
}

/// What waits for the vault to be unlocked.
pub(super) enum AfterUnlock {
    /// Connect this profile.
    Connect(Profile),
    /// Store this password for this profile.
    Save(i64, Zeroizing<String>),
    /// Move every password to this store, with the master password of a vault it opens.
    Switch(SecretStore, Option<Zeroizing<String>>),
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

impl App {
    /// The password of profile `id` from the chosen store.
    pub(super) fn read_password(&mut self, id: i64) -> Lookup {
        match self.secrets.store {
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
                Some(vault) => match vault.password(&profile_account(id)) {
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

    /// Stores `password` for profile `id` in the chosen store; a locked vault asks to be unlocked
    /// first and stores it then. The error is what the user is told.
    pub(super) fn write_password(&mut self, id: i64, password: String) -> Result<(), String> {
        let password = Zeroizing::new(password);
        match self.secrets.store {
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
                    .store(&[(profile_account(id), password.to_string())])
                    .map_err(|error| format!("Password not stored: {error}")),
            },
        }
    }

    /// Removes the password of profile `id` from the chosen store; a locked vault loses it once it
    /// is unlocked.
    pub(super) fn erase_password(&mut self, id: i64) -> Result<(), String> {
        self.session_passwords.remove(&id);
        match self.secrets.store {
            SecretStore::Os => (self.keychain.delete_password)(id).map_err(|e| e.to_string()),
            SecretStore::Session => Ok(()),
            SecretStore::Vault => match &self.secrets.vault {
                None => {
                    self.secrets.erase_on_unlock.push(id);
                    Ok(())
                }
                Some(vault) => vault
                    .remove(&[profile_account(id)])
                    .map_err(|error| error.to_string()),
            },
        }
    }

    /// Opens the password storage dialog when no store was chosen yet: the first start, also for
    /// users who saved profiles before there was a choice. A store that is not a file on disk
    /// cannot keep the choice, so it asks nothing.
    pub(super) fn welcome_if_unchosen(&mut self) {
        let unchosen = self.store_error.is_none()
            && self.store.as_ref().is_some_and(|store| {
                store.dir().is_some() && matches!(store.secret_store(), Ok(None))
            });
        if unchosen {
            self.open_welcome(None);
        }
    }

    /// Opens the password storage dialog with `current` selected; None is the first start.
    pub(super) fn open_welcome(&mut self, current: Option<SecretStore>) {
        let os = (self.secrets.os_probe)().map_err(|error| error.to_string());
        let path = self.secrets.vault_path.as_deref();
        self.secrets.welcome = Some(Welcome::new(
            os,
            current,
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
    /// and carries out what the user answered.
    pub(super) fn show_secret_dialogs(&mut self, ctx: &egui::Context) {
        if let Some(answer) = self.secrets.welcome.as_mut().and_then(|w| w.show(ctx)) {
            self.answer_welcome(answer);
        }
        if let Some(answer) = self.secrets.unlock.as_mut().and_then(|(u, _)| u.show(ctx)) {
            self.answer_unlock(answer);
        }
        if let Some(answer) = self
            .secrets
            .change_master
            .as_mut()
            .and_then(|c| c.show(ctx))
        {
            self.answer_change_master(answer);
        }
    }

    /// Carries out the answer to the password storage dialog: moves the passwords to the chosen
    /// store, or keeps the dialog open saying why it could not.
    pub(super) fn answer_welcome(&mut self, answer: WelcomeAction) {
        let WelcomeAction::Choose(to, master) = answer else {
            self.secrets.welcome = None;
            return;
        };
        let chosen = self
            .store
            .as_ref()
            .and_then(|s| s.secret_store().ok().flatten());
        // On first start the passwords saved so far are in the OS keychain, if it works here.
        let from = chosen.or_else(|| (self.secrets.os_probe)().ok().map(|()| SecretStore::Os));
        if from == Some(SecretStore::Vault) && to != SecretStore::Vault && self.secrets.locked() {
            self.secrets.welcome = None;
            self.ask_unlock(AfterUnlock::Switch(to, master));
            return;
        }
        match self.switch_store(from, to, master) {
            Ok(()) => self.secrets.welcome = None,
            Err(error) => {
                if let Some(welcome) = self.secrets.welcome.as_mut() {
                    welcome.fail(error);
                }
            }
        }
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
                let opened = if vault::exists(&path) {
                    Vault::unlock(&path, &master)
                } else {
                    Vault::create(&path, &master, self.secrets.cost)
                };
                match opened {
                    Ok(vault) => self.unlocked(vault),
                    Err(error) => {
                        if let Some((unlock, _)) = self.secrets.unlock.as_mut() {
                            unlock.fail(error.to_string());
                        }
                    }
                }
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
            .map(profile_account)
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
        match then {
            AfterUnlock::Connect(profile) => self.connect(profile),
            AfterUnlock::Save(id, password) => {
                if let Err(error) = self.write_password(id, password.to_string()) {
                    self.profile_error = Some(error);
                }
            }
            AfterUnlock::Switch(to, master) => {
                if let Err(error) = self.switch_store(Some(SecretStore::Vault), to, master) {
                    self.profile_error = Some(error);
                }
            }
        }
    }

    /// Carries out the answer to the change of the master password.
    pub(super) fn answer_change_master(&mut self, answer: ChangeAction) {
        let ChangeAction::Change { current, new } = answer else {
            self.secrets.change_master = None;
            return;
        };
        let Some(path) = self.secrets.vault_path.clone() else {
            self.secrets.change_master = None;
            return;
        };
        let changed = Vault::unlock(&path, &current).and_then(|mut vault| {
            vault.change_master(&new)?;
            Ok(vault)
        });
        match changed {
            Ok(vault) => {
                self.secrets.vault = Some(vault);
                self.secrets.change_master = None;
            }
            Err(error) => {
                if let Some(change) = self.secrets.change_master.as_mut() {
                    change.fail(error.to_string());
                }
            }
        }
    }

    /// Moves every saved password from store `from` (None: nothing saved yet) to `to`, then makes
    /// `to` the store. The old store loses its passwords only after all of them were written and
    /// the choice stored; a failure leaves it as it was and names the profile that failed.
    pub(super) fn switch_store(
        &mut self,
        from: Option<SecretStore>,
        to: SecretStore,
        master: Option<Zeroizing<String>>,
    ) -> Result<(), String> {
        let Some(store) = self.store.as_ref() else {
            return Err(self.store_error.clone().unwrap_or_default());
        };
        let profiles = store.profiles().map_err(|error| error.to_string())?;
        let target = match (to, from) {
            (SecretStore::Vault, Some(SecretStore::Vault)) => None,
            (SecretStore::Vault, _) => Some(self.open_target_vault(master)?),
            _ => None,
        };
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
        self.secrets.store = to;
        self.settings.secret_store = Some(to);
        Ok(())
    }

    /// The vault a switch moves passwords into: the existing file opened with `master`, or a new
    /// one sealed with it.
    fn open_target_vault(&self, master: Option<Zeroizing<String>>) -> Result<Vault, String> {
        let path = self.secrets.vault_path.as_deref().ok_or(NO_VAULT_DIR)?;
        let master = master.ok_or("vault: no master password")?;
        let opened = if vault::exists(path) {
            Vault::unlock(path, &master)
        } else {
            Vault::create(path, &master, self.secrets.cost)
        };
        opened.map_err(|error| error.to_string())
    }

    /// Every password `from` holds for a profile that signs in with one.
    fn collect(&self, from: SecretStore, profiles: &[Profile]) -> Result<Vec<Moving>, String> {
        let mut moving = Vec::new();
        for profile in profiles.iter().filter(|p| p.auth != Auth::None) {
            let Some(id) = profile.id else { continue };
            let read = match from {
                SecretStore::Os => (self.keychain.password)(id).map_err(|e| e.to_string()),
                SecretStore::Session => Ok(self.session_passwords.get(&id).cloned()),
                SecretStore::Vault => match &self.secrets.vault {
                    Some(vault) => vault
                        .password(&profile_account(id))
                        .map_err(|e| e.to_string()),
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
                let entries: Vec<(String, String)> = moving
                    .iter()
                    .map(|m| (profile_account(m.id), m.password.to_string()))
                    .collect();
                let written = vault.store(&entries).map_err(|error| error.to_string());
                for (_, mut password) in entries {
                    password.zeroize();
                }
                written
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
                    let _ = vault.remove(&ids.map(profile_account).collect::<Vec<_>>());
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
    fn drop_moved(&mut self, from: SecretStore, moving: &[Moving]) -> Result<(), String> {
        match from {
            SecretStore::Vault => match &self.secrets.vault {
                Some(vault) => vault
                    .remove(
                        &moving
                            .iter()
                            .map(|m| profile_account(m.id))
                            .collect::<Vec<_>>(),
                    )
                    .map_err(|error| error.to_string()),
                None => Ok(()),
            },
            SecretStore::Os => {
                let mut first = Ok(());
                for m in moving {
                    if let Err(error) = (self.keychain.delete_password)(m.id) {
                        first = first.and(Err(format!("{}: {error}", m.name)));
                    }
                }
                first
            }
            SecretStore::Session => Ok(()),
        }
    }
}
