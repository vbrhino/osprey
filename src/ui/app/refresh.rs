//! A result tab that runs its script again every so often, and the comparison of a run with the
//! one before it.

use std::collections::HashMap;
use std::time::Duration;

use crate::diag;
use crate::model::delta::{changed_cells, compare};
use crate::model::result::ResultSet;
use crate::ui::run_gate::Gate;
use crate::ui::session::Status;

use super::export::menu_label;
use super::{App, ResultsTab};

/// The intervals the refresh menu offers, in seconds.
const CHOICES: [u64; 3] = [10, 30, 60];

/// The shortest time between two runs of a refresh, in seconds: a smaller choice is lifted to it.
const MIN_EVERY: f64 = 10.0;

/// How long a refresh that cannot send yet waits before it looks again.
const RETRY: Duration = Duration::from_secs(1);

/// What the button of the refresh menu is called.
pub(super) const REFRESH: &str = "Refresh";

/// The entry of the refresh menu that ends the loop.
pub(super) const STOP_REFRESH: &str = "Stop refreshing";

/// The entry of the refresh menu that sets the last two runs side by side as differences.
pub(super) const COMPARE_WITH_PREVIOUS: &str = "Compare with previous run";

/// What the status line says about a refresh that stopped because the gate wants its script asked
/// about, or would write.
pub(super) const REFRESH_NEEDS_THE_GATE: &str =
    "refresh stopped: only a read-only script the gate lets through unasked is run again";

/// What the status line says about a refresh that stopped because its connection is closed.
pub(super) const REFRESH_CONNECTION_CLOSED: &str = "refresh stopped: the connection is closed";

/// What the status line says when there is nothing to compare yet or the script has no key.
pub(super) const NOTHING_TO_COMPARE: &str = "no previous run to compare with";

/// The refresh of one tab: the script it runs again, when, and the last two results it saw.
pub(super) struct Refresh {
    /// The script of the tab when the refresh began.
    sql: String,
    /// The column the script's header diffs by.
    delta_key: Option<String>,
    /// Seconds between the end of a run and the start of the next.
    every: f64,
    /// The clock time the next run is due.
    next_at: f64,
    /// Whether a run this refresh sent has not been taken in yet.
    awaiting: bool,
    /// The first set of the last run this refresh took in, and when it came in.
    current: Option<(ResultSet, f64)>,
    /// The run before it.
    previous: Option<(ResultSet, f64)>,
    /// The cells of `current` that differ from `previous`.
    changed: Vec<(usize, usize)>,
}

impl Refresh {
    /// A refresh of `sql` every `every` seconds, never fewer than ten, whose first run is due at `now`.
    fn new(sql: String, delta_key: Option<String>, every: u64, now: f64) -> Self {
        Self {
            sql,
            delta_key,
            every: (every as f64).max(MIN_EVERY),
            next_at: now,
            awaiting: false,
            current: None,
            previous: None,
            changed: Vec::new(),
        }
    }

    /// The cells of the newest result that differ from the run before, as (row, column).
    pub(super) fn changed(&self) -> &[(usize, usize)] {
        &self.changed
    }

    /// Takes in the first set of a finished run seen at `now`, and schedules the next run.
    fn take_in(&mut self, set: Option<&ResultSet>, now: f64) {
        self.awaiting = false;
        self.next_at = now + self.every;
        let Some(set) = set else {
            return;
        };
        self.previous = self.current.take();
        self.changed = self
            .previous
            .as_ref()
            .map(|(before, _)| changed_cells(before, set, self.delta_key.as_deref()))
            .unwrap_or_default();
        self.current = Some((set.clone(), now));
    }
}

/// The refreshes of the tabs, by tab id.
pub(super) type Refreshes = HashMap<u64, Refresh>;

impl App {
    /// Runs the refresh step for the frame at the window's clock and wakes the window up when the
    /// next run is due.
    pub(super) fn tick_refresh(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|input| input.time);
        if let Some(wait) = self.refresh_step(now) {
            ctx.request_repaint_after(wait);
        }
    }

    /// One look at the refresh of the tab on screen at clock time `now`: takes in a finished run,
    /// stops on a failed one, and sends the next run when it is due. Returns how long until it
    /// has to look again. A tab that is not on screen, or was closed, loses its refresh.
    pub(super) fn refresh_step(&mut self, now: f64) -> Option<Duration> {
        if self.refreshes.is_empty() {
            return None;
        }
        let id = self.tabs.active().id;
        self.refreshes.retain(|tab, _| *tab == id);
        if !self.refreshes.contains_key(&id) {
            return None;
        }
        match self.tabs.active().status {
            Status::Failed(_) => {
                self.refreshes.remove(&id);
                return None;
            }
            Status::Running { .. } => return Some(RETRY),
            Status::Done { .. } | Status::Idle => {}
        }
        self.take_in_finished(id, now);
        let next_at = self.refreshes.get(&id)?.next_at;
        if now < next_at {
            return Some(Duration::from_secs_f64(next_at - now));
        }
        self.send_refresh(id, now)
    }

    /// Files the first set of the run `id` sent as its newest result.
    fn take_in_finished(&mut self, id: u64, now: f64) {
        let Some(state) = self.refreshes.get_mut(&id) else {
            return;
        };
        if state.awaiting {
            state.take_in(self.tabs.active().sets.first().map(AsRef::as_ref), now);
        }
    }

    /// Sends the run of `id` that is due, unless the connection, the gate or a busy connection says
    /// otherwise: a refresh that cannot go on says why in the status line and ends.
    fn send_refresh(&mut self, id: u64, now: f64) -> Option<Duration> {
        let sql = self.refreshes.get(&id)?.sql.clone();
        let Some(profile_id) = self.sync_active_tab() else {
            self.refreshes.remove(&id);
            return None;
        };
        let connected = self
            .link(profile_id)
            .is_some_and(|link| link.session.server.is_some());
        if !connected {
            return self.stop_refresh(id, REFRESH_CONNECTION_CLOSED);
        }
        let reads_only = self.kind(profile_id).check_read_only(&sql).is_ok();
        let unasked = matches!(
            self.gate_for(profile_id, &sql).0,
            Gate::Run { allow_write: false }
        );
        if !(reads_only && unasked) {
            return self.stop_refresh(id, REFRESH_NEEDS_THE_GATE);
        }
        let busy = self.confirm.is_some()
            || self
                .link(profile_id)
                .is_some_and(|link| link.session.is_running());
        if busy {
            return Some(RETRY);
        }
        self.start_run(profile_id, sql, false, true);
        if let Some(state) = self.refreshes.get_mut(&id) {
            state.awaiting = true;
            state.changed.clear();
            state.next_at = now + state.every;
        }
        Some(RETRY)
    }

    /// Ends the refresh of `id` with `message` in the status line.
    fn stop_refresh(&mut self, id: u64, message: &str) -> Option<Duration> {
        self.refreshes.remove(&id);
        self.run_error = Some(message.to_owned());
        None
    }

    /// Ends the refresh of the tab on screen.
    pub(super) fn end_refresh(&mut self) {
        let id = self.tabs.active().id;
        self.refreshes.remove(&id);
    }

    /// Starts refreshing the tab on screen every `seconds` (never fewer than ten): the first run is
    /// due at once, so both runs a comparison needs come from the loop and are timed by it.
    pub(super) fn start_refresh(&mut self, seconds: u64, now: f64) {
        let tab = self.tabs.active();
        let id = tab.id;
        let sql = tab.editor.text.clone();
        self.sync_active_tab();
        let key = diag::parse(&sql, "", self.tab_kind()).and_then(|script| script.delta_key);
        self.refreshes
            .insert(id, Refresh::new(sql, key, seconds, now));
    }

    /// Pins the difference between the last two runs of the tab on screen as a result of its own.
    pub(super) fn compare_with_previous(&mut self) {
        let id = self.tabs.active().id;
        let compared = self.refreshes.get(&id).and_then(|state| {
            let key = state.delta_key.as_deref()?;
            let (before, before_at) = state.previous.as_ref()?;
            let (now, now_at) = state.current.as_ref()?;
            compare(before, now, key, now_at - before_at)
        });
        let Some(set) = compared else {
            self.run_error = Some(NOTHING_TO_COMPARE.to_owned());
            return;
        };
        let tab = self.tabs.active();
        let title = format!("Compare {}", tab.title);
        tab.pinned.push((title, std::sync::Arc::new(set)));
        self.tab = ResultsTab::Pinned(tab.pinned.len() - 1);
    }

    /// The refresh menu of the tab on screen: the intervals, Stop, and `Compare with previous run`
    /// for a script with a `delta-key`; beside it, how many cells the last run changed.
    pub(super) fn show_refresh_menu(&mut self, ui: &mut egui::Ui) {
        let tab = self.tabs.active();
        let id = tab.id;
        // a folder table has no command to run again: its rows come from the menu that opened it.
        if tab.profile_id.is_none()
            || tab.folder_tab().is_some()
            || (tab.sets.is_empty() && !self.refreshes.contains_key(&id))
        {
            return;
        }
        let now = ui.ctx().input(|input| input.time);
        let active = self.refreshes.get(&id);
        let every = active.map(|state| state.every as u64);
        let keyed = active.is_some_and(|state| state.delta_key.is_some());
        let comparable = active.is_some_and(|state| state.previous.is_some());
        let changed = active.map(|state| state.changed.len());
        let mut chosen = None;
        let mut stop = false;
        let mut compare = false;
        ui.menu_button(
            menu_label(crate::ui::icons::ARROW_CLOCKWISE, REFRESH),
            |ui| {
                for seconds in CHOICES {
                    let label = format!("Every {seconds} s");
                    if ui.selectable_label(every == Some(seconds), label).clicked() {
                        ui.close();
                        chosen = Some(seconds);
                    }
                }
                if every.is_some() && ui.button(STOP_REFRESH).clicked() {
                    ui.close();
                    stop = true;
                }
                if keyed
                    && ui
                        .add_enabled(comparable, egui::Button::new(COMPARE_WITH_PREVIOUS))
                        .clicked()
                {
                    ui.close();
                    compare = true;
                }
            },
        );
        if let Some(changed) = changed {
            ui.weak(format!("{changed} changed"));
        }
        if let Some(seconds) = chosen {
            self.start_refresh(seconds, now);
        }
        if stop {
            self.end_refresh();
        }
        if compare {
            self.compare_with_previous();
        }
    }
}
