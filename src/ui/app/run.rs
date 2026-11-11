//! A run: the gate that lets it through, the command it sends, and what it leaves in the log.

use std::sync::atomic::Ordering;

use crate::conn::config::DbKey;
use crate::db::protocol::Command;
use crate::sql::table_query::Filter;
use crate::store::profiles::Environment;
use crate::ui::profiles::ProfileAction;
use crate::ui::run_gate::{ConfirmDialog, ConfirmKind, Gate, decide};
use crate::ui::session::Status;

use super::now_ms;
use super::{App, Asked, Backend, Question, ResultsTab};

/// What the status line says about a run the app refused because a query already runs.
pub(super) const ANOTHER_RUNNING: &str = "another query is running";

/// What the status line says about a run the app refused because its tab belongs to another
/// connection.
pub(super) const TAB_OF_ANOTHER_CONNECTION: &str = "this tab belongs to another connection";

impl App {
    /// The run state a connection leaves behind: its open question, the override that was ticked
    /// for it, and the setting of the database it ran in belong to that connection, not the next.
    pub(super) fn retire_run_state(&mut self) {
        self.confirm = None;
        self.link.override_on = false;
        self.link.confirm_writes.clear();
    }
    /// Whether the open connection is one the worker gates: the profile it was made from.
    pub(super) fn read_only(&self) -> bool {
        self.link
            .profile
            .as_ref()
            .is_some_and(|profile| profile.cfg.read_only)
    }
    /// The confirm-before-write setting of `key` as the app shows and uses it: what the store holds,
    /// or the default it stores for a database reached through an environment where writes are
    /// sensitive. Unset means off, and nothing is stored for an environment that is not sensitive.
    pub(super) fn load_confirm_writes(&mut self, key: &DbKey) {
        let sensitive = self.link.profile.as_ref().is_some_and(|profile| {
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
        self.link.confirm_writes.insert(key.database.clone(), on);
    }
    /// Turns confirm-before-write for the database queries run in over in the store, and shows what
    /// the store took; a store that refuses leaves the bar on what it still holds, and an app with no
    /// store at all already says in red why nothing is saved.
    pub(super) fn toggle_confirm_writes(&mut self) {
        let Some(database) = self
            .link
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
    /// Starts `sql` as a query in the tab on screen, through the run gate: what the gate wants
    /// asked about opens a dialog instead of running. While another query runs the run is refused
    /// with a word in the status line; a question already open, or no connection to run it on,
    /// ignores it.
    pub(super) fn run(&mut self, sql: String) {
        if self.blocked() {
            return;
        }
        if self.refused_while_running() {
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.link.override_on,
            self.confirm_writes_on(),
        ) {
            Gate::Run { allow_write } => self.send_run(sql, allow_write),
            Gate::Confirm { kind, reason } => self.ask(sql, kind, reason, Asked::Run),
        }
    }
    /// Starts `sql` as a plan request for the tab on screen. An estimated plan runs nothing, so no
    /// question is asked of it; an actual plan runs the script and goes through the same gate as a
    /// run. While another query runs, the request is refused with the same word as a run.
    pub(super) fn explain(&mut self, sql: String, actual: bool) {
        if self.blocked() {
            return;
        }
        if self.refused_while_running() {
            return;
        }
        if !actual {
            self.send_explain(sql, false);
            return;
        }
        match decide(
            &sql,
            self.read_only(),
            self.link.override_on,
            self.confirm_writes_on(),
        ) {
            // A plan request carries no `allow_write`: on a read-only connection the worker keeps
            // every plan request inside the backstop transaction.
            Gate::Run { .. } => self.send_explain(sql, true),
            Gate::Confirm { kind, reason } => self.ask(sql, kind, reason, Asked::ActualPlan),
        }
    }
    /// Whether nothing can start now: a question is open, or there is no connection to send on.
    fn blocked(&self) -> bool {
        self.link.session.server.is_none() || self.confirm.is_some()
    }
    /// Whether a run or a plan request is refused because a query already runs: the reason goes in
    /// the status line, and a request that may go through clears the reason of the last refusal.
    fn refused_while_running(&mut self) -> bool {
        if !self.link.session.is_running() {
            self.run_error = None;
            return false;
        }
        self.run_error = Some(ANOTHER_RUNNING.to_owned());
        true
    }
    /// Opens the question the gate wants asked, naming the database its script runs in and what
    /// confirming it sends; the override is spent by the question it was ticked for.
    fn ask(&mut self, sql: String, kind: ConfirmKind, reason: String, asked: Asked) {
        self.link.override_on = false;
        let database = self
            .link
            .session
            .context
            .as_ref()
            .map_or(String::new(), |context| context.database.clone());
        self.confirm = Some(Question {
            dialog: ConfirmDialog::new(sql, database, kind, reason),
            asked,
        });
    }
    /// Starts the query of a run or a plan request in the tab on screen, under the id the session
    /// hands out: None when that tab belongs to another connection, which leaves the session on what
    /// it said about its last query and puts the reason in the status line.
    fn start_query_in_tab(&mut self) -> Option<u64> {
        let last = self.link.session.status.clone();
        let query_id = self.link.session.start_query();
        if self.tabs.start(self.tab_profile_id(), query_id) {
            return Some(query_id);
        }
        self.link.session.status = last;
        self.run_error = Some(TAB_OF_ANOTHER_CONNECTION.to_owned());
        None
    }
    /// Sends the run the gate allowed: the override is spent by it, the script is filed under the
    /// database it runs in, and the tab on screen is the one its rows belong to. A tab of another
    /// connection gets the refusal in the status line and sends nothing.
    pub(super) fn send_run(&mut self, sql: String, allow_write: bool) {
        self.link.override_on = false;
        self.run_error = None;
        let Some(query_id) = self.start_query_in_tab() else {
            return;
        };
        self.record(&sql);
        self.clear_results();
        self.query_sql = Some(sql.clone());
        self.send(Command::Execute {
            query_id,
            sql,
            allow_write,
        });
    }
    /// Sends the plan request under a new query id, retiring the results of the tab's query it
    /// replaces; the script is not filed in the log — a plan request is not a query the user ran.
    pub(super) fn send_explain(&mut self, sql: String, actual: bool) {
        // An actual plan runs its script and went through the gate like a run, so it spends the
        // write override like a run; an estimated plan runs nothing and leaves the tick for the run
        // it was ticked for.
        if actual {
            self.link.override_on = false;
        }
        self.run_error = None;
        let Some(query_id) = self.start_query_in_tab() else {
            return;
        };
        self.clear_results();
        self.query_sql = Some(sql.clone());
        self.send(Command::Explain {
            query_id,
            sql,
            actual,
        });
    }
    /// Retires what the results area showed of the query before: the next one starts at its first
    /// tab, with its own widths and its own cell open. The tab keeps what it pinned.
    fn clear_results(&mut self) {
        self.tab = ResultsTab::Set(0);
        self.widths.clear();
        self.cell.clear();
        self.copy_error = None;
        self.plan_error = None;
    }
    /// Writes the SQL the table tab on screen stands for into its editor and runs it. The query is
    /// a SELECT, so it goes through the same gate as typed SQL; a filter whose value the query
    /// will not take says so in the status line and sends nothing.
    pub(super) fn run_table_query(&mut self) {
        let Some(table) = self.tabs.active().table.clone() else {
            return;
        };
        match table.sql() {
            Ok(sql) => {
                self.tabs.active().editor.set_text(sql.clone());
                self.run(sql);
            }
            Err(message) => self.run_error = Some(message),
        }
    }
    /// A click on a column header of a table tab: the order cycles in its query and the tab runs
    /// again, because sorting the rows the server already trimmed would lie about the rest. A tab
    /// with no table has no query to order and sends nothing.
    pub(super) fn sort_table_tab(&mut self, column: &str) {
        let Some(mut table) = self.tabs.active().table.clone() else {
            return;
        };
        table.cycle_order(column);
        self.tabs.active().table = Some(table);
        self.run_table_query();
    }
    /// `Filter on column` in a header's menu: a chip for that column with its type's default
    /// operator, its value box taking the keyboard next frame. Nothing runs: an empty value
    /// filters on nothing.
    pub(super) fn add_column_filter(&mut self, column: &str, type_name: &str) {
        let Some(table) = self.tabs.active().table.as_mut() else {
            return;
        };
        table.filters.push(Filter::new(column, type_name));
        self.filter_focus = Some(table.filters.len() - 1);
    }
    /// `Filter on this value` or `Exclude this value` in a cell's menu: the chip comes from the
    /// clicked cell and the tab runs at once, because its value is already known.
    pub(super) fn add_value_filter(
        &mut self,
        column: &str,
        type_name: &str,
        value: Option<&str>,
        exclude: bool,
    ) {
        let Some(table) = self.tabs.active().table.as_mut() else {
            return;
        };
        table
            .filters
            .push(Filter::on_value(column, type_name, value, exclude));
        self.run_table_query();
    }
    /// Files `sql` under the database it runs in and shows it in the log; a query with no database
    /// yet is not recorded, and a store that will not take it says so in the status line.
    fn record(&mut self, sql: &str) {
        let written = match self.link.session.context.as_ref() {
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
    /// Sends `command` to the DB thread; a closed channel means that thread stopped, which ends
    /// the query it was running in the session and in the tab that ran it.
    pub(super) fn send(&mut self, command: Command) {
        let sent = match &self.link.backend {
            Backend::Sql(handle) => handle.commands.send(command),
        };
        if sent.is_ok() {
            return;
        }
        let message = "the database thread stopped";
        self.link.session.status = Status::Failed(message.to_owned());
        self.end_running_tab(message);
    }
    /// Asks the DB thread to stop the query it is running: the flag is the only way to reach a
    /// thread that reads no commands while it is inside a query.
    pub(super) fn request_cancel(&mut self) {
        if !self.link.session.is_running() {
            return;
        }
        self.link.cancel_flag().store(true, Ordering::Relaxed);
        self.link.cancelling = true;
    }
}
