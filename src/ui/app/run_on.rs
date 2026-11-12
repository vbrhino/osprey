//! Run on…: one script on several open connections, one tab each. Every connection judges the
//! script by its own gate and confirm setting; a question is asked per connection, in turn, and a
//! "no" or a failure on one leaves the others running.

use std::collections::VecDeque;

use crate::ui::profiles::profile_color;
use crate::ui::run_gate::Gate;
use crate::ui::session::Status;
use crate::ui::theme;

use super::params::{CANCEL, RUN};
use super::run::ANOTHER_RUNNING;
use super::{App, Asked};

/// The button of the editor bar that opens the connection picker, and the title of its window.
pub(super) const RUN_ON: &str = "Run on…";

/// What the tab of a connection says when its question was answered with no.
pub(super) const NOT_CONFIRMED: &str = "not run: not confirmed";

/// What the tab of a connection says when Cancel came before its turn.
pub(super) const STOPPED: &str = "cancelled";

/// What the tab of a connection says when it had no server to run on.
pub(super) const NOT_READY: &str = "not run: the connection is not ready";

/// The connection picker: every open connection, and whether it is ticked.
pub(super) struct Picker {
    /// Profile id and tick, in the order the connections were opened.
    ticked: Vec<(i64, bool)>,
}

/// A script running on several connections.
pub(super) struct RunOn {
    /// The script every tab runs.
    sql: String,
    /// The tabs not started yet, each with the profile it runs on.
    waiting: VecDeque<(u64, i64)>,
    /// Every tab of the run, each with the profile it runs on.
    tabs: Vec<(u64, i64)>,
}

impl App {
    /// Opens the picker over the open connections, none ticked.
    pub(super) fn open_run_on(&mut self) {
        let ticked = self
            .links
            .iter()
            .filter_map(|link| link.profile.id)
            .map(|id| (id, false))
            .collect();
        self.run_on_picker = Some(Picker { ticked });
    }

    /// The picker window: a tick and a colour pill per open connection.
    pub(super) fn show_run_on_picker(&mut self, ctx: &egui::Context) {
        let Some(picker) = self.run_on_picker.as_mut() else {
            return;
        };
        let (mut run, mut cancel) = (false, false);
        let links = &self.links;
        egui::Window::new(RUN_ON).show(ctx, |ui| {
            for (id, on) in &mut picker.ticked {
                let Some(link) = links.iter().find(|link| link.profile.id == Some(*id)) else {
                    continue;
                };
                ui.horizontal(|ui| {
                    ui.checkbox(on, &link.profile.name);
                    theme::pill(
                        ui,
                        link.profile.environment.label(),
                        profile_color(&link.profile),
                    );
                });
            }
            ui.horizontal(|ui| {
                run = ui.button(RUN).clicked();
                cancel = ui.button(CANCEL).clicked();
            });
        });
        if run {
            let chosen: Vec<i64> = picker
                .ticked
                .iter()
                .filter(|(_, on)| *on)
                .map(|(id, _)| *id)
                .collect();
            self.run_on_picker = None;
            let sql = self.tabs.active().editor.text.clone();
            self.run_on(sql, &chosen);
        } else if cancel {
            self.run_on_picker = None;
        }
    }

    /// Opens a tab on each of `profiles` with `sql` in it and starts them: each connection runs
    /// the script through its own gate, and one that wants a question asked holds the rest of the
    /// queue until it is answered.
    pub(super) fn run_on(&mut self, sql: String, profiles: &[i64]) {
        if self.run_on.is_some() || profiles.is_empty() {
            return;
        }
        let mut tabs = Vec::new();
        for &profile_id in profiles {
            let Some(name) = self.link(profile_id).map(|link| link.profile.name.clone()) else {
                continue;
            };
            self.tabs.add_for(Some(profile_id));
            let tab = self.tabs.active();
            tab.title = name;
            tab.editor.set_text(sql.clone());
            tabs.push((tab.id, profile_id));
        }
        // The connections that ask nothing start first: a question on one holds the queue only for
        // the connections that ask one too.
        let (asking, quiet): (Vec<_>, Vec<_>) =
            tabs.iter().copied().partition(|(_, profile_id)| {
                matches!(self.gate_for(*profile_id, &sql).0, Gate::Confirm { .. })
            });
        self.run_on = Some(RunOn {
            sql,
            waiting: quiet.into_iter().chain(asking).collect(),
            tabs,
        });
        self.continue_run_on();
    }

    /// Starts the waiting tabs in turn, until a connection asks a question: the answer starts the
    /// rest. A connection that cannot run says so in its own tab and the queue goes on.
    pub(super) fn continue_run_on(&mut self) {
        while self.confirm.is_none() {
            let Some(run) = self.run_on.as_mut() else {
                return;
            };
            let Some((tab, profile_id)) = run.waiting.pop_front() else {
                return;
            };
            let sql = run.sql.clone();
            if !self.show_tab(tab) {
                continue;
            }
            if let Some(reason) = self.cannot_start(profile_id) {
                self.tabs.active().status = Status::Failed(reason.to_owned());
                continue;
            }
            match self.gate_for(profile_id, &sql) {
                (Gate::Run { allow_write }, _) => self.send_run(profile_id, sql, allow_write),
                (Gate::Confirm { kind, reason }, database) => {
                    self.ask(profile_id, sql, (kind, reason, database), Asked::Run);
                }
            }
        }
    }

    /// Why the connection of `profile_id` cannot take the script now.
    fn cannot_start(&self, profile_id: i64) -> Option<&'static str> {
        let link = self.link(profile_id)?;
        if link.session.is_running() {
            return Some(ANOTHER_RUNNING);
        }
        link.session.server.is_none().then_some(NOT_READY)
    }

    /// Marks the tab of a question answered with no, and goes on with the queue.
    pub(super) fn declined_in_run_on(&mut self, tab: u64) {
        if self
            .run_on
            .as_ref()
            .is_some_and(|run| run.tabs.iter().any(|(id, _)| *id == tab))
        {
            self.fail_tab(tab, NOT_CONFIRMED);
        }
    }

    /// Stops the whole run the tab on screen belongs to: the queue is dropped, the open question of
    /// the run with it, and every connection of the run that still runs is told to cancel. False
    /// when the tab on screen is not part of a run on several connections.
    pub(super) fn cancel_run_on(&mut self) -> bool {
        let shown = self.tabs.active().id;
        let Some(run) = self
            .run_on
            .take_if(|run| run.tabs.iter().any(|(id, _)| *id == shown))
        else {
            return false;
        };
        if self
            .confirm
            .as_ref()
            .is_some_and(|question| run.tabs.iter().any(|(id, _)| *id == question.tab))
        {
            self.confirm = None;
        }
        for (tab, _) in &run.waiting {
            self.fail_tab(*tab, STOPPED);
        }
        self.show_tab(shown);
        for (_, profile_id) in &run.tabs {
            if let Some(link) = self.link_mut(*profile_id)
                && link.session.is_running()
            {
                link.cancel_flag()
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                link.cancelling = true;
            }
        }
        true
    }

    /// Forgets the run once nothing of it is left to start, ask or wait for.
    pub(super) fn retire_run_on(&mut self) {
        let Some(run) = self.run_on.as_ref() else {
            return;
        };
        let asking = self
            .confirm
            .as_ref()
            .is_some_and(|question| run.tabs.iter().any(|(id, _)| *id == question.tab));
        let running = run.tabs.iter().any(|(_, profile_id)| {
            self.link(*profile_id)
                .is_some_and(|link| link.session.is_running())
        });
        if run.waiting.is_empty() && !asking && !running {
            self.run_on = None;
        }
    }

    /// Ends tab `id` with `reason` as its status.
    fn fail_tab(&mut self, id: u64, reason: &str) {
        if self.show_tab(id) {
            self.tabs.active().status = Status::Failed(reason.to_owned());
        }
    }
}
