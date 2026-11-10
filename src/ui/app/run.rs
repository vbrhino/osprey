//! A run: the gate that lets it through, the command it sends, and what it leaves in the log.

use std::sync::atomic::Ordering;

use crate::conn::config::DbKey;
use crate::db::protocol::Command;
use crate::store::profiles::Environment;
use crate::ui::profiles::ProfileAction;
use crate::ui::run_gate::{ConfirmDialog, ConfirmKind, Gate, decide};
use crate::ui::session::Status;

use super::now_ms;
use super::{App, Asked, Question, ResultsTab};

impl App {
    /// The run state a connection leaves behind: its open question, the override that was ticked
    /// for it, and the setting of the database it ran in belong to that connection, not the next.
    pub(super) fn retire_run_state(&mut self) {
        self.confirm = None;
        self.override_on = false;
        self.confirm_writes.clear();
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
        let stored = self.store.as_ref().map(|store| store.confirm_writes(key));
        let on = match stored {
            Some(Ok(Some(on))) => {
                self.settings_error = None;
                on
            }
            // A database reached through a sensitive environment is asked about before it writes;
            // the default is stored so the tree shows the check that goes with it.
            Some(Ok(None)) if sensitive => {
                match self
                    .store
                    .as_ref()
                    .map(|store| store.set_confirm_writes(key, true))
                {
                    Some(Ok(())) => {
                        self.settings_error = None;
                        true
                    }
                    Some(Err(error)) => {
                        self.settings_error = Some(format!("confirm writes is not saved: {error}"));
                        false
                    }
                    None => false,
                }
            }
            Some(Ok(None)) => {
                self.settings_error = None;
                false
            }
            // A setting that cannot be read is unknown, and an unknown database of a sensitive
            // environment is asked about rather than trusted.
            Some(Err(error)) => {
                self.settings_error = Some(format!("confirm writes is not shown: {error}"));
                sensitive
            }
            // Without a store there is nothing to keep, and the gate itself still refuses what it
            // refuses.
            None => false,
        };
        self.confirm_writes.insert(key.database.clone(), on);
    }
    /// Turns confirm-before-write for the database queries run in over in the store, and shows what
    /// the store took; a store that refuses leaves the bar on what it still holds, and an app with no
    /// store at all already says in red why nothing is saved.
    pub(super) fn toggle_confirm_writes(&mut self) {
        let Some(database) = self
            .session
            .context
            .as_ref()
            .map(|context| context.database.clone())
        else {
            return;
        };
        let on = !self.confirm_writes_on();
        self.set_confirm_writes(&database, on);
    }
    /// Starts `sql` as a query, through the run gate: what the gate wants asked about opens a dialog
    /// instead of running. A query already running, a question already open, or no connection to run
    /// it on, ignores it.
    pub(super) fn run(&mut self, sql: String) {
        if self.busy() {
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.override_on,
            self.confirm_writes_on(),
        ) {
            Gate::Run { allow_write } => self.send_run(sql, allow_write),
            Gate::Confirm { kind, reason } => self.ask(sql, kind, reason, Asked::Run),
        }
    }
    /// Starts `sql` as a plan request. An estimated plan runs nothing, so no question is asked of
    /// it; an actual plan runs the script and goes through the same gate as a run.
    pub(super) fn explain(&mut self, sql: String, actual: bool) {
        if self.busy() {
            return;
        }
        if !actual {
            self.send_explain(sql, false);
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.override_on,
            self.confirm_writes_on(),
        ) {
            // A plan request carries no `allow_write`: on a read-only connection the worker keeps
            // every plan request inside the backstop transaction.
            Gate::Run { .. } => self.send_explain(sql, true),
            Gate::Confirm { kind, reason } => self.ask(sql, kind, reason, Asked::ActualPlan),
        }
    }
    /// Whether nothing can start now: a query is in flight, a question is open, or there is no
    /// connection to send on.
    fn busy(&self) -> bool {
        self.session.server.is_none() || self.session.is_running() || self.confirm.is_some()
    }
    /// Opens the question the gate wants asked, naming the database its script runs in and what
    /// confirming it sends; the override is spent by the question it was ticked for.
    fn ask(&mut self, sql: String, kind: ConfirmKind, reason: String, asked: Asked) {
        self.override_on = false;
        let database = self
            .session
            .context
            .as_ref()
            .map_or(String::new(), |context| context.database.clone());
        self.confirm = Some(Question {
            dialog: ConfirmDialog::new(sql, database, kind, reason),
            asked,
        });
    }
    /// Sends the run the gate allowed: the override is spent by it, the script is filed under the
    /// database it runs in, and the session counts it under a new id.
    pub(super) fn send_run(&mut self, sql: String, allow_write: bool) {
        self.override_on = false;
        self.record(&sql);
        let query_id = self.session.start_query();
        self.clear_results();
        self.query_sql = Some(sql.clone());
        self.send(Command::Execute {
            query_id,
            sql,
            allow_write,
        });
    }
    /// Sends the plan request under a new query id, retiring the results of the query it replaces;
    /// the script is not filed in the log — a plan request is not a query the user ran.
    pub(super) fn send_explain(&mut self, sql: String, actual: bool) {
        // An actual plan runs its script and went through the gate like a run, so it spends the
        // write override like a run; an estimated plan runs nothing and leaves the tick for the run
        // it was ticked for.
        if actual {
            self.override_on = false;
        }
        let query_id = self.session.start_query();
        self.clear_results();
        self.query_sql = Some(sql.clone());
        self.send(Command::Explain {
            query_id,
            sql,
            actual,
        });
    }
    /// Retires what the query on screen showed: the next one starts at its first tab.
    fn clear_results(&mut self) {
        self.tab = ResultsTab::Set(0);
        self.widths.clear();
        self.cell.clear();
        self.copy_error = None;
        self.plans.clear();
        self.plan_error = None;
    }
    /// The result set the results area draws: none while the plans are on screen.
    pub(super) fn set_on_screen(&self) -> Option<usize> {
        match self.tab {
            ResultsTab::Set(index) => Some(index),
            ResultsTab::Plan => None,
        }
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
