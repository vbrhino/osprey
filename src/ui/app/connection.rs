//! The connections the app holds open: which link a tab runs on, what opening and closing one
//! costs, and what the connections tree asks the store and the keychain for.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::Ordering;

use super::App;
use crate::conn::config::ConnConfig;
use crate::db::catalog::Node;
use crate::db::protocol::Command;
use crate::engine::Caps;
use crate::es::protocol::EsCommand;
use crate::kv::protocol::KvCommand;
use crate::pulsar::protocol::PulsarCommand;
use crate::store::db::Store;
use crate::store::profiles::{Auth, Environment, Kind, Profile};
use crate::ui::conn_tree::TreeAction;
use crate::ui::index_tree::IndexTreeAction;
use crate::ui::key_tree::KeyTreeAction;
use crate::ui::link::{Backend, HealthPoll, Link, Unsupported};
use crate::ui::password_prompt::{PasswordPrompt, PromptAction};
use crate::ui::profiles::{FormAction, ProfileForm};
use crate::ui::session::{Session, Status};
use crate::ui::topic_tree::TopicTreeAction;
use crate::ui::tree::Tree;
use crate::ui::tree::TreeAsk;

use super::passwords::{AfterUnlock, Lookup};
use super::{NO_PROFILE, link_id};

/// Shown when a keychain write would land on another store's profile: an in-memory store numbers
/// its profiles from 1 again, and the keychain account of id 1 belongs to the store on disk.
pub(super) const PASSWORD_NOT_TOUCHED: &str =
    "the password is not touched: the store is not the file on disk";

/// Said when a typed password could not go to the keychain.
pub(super) const PASSWORD_NOT_STORED: &str = "Password not stored: no keychain on this system";

/// What a connection test says when the store holds no password to try and none was typed.
const NO_STORED_PASSWORD: &str = "Type the password: the store cannot give the stored one.";

/// What a connection test says when the vault holds the stored password and is locked.
const LOCKED_VAULT: &str = "Unlock the vault, or type the password.";

/// The port a new profile starts on, before the user says what it points at; the same the profile
/// form pre-fills for a SQL Server connection.
const DEFAULT_PORT: u16 = 1433;

/// What a connection and its running tab say when the thread of that connection is gone.
pub(super) const THREAD_STOPPED: &str = "the connection thread stopped";

/// Names the modal that asks about removing a profile, so its state survives across frames.
const DELETE_MODAL: &str = "profile-delete";

/// Button that confirms the delete the tree asked for.
const YES: &str = "Yes";

/// Button that leaves the profile where it is.
const NO: &str = "No";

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
    /// connection, or the one it belongs to is closed. Reads the `active` mirror, which only
    /// [`App::sync_active_tab`] brings up to date: a caller that runs asks there first, and a caller
    /// that draws has just done so in the frame that laid the tabs out.
    pub(super) fn active_link(&self) -> Option<&Link> {
        self.active.and_then(|profile_id| self.link(profile_id))
    }

    /// The connection the tab on screen runs its queries on, None when it has none.
    pub(super) fn active_link_mut(&mut self) -> Option<&mut Link> {
        let profile_id = self.sync_active_tab()?;
        self.link_mut(profile_id)
    }

    /// Brings the `active` mirror up to date with the tab on screen and returns the connection that
    /// tab belongs to, None for a tab that belongs to none: whoever runs something against a
    /// connection, or draws what a connection holds, asks here first.
    pub(super) fn sync_active_tab(&mut self) -> Option<i64> {
        self.active = self.tabs.active().profile_id;
        self.active
    }

    /// Whether `profile_id` is the connection of the tab on screen, read from the tabs themselves:
    /// what that connection answers may change what the window shows, while a connection running in
    /// the background changes only its own state.
    pub(super) fn is_active(&mut self, profile_id: i64) -> bool {
        self.tabs.active().profile_id == Some(profile_id)
    }

    /// Whether the connection of `profile_id` is open and knows the database its queries run in:
    /// a link that is still connecting has nothing to run a query in.
    pub(super) fn link_ready(&self, profile_id: i64) -> bool {
        self.link(profile_id)
            .is_some_and(|link| link.session.context.is_some())
    }

    /// The engine `profile_id` runs on: what its open connection's thread says, SQL Server for a
    /// connection that is not open, because nothing runs there yet.
    pub(super) fn kind(&self, profile_id: i64) -> Kind {
        self.link(profile_id)
            .map_or(Kind::default(), |link| link.kind())
    }

    /// What the engine of the tab on screen offers.
    pub(super) fn tab_caps(&self) -> Caps {
        self.tab_kind().caps()
    }

    /// The engine of the tab on screen: the kind of its open connection, the kind of the profile
    /// that tab is bound to while its connection is closed, SQL Server for a tab that belongs to no
    /// connection.
    pub(super) fn tab_kind(&self) -> Kind {
        let Some(profile_id) = self.active else {
            return Kind::default();
        };
        if let Some(link) = self.link(profile_id) {
            return link.kind();
        }
        self.profiles
            .iter()
            .find(|profile| profile.id == Some(profile_id))
            .map_or_else(Kind::default, |profile| profile.kind)
    }

    /// Opens a connection for `profile` on a thread of its own: every connection runs one command
    /// at a time, and two connections run side by side. Each profile gets a thread of its engine.
    fn open_link(&mut self, profile: Profile) -> i64 {
        let kind = profile.kind;
        let backend = match kind {
            Kind::Mssql => Backend::Sql((self.spawn_worker)()),
            Kind::Redis => Backend::Kv((self.spawn_kv)()),
            Kind::Elastic => Backend::Es((self.spawn_es)()),
            Kind::Pulsar => Backend::Pulsar((self.spawn_pulsar)()),
        };
        let profile_id = profile.id.unwrap_or(NO_PROFILE);
        self.links.push(Link {
            profile,
            backend,
            session: Session::default(),
            tree: Tree::new(kind),
            favorites: BTreeMap::new(),
            recents: BTreeMap::new(),
            schema_marks: BTreeMap::new(),
            confirm_writes: BTreeMap::new(),
            catalog: HashMap::new(),
            catalog_pending: None,
            topic_schemas: BTreeMap::new(),
            override_on: false,
            cancelling: false,
            health: None,
            health_poll: HealthPoll::default(),
            session_set: Default::default(),
        });
        profile_id
    }

    /// Opens the connection `profile` describes on a thread of its own, taking its password from
    /// its keychain entry and keeping none of it; false when a keychain that cannot be read stops
    /// it, or when a Redis profile describes a database its server cannot have. The connection of a
    /// profile that is already open is left as it is.
    fn open_connection(&mut self, profile: Profile) -> bool {
        let password = match profile.id {
            _ if profile.cfg.auth == Auth::None => String::new(),
            Some(id) if self.session_passwords.contains_key(&id) => {
                self.session_passwords[&id].clone()
            }
            Some(id) => match self.read_password(id) {
                Lookup::Found(password) => password.unwrap_or_default(),
                Lookup::Ask { note, error } => {
                    if error.is_some() {
                        self.profile_error = error;
                    }
                    self.password_prompt =
                        Some(PasswordPrompt::new(profile, note, self.save_offer()));
                    return false;
                }
                Lookup::Locked => {
                    self.ask_unlock(AfterUnlock::Connect(Box::new(profile)));
                    return false;
                }
            },
            // A profile that was never saved has no id, so no keychain entry to read.
            None => String::new(),
        };
        self.open_with_password(profile, password)
    }

    /// Opens the connection `profile` describes with `password` on a thread of its own, keeping no
    /// password in the link; false when the engine cannot take the configuration. The connection of
    /// a profile that is already open is left as it is.
    fn open_with_password(&mut self, profile: Profile, password: String) -> bool {
        let profile_id = profile.id.unwrap_or(NO_PROFILE);
        let mut cfg = profile.cfg.clone();
        if profile.cfg.auth == Auth::None {
            cfg.user.clear();
        }
        cfg.password = password;
        self.profile_error = None;
        self.connect_error.remove(&profile_id);
        if self.link(profile_id).is_some() {
            return true;
        }

        let mut connected = profile;
        connected.cfg.password.clear();
        self.open_link(connected);
        let refused = self
            .link(profile_id)
            .and_then(|link| link.backend.connect(cfg).err());
        match refused {
            Some(Unsupported(message)) => {
                self.connect_failed(profile_id, message);
                false
            }
            None => true,
        }
    }

    /// What a connection that could not open leaves behind: the message in the status line and under
    /// the profile row, and no link.
    pub(super) fn connect_failed(&mut self, profile_id: i64, message: String) {
        self.profile_error = Some(message.clone());
        self.connect_error.insert(profile_id, message);
        self.session_passwords.remove(&profile_id);
        self.close_link(profile_id);
    }

    /// Writes the password typed for `profile_id` to the chosen store once its connection opened,
    /// so a wrong password is never stored; a write error shows in the status line.
    pub(super) fn save_typed_password(&mut self, profile_id: i64) {
        if !self.save_when_open.remove(&profile_id) {
            return;
        }
        let Some(password) = self.session_passwords.get(&profile_id).cloned() else {
            return;
        };
        if let Err(error) = self.write_password(profile_id, password) {
            self.profile_error = Some(error);
        }
    }

    /// Shows a tab of `profile_id`: the tab on screen when it belongs to that connection or to none
    /// yet, a new tab bound to it when the tab on screen runs on another connection.
    pub(super) fn focus_link(&mut self, profile_id: i64) {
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
    /// was still running ends as disconnected, a run it held at its allowance is no longer paused,
    /// and its thread is not asked anything else. A count running on a connection of its own is
    /// raised the cancel flag too, so it goes the same way.
    pub(super) fn close_link(&mut self, profile_id: i64) {
        if let Some(index) = self.link_index(profile_id) {
            self.links[index]
                .cancel_flag()
                .store(true, Ordering::Relaxed);
            self.links.remove(index);
        }
        self.save_when_open.remove(&profile_id);
        self.tabs.disconnected(profile_id);
        // A paused run belongs to a query id of this connection: a reconnect hands the same ids
        // out again, so its rows and its counted total must not follow it.
        self.paused.remove(&profile_id);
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
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        self.disconnect_link(profile_id);
    }

    /// Closes the connection of `profile_id`: its thread is asked to hang up and the link goes with
    /// it, so the bar and the tree stop naming a server the user left. Hanging up is the engine's
    /// own command.
    pub(super) fn disconnect_link(&mut self, profile_id: i64) {
        if let Some(link) = self.link(profile_id) {
            link.backend.disconnect();
        }
        self.close_link(profile_id);
    }

    /// Asks the connection of `profile_id` for the databases of its server; the tree marks that node
    /// loading, so a connection costs one catalog query however long it stays open. An engine
    /// without databases has none to list.
    pub(super) fn request_databases(&mut self, profile_id: i64) {
        if !self.kind(profile_id).caps().databases {
            return;
        }
        let command = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.explorer_mut())
            .and_then(|explorer| explorer.request(Node::Databases));
        if let Some(command) = command {
            self.send_to(profile_id, command);
        }
    }

    /// Opens the connection a profile describes, or shows the one that is already open: its password
    /// comes from its keychain entry, it gets a DB thread of its own, and a tab follows it. An open
    /// connection of another profile stays open.
    pub(super) fn connect(&mut self, profile: Profile) {
        let profile_id = profile.id.unwrap_or(NO_PROFILE);
        if self.open_connection(profile) {
            self.focus_link(profile_id);
        }
    }

    /// Opens the connections the app had when it last closed, one attempt each, in the order it
    /// held them. A profile is only reopened when its password is stored, or it needs none: a start
    /// never opens a password prompt, and never sends an empty password a server would refuse.
    /// A connection that fails is left failed under its row until the user asks again. The tabs the
    /// store saved already name the connection they run on, so a reconnect opens its connection
    /// without touching them.
    pub(super) fn reconnect_at_start(&mut self) {
        if !self.preferences.reconnect_at_start {
            return;
        }
        let ids = match self.store.as_ref().map(|store| store.open_profiles()) {
            Some(Ok(ids)) => ids,
            // a store that is not there, or cannot read the list, reconnects nothing
            _ => return,
        };
        for id in ids {
            let Some(profile) = self.saved_profile(id).cloned() else {
                continue;
            };
            let password = match profile.cfg.auth {
                Auth::None => String::new(),
                // the same read the connect path makes, without the prompt or the unlock it would
                // open: a profile the store holds no password for stays closed
                _ => match self.read_password(id) {
                    Lookup::Found(Some(password)) => password,
                    _ => continue,
                },
            };
            self.open_with_password(profile, password);
        }
    }

    /// Writes the profiles whose connections the app has open, so the next start can bring them
    /// back; a store that refuses says so in the status line. A connection made from a profile the
    /// store has no row for has no id to bring back.
    pub(super) fn save_open_profiles(&mut self) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let ids: Vec<i64> = self
            .links
            .iter()
            .filter_map(|link| link.profile.id)
            .collect();
        if let Err(error) = store.set_open_profiles(&ids) {
            self.profile_error = Some(format!("the open connections are not saved: {error}"));
        }
    }

    /// Sends `command` to the DB thread of `profile_id`; a closed channel means that thread stopped,
    /// which ends the query it was running in its session and in the tab that ran it. A connection
    /// on another engine fails the tab instead.
    pub(super) fn send_to(&mut self, profile_id: i64, command: Command) {
        let Some(link) = self.link(profile_id) else {
            return;
        };
        match &link.backend {
            Backend::Sql(handle) => {
                if handle.commands.send(command).is_err() {
                    self.thread_stopped(profile_id);
                }
            }
            Backend::Kv(_) | Backend::Es(_) | Backend::Pulsar(_) => {
                let what = match command {
                    Command::Explain { .. } => "Explain",
                    _ => "This command",
                };
                self.fail_unsupported(profile_id, what);
            }
        }
    }

    /// Sends `command` to the Redis thread of `profile_id`; a closed channel means that thread
    /// stopped, which ends the query it was running in its session and in the tab that ran it. A
    /// connection on another engine fails the tab instead.
    pub(super) fn send_kv(&mut self, profile_id: i64, command: KvCommand) {
        let Some(link) = self.link(profile_id) else {
            return;
        };
        match &link.backend {
            Backend::Kv(handle) => {
                if handle.commands.send(command).is_err() {
                    self.thread_stopped(profile_id);
                }
            }
            Backend::Sql(_) | Backend::Es(_) | Backend::Pulsar(_) => {
                self.fail_unsupported(profile_id, "Redis commands");
            }
        }
    }

    /// Sends `command` to the Elasticsearch thread of `profile_id`; a thread that has stopped ends
    /// the query it was running. A connection on another engine fails the tab instead.
    pub(super) fn send_es(&mut self, profile_id: i64, command: EsCommand) {
        let Some(link) = self.link(profile_id) else {
            return;
        };
        match &link.backend {
            Backend::Es(handle) => {
                if handle.commands.send(command).is_err() {
                    self.thread_stopped(profile_id);
                }
            }
            Backend::Sql(_) | Backend::Kv(_) | Backend::Pulsar(_) => {
                self.fail_unsupported(profile_id, "Elasticsearch commands");
            }
        }
    }

    /// Sends `command` to the Pulsar thread of `profile_id`; a thread that has stopped ends the
    /// query it was running. A connection on another engine fails the tab instead.
    pub(super) fn send_pulsar(&mut self, profile_id: i64, command: PulsarCommand) {
        let Some(link) = self.link(profile_id) else {
            return;
        };
        match &link.backend {
            Backend::Pulsar(handle) => {
                if handle.commands.send(command).is_err() {
                    self.thread_stopped(profile_id);
                }
            }
            Backend::Sql(_) | Backend::Kv(_) | Backend::Es(_) => {
                self.fail_unsupported(profile_id, "Pulsar commands");
            }
        }
    }

    /// Fails the tab of `profile_id` with `"<what> is not available on <engine>"`, the engine being
    /// the one its connection runs on.
    pub(super) fn fail_unsupported(&mut self, profile_id: i64, what: &str) {
        let engine = self.kind(profile_id).display();
        self.fail_link(profile_id, format!("{what} is not available on {engine}"));
    }

    /// What a stopped thread leaves behind: the session of its connection says so, and so does the
    /// tab that was running its query.
    pub(super) fn thread_stopped(&mut self, profile_id: i64) {
        self.fail_link(profile_id, THREAD_STOPPED.to_owned());
    }

    /// Answers the event channel of `profile_id` closing. A link that never connected fails its
    /// connect the way a refused one does, so it stops waiting and Connect can try again; the
    /// password of the session stays, nothing says it was wrong. A connected link stays with the
    /// failure on show, set once: the channel reports closed on every frame after.
    pub(super) fn channel_closed(&mut self, profile_id: i64) {
        let Some(link) = self.link(profile_id) else {
            return;
        };
        if link.session.server.is_none() {
            self.profile_error = Some(THREAD_STOPPED.to_owned());
            self.connect_error
                .insert(profile_id, THREAD_STOPPED.to_owned());
            self.close_link(profile_id);
        } else if link.session.status != Status::Failed(THREAD_STOPPED.to_owned()) {
            self.thread_stopped(profile_id);
        }
    }

    /// Ends the query the connection of `profile_id` was running as failed with `message`, in its
    /// session and in the tab that ran it.
    fn fail_link(&mut self, profile_id: i64, message: String) {
        let query_id = match self.link_mut(profile_id) {
            Some(link) => {
                link.session.status = Status::Failed(message.clone());
                link.session.query_id
            }
            None => return,
        };
        self.finish_tab(profile_id, query_id, Status::Failed(message));
    }

    /// Writes the profile, then its password when the form typed one (a new profile without one
    /// clears any stale keychain entry), and shows the tree again.
    pub(super) fn save(&mut self, profile: Profile, password: Option<String>) {
        let Some(store) = self.store.as_ref() else {
            self.profile_error = self.store_error.clone();
            return;
        };
        let is_new = profile.id.is_none();
        let id = match store.save_profile(&profile) {
            Ok(id) => id,
            Err(error) => {
                self.profile_error = Some(error.to_string());
                return;
            }
        };
        if password.is_some() {
            self.session_passwords.remove(&id);
        }
        let keychain = match (password, self.store_error.is_none()) {
            // No password at all: a stored one is stale; a store that cannot be reached holds
            // none worth reporting.
            _ if profile.cfg.auth == Auth::None => {
                self.session_passwords.remove(&id);
                if self.store_error.is_none() {
                    let _ = self.erase_password(id);
                }
                None
            }
            (Some(password), true) => self.write_password(id, password).err(),
            (Some(_), false) => Some(PASSWORD_NOT_TOUCHED.to_owned()),
            // A new profile owns no entry yet: whatever sits under its account is a stranger's.
            (None, true) if is_new => self
                .erase_password(id)
                .err()
                .map(|_| PASSWORD_NOT_STORED.to_owned()),
            (None, _) => None,
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profile_error = Some(message);
        }
    }
    /// Removes the profile, its keychain entry and the connection it has open, and shows the tree
    /// again.
    pub(super) fn delete(&mut self, id: i64) {
        let Some(store) = self.store.as_ref() else {
            self.profile_error = self.store_error.clone();
            return;
        };
        if let Err(error) = store.delete_profile(id) {
            self.profile_error = Some(error.to_string());
            return;
        }
        self.close_link(id);
        self.session_passwords.remove(&id);
        if self
            .password_prompt
            .as_ref()
            .is_some_and(|prompt| prompt.profile.id == Some(id))
        {
            self.password_prompt = None;
        }
        let keychain = if self.store_error.is_none() {
            self.erase_password(id).err()
        } else {
            Some(PASSWORD_NOT_TOUCHED.to_owned())
        };
        self.reload_profiles();
        if let Some(message) = keychain {
            self.profile_error = Some(message);
        }
    }
    /// Reads the saved profiles back into the tree, on a revision of their own the connections
    /// panel lists them from; a store that cannot be read says so in the status line.
    pub(super) fn reload_profiles(&mut self) {
        match self.store.as_ref().map(Store::profiles) {
            Some(Ok(profiles)) => {
                self.profiles = profiles;
                self.profiles_revision += 1;
            }
            Some(Err(error)) => self.profile_error = Some(error.to_string()),
            None => {}
        }
    }
    /// The saved profile of `id`, as the tree lists it.
    fn saved_profile(&self, id: i64) -> Option<&Profile> {
        self.profiles.iter().find(|profile| profile.id == Some(id))
    }
    /// Carries out what the connections tree asked for: its connections, its tabs, and the profiles
    /// it edits. What it asks for a profile is answered for that profile, whichever tab is on
    /// screen.
    pub(super) fn apply_tree_action(&mut self, action: TreeAction) {
        match action {
            TreeAction::Connect(id) => {
                if let Some(profile) = self.saved_profile(id).cloned() {
                    self.connect(profile);
                }
            }
            TreeAction::Disconnect(id) => self.disconnect_link(id),
            TreeAction::NewQuery(id) => {
                if self.link(id).is_none()
                    && let Some(profile) = self.saved_profile(id).cloned()
                {
                    self.open_connection(profile);
                }
                self.tabs.add_for(Some(id));
            }
            TreeAction::New { folder } => {
                self.profile_form = Some(ProfileForm::new(new_profile(folder)));
            }
            TreeAction::Edit(id) => {
                if let Some(profile) = self.saved_profile(id).cloned() {
                    self.profile_form = Some(ProfileForm::new(profile));
                }
            }
            TreeAction::Duplicate(id) => {
                if let Some(mut copy) = self.saved_profile(id).cloned() {
                    copy.id = None;
                    self.profile_form = Some(ProfileForm::new(copy));
                }
            }
            TreeAction::Delete(id) => self.deleting = Some(id),
            TreeAction::Export(ids) => self.open_export(ids),
            TreeAction::Tree { profile_id, ask } => match ask {
                TreeAsk::Objects(action) => self.apply_explorer_action(profile_id, action),
                TreeAsk::Keys(KeyTreeAction::Send(command)) => self.send_kv(profile_id, command),
                TreeAsk::Keys(KeyTreeAction::Open(key)) => self.open_key_tab(profile_id, &key),
                TreeAsk::Keys(KeyTreeAction::OpenTable(prefix)) => {
                    self.open_folder_tab(profile_id, &prefix);
                }
                TreeAsk::Indices(IndexTreeAction::Send(command)) => {
                    self.send_es(profile_id, command);
                }
                TreeAsk::Indices(IndexTreeAction::Open(index)) => {
                    self.open_index_tab(profile_id, &index);
                }
                TreeAsk::Topics(TopicTreeAction::Send(command)) => {
                    self.send_pulsar(profile_id, command);
                }
                TreeAsk::Topics(TopicTreeAction::Open(topic)) => {
                    self.open_topic_tab(profile_id, &topic);
                }
            },
        }
    }
    /// The form the tree opened for New, Edit or Duplicate; what it saves goes to the store and its
    /// password to the keychain.
    pub(super) fn show_profile_form(&mut self, ctx: &egui::Context) {
        let Some(form) = self.profile_form.as_mut() else {
            return;
        };
        let action = form.show(ctx);
        if let Some((profile, typed)) = form.take_test_request() {
            self.start_test(ctx, &profile, typed);
        }
        match action {
            Some(FormAction::Save { profile, password }) => {
                self.profile_form = None;
                self.save(*profile, password);
            }
            Some(FormAction::Cancel) => self.profile_form = None,
            None => {}
        }
    }
    /// Starts the connection test of the open form: with the typed password, else the stored one of
    /// a saved profile, and with no credentials on None the credential store is not asked at all.
    fn start_test(&mut self, ctx: &egui::Context, profile: &Profile, typed: Option<String>) {
        let password = match (typed, profile.id) {
            _ if profile.cfg.auth == Auth::None => Ok(String::new()),
            (Some(typed), _) => Ok(typed),
            (None, None) => Ok(String::new()),
            (None, Some(id)) => self.stored_password(id),
        };
        let Some(form) = self.profile_form.as_mut() else {
            return;
        };
        match password {
            Ok(password) => form.run_test(ctx, profile, password),
            Err(message) => form.fail_test(message),
        }
    }

    /// The password stored for profile `id`, empty when the store holds none; the error is why the
    /// store could not serve it.
    fn stored_password(&self, id: i64) -> Result<String, String> {
        if let Some(password) = self.session_passwords.get(&id) {
            return Ok(password.clone());
        }
        match self.read_password(id) {
            Lookup::Found(password) => Ok(password.unwrap_or_default()),
            Lookup::Ask { error, .. } => {
                Err(error.unwrap_or_else(|| NO_STORED_PASSWORD.to_owned()))
            }
            Lookup::Locked => Err(LOCKED_VAULT.to_owned()),
        }
    }
    /// The password question of a profile the keychain could not serve: Enter or Connect keeps the
    /// typed password for this run and connects, Esc or Cancel leaves the profile unconnected.
    pub(super) fn show_password_prompt(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.password_prompt.as_mut() else {
            return;
        };
        if let Some(answer) = prompt.show(ctx) {
            self.answer_password(answer);
        }
    }
    /// Carries out the answer to the password question.
    pub(super) fn answer_password(&mut self, answer: PromptAction) {
        let Some(prompt) = self.password_prompt.take() else {
            return;
        };
        self.profile_error = None;
        if let PromptAction::Connect(password, save) = answer
            && let Some(id) = prompt.profile.id
        {
            self.session_passwords.insert(id, password);
            if save {
                self.save_when_open.insert(id);
            }
            self.connect(prompt.profile);
        }
    }
    /// The question before a profile is removed: its name and two answers. Removing it takes its
    /// keychain entry and the connection it has open with it.
    pub(super) fn show_delete_question(&mut self, ctx: &egui::Context) {
        let Some(id) = self.deleting else {
            return;
        };
        let Some(name) = self
            .profiles
            .iter()
            .find(|profile| profile.id == Some(id))
            .map(|profile| profile.name.clone())
        else {
            self.deleting = None;
            return;
        };
        let asked = egui::Modal::new(egui::Id::unique(DELETE_MODAL)).show(ctx, |ui| {
            ui.heading(format!("Delete {name}?"));
            ui.horizontal(|ui| {
                if ui.button(YES).clicked() {
                    Some(true)
                } else if ui.button(NO).clicked() {
                    Some(false)
                } else {
                    None
                }
            })
            .inner
        });
        match asked.inner {
            Some(true) => {
                self.deleting = None;
                self.delete(id);
            }
            Some(false) => self.deleting = None,
            None if asked.should_close() => self.deleting = None,
            None => {}
        }
    }
}

/// A profile as the tree's New leaves it: nothing filled in, the safe settings on, in `folder`.
fn new_profile(folder: String) -> Profile {
    Profile {
        id: None,
        folder,
        name: String::new(),
        environment: Environment::Local,
        ai_local_only: false,
        cfg: ConnConfig {
            host: String::new(),
            port: DEFAULT_PORT,
            database: None,
            user: String::new(),
            password: String::new(),
            trust_cert: true,
            encrypt: true,
            read_only: true,
            auth: Auth::Password,

            ..ConnConfig::default()
        },
        kind: Kind::Mssql,
        color: None,
    }
}
