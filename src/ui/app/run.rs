//! A run: the gate that lets it through, the connection it is sent on, and what it leaves in the
//! log.

use std::sync::atomic::Ordering;

use crate::conn::config::DbKey;
use crate::db::catalog::Item;
use crate::db::protocol::Command;
use crate::engine::Kind;
use crate::es::profile::with_profile;
use crate::kv::memory::DEFAULT_SAMPLE;
use crate::kv::protocol::KvCommand;
use crate::sql::slow::{TableFacts, slow_reason};
use crate::sql::table_query::{Filter, TableQuery};
use crate::store::profiles::{Environment, Profile};
use crate::ui::link::Backend;
use crate::ui::run_gate::{ConfirmDialog, ConfirmKind, Gate, decide};
use crate::ui::tabs::SlowFacts;

use super::now_ms;
use super::paused::starting_allowance;
use super::script_pieces::database_pieces;
use super::{App, Asked, Pending, Question, ResultsTab};

/// What the status line says about a run the app refused because a query already runs on that
/// connection.
pub(super) const ANOTHER_RUNNING: &str = "another query is running";

/// What the status line says about a run the app refused because its tab belongs to another
/// connection.
pub(super) const TAB_OF_ANOTHER_CONNECTION: &str = "this tab belongs to another connection";

/// What the status line says about a run in a tab bound to a profile the store no longer holds:
/// there is no connection to open for it.
pub(super) const PROFILE_GONE: &str = "that connection is not saved any more";

/// What the status line says about a confirmed request whose tab is gone: the script was agreed to
/// in a tab the user closed, and running it in the tab now on screen would put its rows where
/// nobody asked for them.
pub(super) const TAB_GONE: &str = "the tab that asked for that run is closed";

/// What the status line says about a plan asked for on a Redis connection: a Redis server has no
/// execution plan to show.
pub(super) const NO_PLAN_FOR_REDIS: &str = "a Redis connection has no execution plan";

/// The text the tab of a memory analysis shows as the query it ran.
const ANALYSE_SCRIPT: &str = "-- memory analysis of a sample of keys";

/// A table the user stopped asking about: the connection it was said on and the table's own name.
pub(super) type SlowTable = (i64, String, String, String);

/// The name `slow_ok` keeps such a table under.
fn slow_table(profile_id: i64, database: &str, schema: &str, table: &str) -> SlowTable {
    (
        profile_id,
        database.to_owned(),
        schema.to_owned(),
        table.to_owned(),
    )
}

impl App {
    /// The run state a connection leaves behind when it opens again: its open question, the
    /// override that was ticked for it, and the setting of the database it ran in belong to that
    /// connection, not the next.
    pub(super) fn retire_run_state(&mut self, profile_id: i64) {
        self.drop_question_of(profile_id);
        if let Some(link) = self.link_mut(profile_id) {
            link.override_on = false;
            link.confirm_writes.clear();
        }
    }
    /// Retires the open question of `profile_id`: its answer would run a script on a connection that
    /// is gone, or in a database it was never asked for.
    pub(super) fn drop_question_of(&mut self, profile_id: i64) {
        if self
            .confirm
            .as_ref()
            .is_some_and(|question| question.profile_id == profile_id)
        {
            self.confirm = None;
        }
    }
    /// Whether the connection of `profile_id` is one the worker gates: the profile it was made from.
    pub(super) fn read_only(&self, profile_id: i64) -> bool {
        self.link(profile_id)
            .is_some_and(|link| link.profile.cfg.read_only)
    }
    /// The write override of the connection of `profile_id`, ticked in its editor bar for the next
    /// run on it.
    pub(super) fn override_on(&self, profile_id: i64) -> bool {
        self.link(profile_id).is_some_and(|link| link.override_on)
    }
    /// Whether the environment of `profile_id` is one where writes are asked about by default.
    fn sensitive(&self, profile_id: i64) -> bool {
        self.link(profile_id).is_some_and(|link| {
            matches!(
                link.profile.environment,
                Environment::Acceptance | Environment::Production
            )
        })
    }
    /// The confirm-before-write setting of `database` on `profile_id` as a run is judged by it: what
    /// the connection shows, else what the store holds, else the default of its environment.
    fn confirm_writes_of(&self, profile_id: i64, database: &str) -> bool {
        let shown = self.link(profile_id).and_then(|link| {
            link.confirm_writes
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(database))
                .map(|(_, on)| *on)
        });
        if let Some(on) = shown {
            return on;
        }
        match self
            .store
            .as_ref()
            .map(|store| store.confirm_writes(profile_id, database))
        {
            Some(Ok(Some(on))) => on,
            Some(Ok(None) | Err(_)) => self.sensitive(profile_id),
            None => false,
        }
    }
    /// The confirm-before-write setting of `key` as the app shows and uses it on `profile_id`: what
    /// the store holds, or the default it stores for a database reached through an environment where
    /// writes are sensitive. Unset means off, and nothing is stored for an environment that is not
    /// sensitive.
    pub(super) fn load_confirm_writes(&mut self, profile_id: i64, key: &DbKey) {
        let sensitive = self.sensitive(profile_id);
        let database = key.database.as_str();
        let stored = self
            .store
            .as_ref()
            .map(|store| store.confirm_writes(profile_id, database));
        let mut failed: Option<String> = None;
        let on = match stored {
            Some(Ok(Some(on))) => on,
            // A database reached through a sensitive environment is asked about before it writes;
            // the default is stored so the tree shows the check that goes with it.
            Some(Ok(None)) if sensitive => {
                match self
                    .store
                    .as_ref()
                    .map(|store| store.set_confirm_writes(profile_id, database, true))
                {
                    Some(Ok(())) => true,
                    Some(Err(error)) => {
                        failed = Some(format!("confirm writes is not saved: {error}"));
                        false
                    }
                    None => false,
                }
            }
            Some(Ok(None)) => false,
            // A setting that cannot be read is unknown, and an unknown database of a sensitive
            // environment is asked about rather than trusted.
            Some(Err(error)) => {
                failed = Some(format!("confirm writes is not shown: {error}"));
                sensitive
            }
            // Without a store there is nothing to keep, and the gate itself still refuses what it
            // refuses.
            None => false,
        };
        if let Some(link) = self.link_mut(profile_id) {
            link.confirm_writes.insert(key.database.clone(), on);
        }
        // The setting of a connection running in the background is its own; a failure to read it is
        // nothing the window has to say about the connection on screen.
        if self.is_active(profile_id) {
            self.settings_error = failed;
        }
    }
    /// Turns confirm-before-write for the database the tab on screen runs in over in the store, and
    /// shows what the store took; a store that refuses leaves the bar on what it still holds, and an
    /// app with no store at all already says in red why nothing is saved.
    pub(super) fn toggle_confirm_writes(&mut self) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        let Some(database) = self.current_database() else {
            return;
        };
        let on = !self.confirm_writes_on(profile_id);
        self.set_confirm_writes(profile_id, &database, on);
    }
    /// Starts `sql` as a query in the tab on screen, through the run gate: what the gate wants asked
    /// about opens a dialog instead of running. A tab whose connection is closed opens that
    /// connection and runs when it is there; while another query runs on it the run is refused with a
    /// word in the status line.
    pub(super) fn run(&mut self, sql: String) {
        self.run_guarded(sql, None);
    }
    /// [`App::run`], with the slow guard's reason for `sql` and the database of the table it reads:
    /// a run the guard has a reason for is asked about once the write gates have let it through.
    fn run_guarded(&mut self, sql: String, slow: Option<(String, String)>) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        // The line of a topic page is the stats read that opened it: running the page again asks for
        // its figures once more, not for the same line as a query whose table the page would hide.
        if self.tabs.active().topic_tab().is_some() {
            self.read_topic_stats(profile_id);
            return;
        }
        if self.link(profile_id).is_none() {
            self.open_for_run(profile_id, sql, None);
            return;
        }
        if self.blocked(profile_id) {
            return;
        }
        if self.refused_while_running(profile_id) {
            return;
        }
        match self.gate_for(profile_id, &sql) {
            (Gate::Run { allow_write }, _) => match slow {
                Some((reason, database)) => self.ask(
                    profile_id,
                    sql,
                    (ConfirmKind::Slow, reason, database),
                    Asked::Run,
                ),
                None => self.send_run(profile_id, sql, allow_write),
            },
            (Gate::Confirm { kind, reason }, database) => {
                self.ask(profile_id, sql, (kind, reason, database), Asked::Run)
            }
        }
    }
    /// Which gate a run of `sql` goes through on `profile_id`, and the database that gate judged:
    /// the engine classifies its own script.
    pub(super) fn gate_for(&self, profile_id: i64, sql: &str) -> (Gate, String) {
        let kind = self.kind(profile_id);
        let read_only = self.read_only(profile_id);
        let override_on = self.override_on(profile_id);
        let context = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|context| context.database.clone())
            .unwrap_or_default();
        let whole = || {
            let current = self.confirm_writes_on(profile_id);
            (
                decide(kind, sql, read_only, override_on, current),
                context.clone(),
            )
        };
        if kind != Kind::Mssql || context.is_empty() {
            return whole();
        }
        // A script that switches database with `USE` is judged piece by piece, each on the setting of
        // the database it runs in; the first piece the gate wants asked about decides.
        let mut first = None;
        for (database, piece) in database_pieces(sql, &context) {
            let gate = decide(
                kind,
                &piece,
                read_only,
                override_on,
                self.confirm_writes_of(profile_id, &database),
            );
            if matches!(gate, Gate::Confirm { .. }) {
                return (gate, database);
            }
            first.get_or_insert((gate, database));
        }
        first.unwrap_or_else(whole)
    }
    /// Starts `sql` as a plan request for the tab on screen. An estimated plan runs nothing, so no
    /// question is asked of it; an actual plan runs the script and goes through the same gate as a
    /// run. A tab whose connection is closed opens that connection first; while another query runs,
    /// the request is refused with the same word as a run.
    pub(super) fn explain(&mut self, sql: String, actual: bool) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        if self.link(profile_id).is_none() {
            self.open_for_run(profile_id, sql, Some(actual));
            return;
        }
        if self.blocked(profile_id) {
            return;
        }
        if self.refused_while_running(profile_id) {
            return;
        }
        if !self.kind(profile_id).caps().explain {
            self.run_error = Some(NO_PLAN_FOR_REDIS.to_owned());
            return;
        }
        if !actual {
            self.send_explain(profile_id, sql, false);
            return;
        }
        match self.gate_for(profile_id, &sql) {
            // A plan request carries no `allow_write`: on a read-only connection the worker keeps
            // every plan request inside the backstop transaction.
            (Gate::Run { .. }, _) => self.send_explain(profile_id, sql, true),
            (Gate::Confirm { kind, reason }, database) => {
                self.ask(profile_id, sql, (kind, reason, database), Asked::ActualPlan)
            }
        }
    }
    /// Holds the request the tab on screen asked for and opens the connection it belongs to: the
    /// profile comes back from the store, its password from its keychain entry, and nothing is sent
    /// for a profile the store no longer holds.
    fn open_for_run(&mut self, profile_id: i64, sql: String, plan: Option<bool>) {
        let Some(profile) = self.stored_profile(profile_id) else {
            self.run_error = Some(PROFILE_GONE.to_owned());
            return;
        };
        self.pending = Some(Pending {
            tab: self.tabs.active().id,
            profile_id,
            sql,
            plan,
        });
        self.connect(profile);
        if self.link(profile_id).is_none() {
            self.pending = None;
        }
    }
    /// The saved profile of `profile_id`, as the store holds it.
    fn stored_profile(&self, profile_id: i64) -> Option<Profile> {
        let profiles = self
            .store
            .as_ref()
            .and_then(|store| store.profiles().ok())?;
        profiles
            .into_iter()
            .find(|profile| profile.id == Some(profile_id))
    }
    /// Carries out what a tab asked for while its connection was still opening, once that connection
    /// names the database it runs in: a tab the user left behind is not run in.
    pub(super) fn run_pending(&mut self) {
        let Some(held) = self.pending.take() else {
            return;
        };
        let active = self.tabs.active();
        if active.id != held.tab || active.profile_id != Some(held.profile_id) {
            return;
        }
        if !self.link_ready(held.profile_id) {
            self.pending = Some(held);
            return;
        }
        match held.plan {
            None => self.run(held.sql),
            Some(actual) => self.explain(held.sql, actual),
        }
    }
    /// Whether nothing can start on `profile_id` now: a question is open, or its connection has no
    /// server to run on.
    pub(super) fn blocked(&self, profile_id: i64) -> bool {
        self.confirm.is_some()
            || !self
                .link(profile_id)
                .is_some_and(|link| link.session.server.is_some())
    }
    /// Whether a run or a plan request is refused because a query already runs on `profile_id`: the
    /// reason goes in the status line, and a request that may go through clears the reason of the
    /// last refusal.
    pub(super) fn refused_while_running(&mut self, profile_id: i64) -> bool {
        if !self
            .link(profile_id)
            .is_some_and(|link| link.session.is_running())
        {
            self.run_error = None;
            return false;
        }
        self.run_error = Some(ANOTHER_RUNNING.to_owned());
        true
    }
    /// Opens the question the gate wants asked, naming the database its script runs in, the
    /// connection it goes back to, the tab whose query it is, and what confirming it sends; the
    /// override is spent by the question it was ticked for.
    pub(super) fn ask(
        &mut self,
        profile_id: i64,
        sql: String,
        (kind, reason, database): (ConfirmKind, String, String),
        asked: Asked,
    ) {
        if let Some(link) = self.link_mut(profile_id) {
            link.override_on = false;
        }
        self.confirm = Some(Question {
            dialog: ConfirmDialog::new(sql, database, kind, reason),
            asked,
            profile_id,
            tab: self.tabs.active().id,
        });
    }
    /// Starts the query of a run or a plan request in the tab on screen, under the id the session of
    /// `profile_id` hands out: None when that tab belongs to another connection, which leaves the
    /// session on what it said about its last query and puts the reason in the status line.
    /// `keeps_rows` runs the query on top of the sets the tab already shows, for a read that appends
    /// the next page to them instead of starting a new result.
    pub(super) fn start_query_in_tab(&mut self, profile_id: i64, keeps_rows: bool) -> Option<u64> {
        let last = self.link(profile_id)?.session.status.clone();
        let query_id = self
            .link_mut(profile_id)
            .map(|link| link.session.start_query())?;
        let started = if keeps_rows {
            self.tabs.continue_run(profile_id, query_id)
        } else {
            self.tabs.start(profile_id, query_id)
        };
        if started {
            self.paused.remove(&profile_id);
            self.start_allowance(profile_id);
            return Some(query_id);
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.session.status = last;
        }
        self.run_error = Some(TAB_OF_ANOTHER_CONNECTION.to_owned());
        None
    }

    /// Gives the SQL run that starts on `profile_id` the allowance of the row limit.
    fn start_allowance(&self, profile_id: i64) {
        if let Some(Backend::Sql(handle)) = self.link(profile_id).map(|link| &link.backend) {
            handle.allowance.store(
                starting_allowance(self.settings.row_limit),
                Ordering::Relaxed,
            );
        }
    }
    /// Sends the run the gate allowed: the override is spent by it, the script is filed under the
    /// database it runs in, and the tab on screen is the one its rows belong to. A tab of another
    /// connection gets the refusal in the status line and sends nothing.
    pub(super) fn send_run(&mut self, profile_id: i64, sql: String, allow_write: bool) {
        self.start_run(profile_id, sql, allow_write, false);
    }
    /// [`App::send_run`], or with `refresh` the run of an auto-refresh: it leaves the query log and
    /// the results area (open cell, widths, plan comparison) as they are, and spends no override.
    pub(super) fn start_run(
        &mut self,
        profile_id: i64,
        sql: String,
        allow_write: bool,
        refresh: bool,
    ) {
        if !refresh && let Some(link) = self.link_mut(profile_id) {
            link.override_on = false;
        }
        self.run_error = None;
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        if !refresh {
            self.record(profile_id, &sql);
        }
        let statistics = self.io_time;
        if let Some(link) = self.link_mut(profile_id) {
            link.session_set.apply(&sql);
        }
        if !refresh {
            self.clear_results();
        }
        self.query_sql = Some(sql.clone());
        let sent = if self.profile_search && self.kind(profile_id) == Kind::Elastic {
            with_profile(&sql)
        } else {
            sql
        };
        let stopped = self.link(profile_id).is_some_and(|link| {
            !link
                .backend
                .execute(query_id, sent, allow_write, statistics)
        });
        if stopped {
            self.thread_stopped(profile_id);
        }
    }
    /// Sends the plan request under a new query id, retiring the results of the tab's query it
    /// replaces; the script is not filed in the log — a plan request is not a query the user ran.
    pub(super) fn send_explain(&mut self, profile_id: i64, sql: String, actual: bool) {
        // An actual plan runs its script and went through the gate like a run, so it spends the
        // write override like a run; an estimated plan runs nothing and leaves the tick for the run
        // it was ticked for.
        if actual && let Some(link) = self.link_mut(profile_id) {
            link.override_on = false;
        }
        self.run_error = None;
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        self.clear_results();
        self.query_sql = Some(sql.clone());
        self.send_to(
            profile_id,
            Command::Explain {
                query_id,
                sql,
                actual,
            },
        );
    }
    /// Starts the memory analysis of the Redis connection of the tab on screen: the sampled keys
    /// come back as result sets of that tab, and Cancel stops the scan. Another engine, a busy
    /// connection or an open question sends nothing.
    pub(super) fn analyse(&mut self) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        if self.kind(profile_id) != Kind::Redis
            || self.blocked(profile_id)
            || self.refused_while_running(profile_id)
        {
            return;
        }
        let Some(query_id) = self.start_query_in_tab(profile_id, false) else {
            return;
        };
        self.clear_results();
        self.query_sql = Some(ANALYSE_SCRIPT.to_owned());
        self.send_kv(
            profile_id,
            KvCommand::Analyse {
                query_id,
                sample: DEFAULT_SAMPLE,
            },
        );
    }
    /// Retires what the results area showed of the query before: the next one starts at its first
    /// tab, with its own widths and its own cell open. The tab keeps what it pinned.
    pub(super) fn clear_results(&mut self) {
        self.tab = ResultsTab::Set(0);
        self.widths.clear();
        self.forms.clear();
        self.cell.clear();
        self.copy_error = None;
        self.plan_error = None;
        self.plan_compare = None;
    }
    /// Writes the SQL the table tab on screen stands for into its editor and runs it. The query is
    /// a SELECT, so it goes through the same gate as typed SQL; a run the guard finds worth asking
    /// about is asked about before it goes out, and a filter whose value the query will not take
    /// says so in the status line and sends nothing.
    pub(super) fn run_table_query(&mut self) {
        let Some(table) = self.tabs.active().table().cloned() else {
            return;
        };
        let slow = self.slow_question(&table);
        match table.sql() {
            Ok(sql) => {
                self.tabs.active().editor.set_text(sql.clone());
                self.run_guarded(sql, slow);
            }
            Err(message) => self.run_error = Some(message),
        }
    }
    /// Why the query of `table` may read its whole table, and the database that table lives in:
    /// None while the tab has no facts or is still waiting for them, None when the guard finds the
    /// run cheap, and None when the user already said not to ask about this table.
    fn slow_question(&mut self, table: &TableQuery) -> Option<(String, String)> {
        let threshold = self.settings.slow_rows;
        if self.slow_asked(table) {
            return None;
        }
        let facts = match self.tabs.active().slow.as_ref()? {
            SlowFacts::Ready(facts) => facts,
            SlowFacts::Loading(_) | SlowFacts::Unknown => return None,
        };
        let reason = slow_reason(table, facts.rows, &facts.leads, threshold)?;
        Some((reason, table.database.clone()))
    }
    /// Whether the user asked not to be asked about `table` again this session, on the connection
    /// of the tab on screen.
    fn slow_asked(&mut self, table: &TableQuery) -> bool {
        let Some(profile_id) = self.tabs.active().profile_id else {
            return false;
        };
        self.slow_ok.contains(&slow_table(
            profile_id,
            &table.database,
            &table.schema,
            &table.table,
        ))
    }
    /// Remembers that the user asked not to be asked about the table of the tab on screen again
    /// this session; it belongs to that connection, not to the next one opened to the same server.
    pub(super) fn keep_slow_ok(&mut self) {
        let (Some(profile_id), Some(table)) = (
            self.tabs.active().profile_id,
            self.tabs.active().table().cloned(),
        ) else {
            return;
        };
        self.slow_ok.insert(slow_table(
            profile_id,
            &table.database,
            &table.schema,
            &table.table,
        ));
    }
    /// Asks the DB thread what the table of the tab on screen holds and how it is indexed, unless
    /// that tab has its facts, is waiting for them, or was told they cannot be read: one reading
    /// per opened tab, none per click. The row count the tree already lists travels with the ask, so
    /// a table whose row was opened there is not counted a second time.
    pub(super) fn load_slow_facts(&mut self) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(table)) = (tab.profile_id, tab.table()) else {
            return;
        };
        if tab.slow.is_some() {
            return;
        }
        let (database, schema, table) = (
            table.database.clone(),
            table.schema.clone(),
            table.table.clone(),
        );
        let rows = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.explorer_mut())
            .and_then(|explorer| explorer.object_rows(&database, &schema, &table));
        self.slow_id += 1;
        let request_id = self.slow_id;
        self.tabs.active().slow = Some(SlowFacts::Loading(request_id));
        self.send_to(
            profile_id,
            Command::SlowFacts {
                request_id,
                database,
                schema,
                table,
                rows,
            },
        );
    }
    /// Files what the server said of a table under the tab that asked for it; the answer to a tab
    /// since closed is dropped. A reading that failed leaves the tab with nothing to ask with, so
    /// its runs go out unasked.
    pub(super) fn file_slow_facts(&mut self, request_id: u64, facts: Option<TableFacts>) {
        if let Some(tab) = self.tabs.awaiting_slow_facts(request_id) {
            tab.slow = Some(match facts {
                Some(facts) => SlowFacts::Ready(facts),
                None => SlowFacts::Unknown,
            });
        }
    }
    /// A click on a column header of a table tab: the order cycles in its query and the tab runs
    /// again, because sorting the rows the server already trimmed would lie about the rest. A tab
    /// with no table has no query to order and sends nothing.
    pub(super) fn sort_table_tab(&mut self, column: &str) {
        let Some(table) = self.tabs.active().table_mut() else {
            return;
        };
        table.cycle_order(column);
        self.run_table_query();
    }
    /// `Filter on column` in a header's menu: a chip for that column with its type's default
    /// operator, its value box taking the keyboard next frame. Nothing runs: an empty value filters
    /// on nothing.
    pub(super) fn add_column_filter(&mut self, column: &str, type_name: &str) {
        let Some(table) = self.tabs.active().table_mut() else {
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
        let Some(table) = self.tabs.active().table_mut() else {
            return;
        };
        table
            .filters
            .push(Filter::on_value(column, type_name, value, exclude));
        self.run_table_query();
    }
    /// Files `sql` under the database it runs in and shows it in the log; a query with no database
    /// yet is not recorded, and a store that will not take it says so in the status line.
    fn record(&mut self, profile_id: i64, sql: &str) {
        let written = match self
            .link(profile_id)
            .and_then(|link| link.session.context.clone())
        {
            Some(key) => self
                .store
                .as_ref()
                .map(|store| store.record_query(&key, sql, now_ms())),
            None => None,
        };
        match written {
            Some(Ok(())) => self.reload_history_of_context(profile_id),
            Some(Err(error)) => {
                self.history_error = Some(format!("history is not saved: {error}"));
            }
            None => {}
        }
    }
    /// Asks the DB thread of the connection of the tab on screen to stop the query it is running:
    /// the flag is the only way to reach a thread that reads no commands while it is inside a query.
    pub(super) fn request_cancel(&mut self) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        if self.cancel_run_on() {
            return;
        }
        if !self
            .link(profile_id)
            .is_some_and(|link| link.session.is_running())
        {
            return;
        }
        if let Some(link) = self.link_mut(profile_id) {
            link.cancel_flag().store(true, Ordering::Relaxed);
            link.cancelling = true;
        }
    }
    /// Whether writes to the database the tab on screen runs in are confirmed first: what its
    /// connection holds for it, which is what the bar above it shows.
    pub(super) fn confirm_writes_on(&self, profile_id: i64) -> bool {
        self.link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .is_some_and(|context| self.confirm_writes_of(profile_id, &context.database))
    }
    /// Turns confirm-before-write for `database` of `profile_id` over in the store and shows the
    /// tree what it took; a store that refuses leaves the app on what it still holds.
    pub(super) fn set_confirm_writes(&mut self, profile_id: i64, database: &str, on: bool) {
        let written = self
            .store
            .as_ref()
            .map(|store| store.set_confirm_writes(profile_id, database, on));
        match written {
            Some(Ok(())) => {
                if let Some(link) = self.link_mut(profile_id) {
                    link.confirm_writes.insert(database.to_owned(), on);
                }
                self.settings_error = None;
            }
            Some(Err(error)) => {
                self.settings_error = Some(format!("confirm writes is not saved: {error}"));
            }
            None => {}
        }
    }
    /// The stored setting of every database the tree of `profile_id` just listed, so its menu shows
    /// the check where the store has one.
    pub(super) fn show_confirm_writes_of(&mut self, profile_id: i64, databases: &[Item]) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let read = databases
            .iter()
            .map(|database| {
                (
                    database.name.clone(),
                    store.confirm_writes(profile_id, &database.name),
                )
            })
            .collect::<Vec<_>>();
        for (database, setting) in read {
            match setting {
                Ok(on) => {
                    if let Some(link) = self.link_mut(profile_id) {
                        link.confirm_writes.insert(database, on.unwrap_or(false));
                    }
                }
                Err(error) => {
                    if self.is_active(profile_id) {
                        self.settings_error = Some(format!("confirm writes is not shown: {error}"));
                    }
                }
            }
        }
    }
}
