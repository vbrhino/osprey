//! The connections the app holds open: which link a tab runs on, what opening and closing one
//! costs, and what the connection manager asks the store and the keychain for.

use std::collections::{BTreeMap, HashMap};

use super::App;
use crate::db::catalog::Node;
use crate::db::protocol::Command;
use crate::store::db::Store;
use crate::store::profiles::Profile;
use crate::ui::explorer::Explorer;
use crate::ui::link::{Backend, Link};
use crate::ui::session::{Session, Status};

use super::{NO_PROFILE, link_id};

/// Shown when a keychain write would land on another store's profile: an in-memory store numbers
/// its profiles from 1 again, and the keychain account of id 1 belongs to the store on disk.
pub(super) const PASSWORD_NOT_TOUCHED: &str =
    "the password is not touched: the store is not the file on disk";

impl App {
    /// The place of the link of `profile_id` in the app's open connections, None when that profile
    /// is not open.
    pub(super) fn link_index(&self, profile_id: i64) -> Option<usize> {
        self.links
            .iter()
            .position(|link| link_id(link) == profile_id)
    }

    /// The open connection of `profile_id`, None when that profile is not open.
    pub(super) fn link(&self, profile_id: i64) -> Option<&Link> {
        self.links.iter().find(|link| link_id(link) == profile_id)
    }

    /// The open connection of `profile_id`, None when that profile is not open.
    pub(super) fn link_mut(&mut self, profile_id: i64) -> Option<&mut Link> {
        self.links
            .iter_mut()
            .find(|link| link_id(link) == profile_id)
    }

    /// The connection the tab on screen runs its queries on: None when that tab belongs to no
    /// connection, or the one it belongs to is closed. Reads the mirror of the last
    /// [`App::active_profile_id`], so a caller that draws or runs after the tabs moved looks there
    /// first.
    pub(super) fn active_link(&self) -> Option<&Link> {
        self.active.and_then(|profile_id| self.link(profile_id))
    }

    /// The connection the tab on screen runs its queries on, None when it has none.
    pub(super) fn active_link_mut(&mut self) -> Option<&mut Link> {
        let profile_id = self.active_profile_id()?;
        self.link_mut(profile_id)
    }

    /// The connection the tab on screen belongs to, None for a tab that belongs to none. Reading it
    /// is also what brings the mirror `active_link` works from up to date, so a frame that moved the
    /// tabs asks here before it draws or runs anything.
    pub(super) fn active_profile_id(&mut self) -> Option<i64> {
        self.active = self.tabs.active().profile_id;
        self.active
    }

    /// Whether the connection of `profile_id` is open and knows the database its queries run in:
    /// a link that is still connecting has nothing to run a query in.
    pub(super) fn link_ready(&self, profile_id: i64) -> bool {
        self.link(profile_id)
            .is_some_and(|link| link.session.context.is_some())
    }

    /// Hands the link of `profile_id` to `handle` together with the app, so one answer can be given
    /// against the connection and the rest of the window at once, and puts the link back where it
    /// was; None when that profile is not open.
    pub(super) fn with_link<T>(
        &mut self,
        profile_id: i64,
        handle: impl FnOnce(&mut Self, &mut Link) -> T,
    ) -> Option<T> {
        let index = self.link_index(profile_id)?;
        let mut link = self.links.remove(index);
        let answered = handle(self, &mut link);
        self.links.insert(index, link);
        Some(answered)
    }

    /// Opens a connection for `profile` on a DB thread of its own: every connection runs one
    /// command at a time, and two connections run side by side.
    fn open_link(&mut self, profile: Profile) -> i64 {
        let handle = (self.spawn_worker)();
        let profile_id = profile.id.unwrap_or(NO_PROFILE);
        self.links.push(Link {
            profile,
            backend: Backend::Sql(handle),
            session: Session::default(),
            explorer: Explorer::new(),
            favorites: BTreeMap::new(),
            confirm_writes: BTreeMap::new(),
            catalog: HashMap::new(),
            catalog_pending: None,
            override_on: false,
            cancelling: false,
        });
        profile_id
    }

    /// Shows a tab of `profile_id`: the tab on screen when it belongs to that connection or to none
    /// yet, a new tab bound to it when the tab on screen runs on another connection.
    fn focus_link(&mut self, profile_id: i64) {
        match self.tabs.active().profile_id {
            None => self.tabs.active().profile_id = Some(profile_id),
            Some(owner) if owner == profile_id => {}
            Some(_) => {
                self.tabs.add_for(Some(profile_id));
            }
        }
        self.active = Some(profile_id);
    }

    /// Closes the connection of `profile_id`: its tabs stay with the results they have, a query it
    /// was still running ends as disconnected, and its thread is not asked anything else.
    pub(super) fn close_link(&mut self, profile_id: i64) {
        if let Some(index) = self.link_index(profile_id) {
            self.links.remove(index);
        }
        self.tabs.disconnected(profile_id);
        self.drop_question_of(profile_id);
        // What the window says about this connection describes a server the user is no longer on.
        self.use_error = None;
        self.definition_error = None;
        if self
            .pending
            .as_ref()
            .is_some_and(|held| held.profile_id == profile_id)
        {
            self.pending = None;
        }
        if self.shown == Some(profile_id) {
            self.shown = None;
        }
    }

    /// Closes the connection of the tab on screen, leaving its tabs and their results.
    pub(super) fn disconnect(&mut self) {
        let Some(profile_id) = self.active_profile_id() else {
            return;
        };
        self.send_to(profile_id, Command::Disconnect);
    }

    /// Asks the connection of `profile_id` for the databases of its server; the tree marks that node
    /// loading, so a connection costs one catalog query however long it stays open.
    pub(super) fn request_databases(&mut self, profile_id: i64) {
        let command = self.with_link(profile_id, |_, link| link.explorer.request(Node::Databases));
        if let Some(Some(command)) = command {
            self.send_to(profile_id, command);
        }
    }

    /// Opens the connection a profile describes, or shows the one that is already open: its password
    /// comes from its keychain entry, it gets a DB thread of its own, and a tab follows it. An open
    /// connection of another profile stays open.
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

        let profile_id = profile.id.unwrap_or(NO_PROFILE);
        if self.link(profile_id).is_some() {
            self.focus_link(profile_id);
            return;
        }

        let mut cfg = profile.cfg.clone();
        cfg.password = password;
        let mut connected = profile;
        connected.cfg.password.clear();
        self.open_link(connected);
        self.focus_link(profile_id);
        self.send_to(profile_id, Command::Connect(cfg));
    }

    /// Sends `command` to the connection of the tab on screen.
    pub(super) fn send(&mut self, command: Command) {
        let Some(profile_id) = self.active_profile_id() else {
            return;
        };
        self.send_to(profile_id, command);
    }

    /// Sends `command` to the DB thread of `profile_id`; a closed channel means that thread stopped,
    /// which ends the query it was running in its session and in the tab that ran it.
    pub(super) fn send_to(&mut self, profile_id: i64, command: Command) {
        let sent = self.with_link(profile_id, |_, link| match &link.backend {
            Backend::Sql(handle) => handle.commands.send(command),
        });
        let Some(Err(_)) = sent else {
            return;
        };
        let message = "the database thread stopped";
        let query_id = match self.link_mut(profile_id) {
            Some(link) => {
                link.session.status = Status::Failed(message.to_owned());
                link.session.query_id
            }
            None => return,
        };
        self.finish_tab(profile_id, query_id, Status::Failed(message.to_owned()));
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
