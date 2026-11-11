//! The saved connections: what the connection manager asks the store and the keychain for.

use super::App;
use crate::db::catalog::Node;
use crate::db::protocol::Command;
use crate::store::db::Store;
use crate::store::profiles::Profile;

/// Shown when a keychain write would land on another store's profile: an in-memory store numbers
/// its profiles from 1 again, and the keychain account of id 1 belongs to the store on disk.
pub(super) const PASSWORD_NOT_TOUCHED: &str =
    "the password is not touched: the store is not the file on disk";

impl App {
    /// Asks the tree for the databases of the server it is on; the tree marks that node loading,
    /// so a connection costs one catalog query however long it stays open.
    pub(super) fn request_databases(&mut self) {
        if let Some(command) = self.link.explorer.request(Node::Databases) {
            self.send(command);
        }
    }
    /// Opens the connection a profile describes; its password comes from its keychain entry.
    pub(super) fn connect(&mut self, profile: Profile) {
        let password = match profile.id {
            Some(id) => match (self.keychain.password)(id) {
                Ok(password) => password.unwrap_or_default(),
                Err(error) => {
                    self.profiles.set_error(Some(error.to_string()));
                    return;
                }
            },
            // A profile that was never saved has no id, so no keychain entry to read.
            None => String::new(),
        };
        self.profiles.set_error(None);

        let mut connected = profile;
        connected.cfg.password.clear();
        let mut cfg = connected.cfg.clone();
        cfg.password = password;

        self.link.profile = Some(connected);
        self.send(Command::Connect(cfg));
    }
    /// Writes the profile, then its password when the form typed one, and shows the list again.
    pub(super) fn save(&mut self, profile: Profile, password: Option<String>) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        let id = match store.save_profile(&profile) {
            Ok(id) => id,
            Err(error) => {
                self.profiles.set_error(Some(error.to_string()));
                return;
            }
        };
        let keychain = match (password, self.store_error.is_none()) {
            (Some(password), true) => (self.keychain.set_password)(id, &password)
                .err()
                .map(|error| error.to_string()),
            (Some(_), false) => Some(PASSWORD_NOT_TOUCHED.to_owned()),
            (None, _) => None,
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profiles.set_error(Some(message));
        }
    }
    /// Removes the profile and its keychain entry, and shows the list again.
    pub(super) fn delete(&mut self, id: i64) {
        let Some(store) = self.store.as_ref() else {
            self.profiles.set_error(self.store_error.clone());
            return;
        };
        if let Err(error) = store.delete_profile(id) {
            self.profiles.set_error(Some(error.to_string()));
            return;
        }
        let keychain = if self.store_error.is_none() {
            (self.keychain.delete_password)(id)
                .err()
                .map(|error| error.to_string())
        } else {
            Some(PASSWORD_NOT_TOUCHED.to_owned())
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profiles.set_error(Some(message));
        }
    }
    /// Reads the saved profiles back into the manager; a store that cannot be read says so there.
    pub(super) fn reload_profiles(&mut self) {
        match self.store.as_ref().map(Store::profiles) {
            Some(Ok(profiles)) => self.profiles.set_profiles(profiles),
            Some(Err(error)) => self.profiles.set_error(Some(error.to_string())),
            None => {}
        }
    }
}
