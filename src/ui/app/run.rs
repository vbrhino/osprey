//! A run: the gate that lets it through, the command it sends, and what it leaves in the log.

use std::sync::atomic::Ordering;

use crate::conn::config::DbKey;
use crate::db::protocol::Command;
use crate::store::profiles::Environment;
use crate::ui::profiles::ProfileAction;
use crate::ui::run_gate::{ConfirmDialog, Gate, decide};
use crate::ui::session::Status;

use super::App;
use super::now_ms;

impl App {
    /// The run state a connection leaves behind: its open question, the override that was ticked
    /// for it, and the setting of the database it ran in belong to that connection, not the next.
    pub(super) fn retire_run_state(&mut self) {
        self.confirm = None;
        self.override_on = false;
        self.confirm_writes = false;
    }
    /// Whether the open connection is one the worker gates: the profile it was made from.
    pub(super) fn read_only(&self) -> bool {
        self.connected
            .as_ref()
            .is_some_and(|profile| profile.cfg.read_only)
    }
    /// The confirm-before-write setting of `key` as the app shows and uses it: what the store holds,
    /// or the default it stores for a database reached through an environment where writes are
    /// sensitive. Unset means off, and nothing is stored for an environment that is not sensitive.
    pub(super) fn load_confirm_writes(&mut self, key: &DbKey) {
        let sensitive = self.connected.as_ref().is_some_and(|profile| {
            matches!(
                profile.environment,
                Environment::Acceptance | Environment::Production
            )
        });
        let Some(store) = self.store.as_ref() else {
            self.remember_confirm_writes(&key.database, false);
            return;
        };
        match store.confirm_writes(key) {
            Ok(Some(on)) => {
                self.confirm_writes = on;
                self.settings_error = None;
            }
            Ok(None) if sensitive => match store.set_confirm_writes(key, true) {
                Ok(()) => {
                    self.confirm_writes = true;
                    self.settings_error = None;
                }
                Err(error) => {
                    self.confirm_writes = false;
                    self.settings_error = Some(format!("confirm writes is not saved: {error}"));
                }
            },
            Ok(None) => {
                self.confirm_writes = false;
                self.settings_error = None;
            }
            // A setting that cannot be read is unknown, and an unknown database of a sensitive
            // environment is asked about rather than trusted.
            Err(error) => {
                self.confirm_writes = sensitive;
                self.settings_error = Some(format!("confirm writes is not shown: {error}"));
            }
        }
        self.remember_confirm_writes(&key.database, self.confirm_writes);
    }
    /// Turns confirm-before-write for the database queries run in over in the store, and shows what
    /// the store took; a store that refuses leaves the bar on what it still holds, and an app with no
    /// store at all already says in red why nothing is saved.
    pub(super) fn toggle_confirm_writes(&mut self) {
        let Some(key) = self.session.context.clone() else {
            return;
        };
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let on = !self.confirm_writes;
        match store.set_confirm_writes(&key, on) {
            Ok(()) => {
                self.remember_confirm_writes(&key.database, on);
                self.settings_error = None;
            }
            Err(error) => {
                self.settings_error = Some(format!("confirm writes is not saved: {error}"));
            }
        }
    }
    /// Starts `sql` as a query, through the run gate: what the gate wants asked about opens a dialog
    /// instead of running. A query already running, a question already open, or no connection to run
    /// it on, ignores it.
    pub(super) fn run(&mut self, sql: String) {
        if self.session.server.is_none() || self.session.is_running() || self.confirm.is_some() {
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.override_on,
            self.confirm_writes,
        ) {
            Gate::Run { allow_write } => self.send_run(sql, allow_write),
            Gate::Confirm { kind, reason } => {
                self.override_on = false;
                let database = self
                    .session
                    .context
                    .as_ref()
                    .map_or(String::new(), |context| context.database.clone());
                self.confirm = Some(ConfirmDialog::new(sql, database, kind, reason));
            }
        }
    }
    /// Sends the run the gate allowed: the override is spent by it, the script is filed under the
    /// database it runs in, and the session counts it under a new id.
    pub(super) fn send_run(&mut self, sql: String, allow_write: bool) {
        self.override_on = false;
        self.record(&sql);
        let query_id = self.session.start_query();
        self.selected_set = 0;
        self.widths.clear();
        self.cell.clear();
        self.copy_error = None;
        self.query_sql = Some(sql.clone());
        self.send(Command::Execute {
            query_id,
            sql,
            allow_write,
        });
    }
    /// Files `sql` under the database it runs in and shows it in the log; a query with no database
    /// yet is not recorded, and a store that will not take it says so in the status line.
    fn record(&mut self, sql: &str) {
        let written = match self.session.context.as_ref() {
            Some(key) => self
                .store
                .as_ref()
                .map(|store| store.record_query(key, sql, now_ms())),
            None => None,
        };
        match written {
            Some(Ok(())) => self.reload_history_of_context(),
            Some(Err(error)) => {
                self.history_error = Some(format!("history is not saved: {error}"));
            }
            None => {}
        }
    }
    /// Carries out what the connection manager asked for, against the store and the keychain.
    pub(super) fn apply_action(&mut self, action: ProfileAction) {
        match action {
            ProfileAction::Connect(profile) => self.connect(profile),
            ProfileAction::Save { profile, password } => self.save(profile, password),
            ProfileAction::Delete(id) => self.delete(id),
        }
    }
    /// Sends `command` to the DB thread; a closed channel means that thread stopped.
    pub(super) fn send(&mut self, command: Command) {
        if self.worker.commands.send(command).is_err() {
            self.session.status = Status::Failed("the database thread stopped".to_owned());
        }
    }
    /// Asks the DB thread to stop the query it is running: the flag is the only way to reach a
    /// thread that reads no commands while it is inside a query.
    pub(super) fn request_cancel(&mut self) {
        if !self.session.is_running() {
            return;
        }
        self.worker.cancel.store(true, Ordering::Relaxed);
        self.cancelling = true;
    }
}
