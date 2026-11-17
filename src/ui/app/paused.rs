//! A run held at its row allowance: the bar that offers more rows, all of them, or a stop.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

use crate::conn::config::ConnConfig;
use crate::db::protocol::Event;
use crate::sql::count::count_query;
use crate::ui::link::Backend;
use crate::ui::run_gate::Gate;

use super::App;
use super::passwords::Lookup;
use super::run_on::STOPPED;

/// Button of the paused bar that lifts the allowance for good.
pub(super) const LOAD_ALL: &str = "Load all";

/// Button of the paused bar that cancels the run and keeps the rows.
pub(super) const STOP: &str = "Stop";

/// Question the paused bar asks before it lifts the allowance.
pub(super) const LOAD_ALL_ASK: &str = "The total is unknown. Load all?";

/// What the bar says while the rows are being counted.
pub(super) const COUNTING: &str = "Counting rows…";

/// Starts a count: the connection settings, the `COUNT_BIG` query, the flag its link raises when
/// it closes, and the window to repaint when the answer is in.
pub(super) type CountRows = Box<
    dyn Fn(ConnConfig, String, Arc<AtomicBool>, egui::Context) -> Receiver<Result<u64, String>>,
>;

/// Answer of the question that lifts the allowance.
pub(super) const YES: &str = "Yes";

/// Answer of the question that leaves the run paused.
pub(super) const NO: &str = "No";

/// A run the worker holds at its row allowance.
#[derive(Debug)]
pub(super) struct Pause {
    query_id: u64,
    rows: u64,
    asking_all: bool,
    stopped: bool,
    count: Count,
}

/// How far the count of a run's rows has come.
#[derive(Debug)]
enum Count {
    /// Nobody asked yet.
    Idle,
    /// On its way from its own connection.
    Counting(Receiver<Result<u64, String>>),
    /// The total number of rows.
    Known(u64),
    /// The run cannot be counted, or the count failed.
    Unknown,
}

/// What the user pressed on the paused bar.
enum BarAction {
    More,
    AskAll,
    Back,
    ConfirmAll,
    Stop,
}

/// The allowance a run starts with: the row limit, or none for a limit of 0.
pub(super) fn starting_allowance(limit: u64) -> u64 {
    if limit == 0 { u64::MAX } else { limit }
}

/// `rows` in groups of three digits, as the bar and the status line write counts.
pub(super) fn format_count(rows: u64) -> String {
    let digits = rows.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(' ');
        }
        grouped.push(digit);
    }
    grouped
}

impl App {
    /// Notes that the run `query_id` of `profile_id` waits at `rows`; a pause of a run the session
    /// no longer follows is dropped.
    pub(super) fn run_paused(&mut self, profile_id: i64, query_id: u64, rows: u64) {
        if self.follows(profile_id, query_id) {
            self.paused.insert(
                profile_id,
                Pause {
                    query_id,
                    rows,
                    asking_all: false,
                    stopped: false,
                    count: Count::Idle,
                },
            );
        }
    }

    /// The pause of the run `profile_id` is on now; None once that run has ended or been replaced.
    fn pause_of(&self, profile_id: i64) -> Option<&Pause> {
        let pause = self.paused.get(&profile_id)?;
        self.follows(profile_id, pause.query_id).then_some(pause)
    }

    /// Whether the session of `profile_id` is still running `query_id`.
    fn follows(&self, profile_id: i64, query_id: u64) -> bool {
        self.link(profile_id)
            .is_some_and(|link| link.session.query_id == query_id && link.session.is_running())
    }

    /// Rows loaded so far by the paused run of the tab on screen; None when it is not paused.
    pub(super) fn paused_rows(&mut self) -> Option<u64> {
        let profile_id = self.tabs.active().profile_id?;
        let cancelling = self.link(profile_id)?.cancelling;
        let pause = self.pause_of(profile_id).filter(|_| !cancelling)?;
        let (query_id, rows) = (pause.query_id, pause.rows);
        let active = self.tabs.active().id;
        let ran_here = self
            .tabs
            .running(profile_id, query_id)
            .is_some_and(|tab| tab.id == active);
        ran_here.then_some(rows)
    }

    /// Gives a cancelled run that the user stopped at a pause the words they stopped it with.
    pub(super) fn stopped_by_user(&mut self, profile_id: i64, event: Event) -> Event {
        let Event::QueryFailed { query_id, message } = event else {
            return event;
        };
        let stopped_at = self
            .paused
            .get(&profile_id)
            .filter(|pause| pause.stopped && pause.query_id == query_id && message == STOPPED)
            .map(|pause| pause.rows);
        let message = match stopped_at {
            Some(rows) => {
                self.paused.remove(&profile_id);
                format!("stopped at {} rows", format_count(rows))
            }
            None => message,
        };
        Event::QueryFailed { query_id, message }
    }

    /// The bar above the results of the paused run: how far it got and what to do next.
    pub(super) fn show_paused_bar(&mut self, ui: &mut egui::Ui) {
        let Some(rows) = self.paused_rows() else {
            return;
        };
        let Some(profile_id) = self.tabs.active().profile_id else {
            return;
        };
        let limit = self.settings.row_limit;
        self.poll_count(profile_id);
        let asking = self
            .pause_of(profile_id)
            .is_some_and(|pause| pause.asking_all);
        let question = self.question_of(profile_id, rows);
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(format!("Paused at {} rows —", format_count(rows)));
            if asking {
                ui.label(&question);
                if question != COUNTING && ui.button(YES).clicked() {
                    chosen = Some(BarAction::ConfirmAll);
                }
                if ui.button(NO).clicked() {
                    chosen = Some(BarAction::Back);
                }
            } else {
                if limit > 0
                    && ui
                        .button(format!("Load {} more", format_count(limit)))
                        .clicked()
                {
                    chosen = Some(BarAction::More);
                }
                if ui.button(LOAD_ALL).clicked() {
                    chosen = Some(BarAction::AskAll);
                }
                if ui.button(STOP).clicked() {
                    chosen = Some(BarAction::Stop);
                }
            }
        });
        match chosen {
            Some(BarAction::More) => self.load_more(profile_id, limit),
            Some(BarAction::AskAll) => self.ask_all(profile_id, ui.ctx()),
            Some(BarAction::Back) => self.back_from_all(profile_id),
            Some(BarAction::ConfirmAll) => self.load_all(profile_id),
            Some(BarAction::Stop) => self.stop_paused(profile_id),
            None => {}
        }
    }

    /// Shows the question that lifts the allowance and starts counting the rows it would load.
    fn ask_all(&mut self, profile_id: i64, ctx: &egui::Context) {
        let count = match self.start_count(profile_id, ctx) {
            Some(receiver) => Count::Counting(receiver),
            None => Count::Unknown,
        };
        if let Some(pause) = self.paused.get_mut(&profile_id) {
            pause.asking_all = true;
            pause.count = count;
        }
    }

    /// Hides the question; the run stays paused and a count still on its way is dropped.
    fn back_from_all(&mut self, profile_id: i64) {
        if let Some(pause) = self.paused.get_mut(&profile_id) {
            pause.asking_all = false;
            pause.count = Count::Idle;
        }
    }

    /// Asks a connection of its own for the number of rows the paused run's query returns; None
    /// when the query cannot be counted, the gate would not let the count through, or the
    /// password is out of reach.
    fn start_count(
        &self,
        profile_id: i64,
        ctx: &egui::Context,
    ) -> Option<Receiver<Result<u64, String>>> {
        let query = count_query(self.query_sql.as_deref()?)?;
        if !matches!(self.gate_for(profile_id, &query).0, Gate::Run { .. }) {
            return None;
        }
        let link = self.link(profile_id)?;
        let mut cfg = link.profile.cfg.clone();
        cfg.password = match link.profile.id {
            Some(id) if self.session_passwords.contains_key(&id) => {
                self.session_passwords[&id].clone()
            }
            Some(id) => match self.read_password(id) {
                Lookup::Found(password) => password.unwrap_or_default(),
                Lookup::Ask { .. } | Lookup::Locked => return None,
            },
            None => String::new(),
        };
        if let Some(context) = &link.session.context {
            cfg.database = Some(context.database.clone());
        }
        Some((self.count_rows)(
            cfg,
            query,
            Arc::clone(link.cancel_flag()),
            ctx.clone(),
        ))
    }

    /// Takes in the answer of a count that has arrived.
    fn poll_count(&mut self, profile_id: i64) {
        let Some(pause) = self.paused.get_mut(&profile_id) else {
            return;
        };
        let Count::Counting(receiver) = &pause.count else {
            return;
        };
        pause.count = match receiver.try_recv() {
            Ok(Ok(total)) => Count::Known(total),
            Ok(Err(_)) | Err(TryRecvError::Disconnected) => Count::Unknown,
            Err(TryRecvError::Empty) => return,
        };
    }

    /// The question the bar asks before it lifts the allowance of a run paused at `rows`.
    fn question_of(&self, profile_id: i64, rows: u64) -> String {
        match self.pause_of(profile_id).map(|pause| &pause.count) {
            Some(Count::Counting(_)) => COUNTING.to_owned(),
            Some(Count::Known(total)) => format!(
                "About {} rows ({} more). Load all?",
                format_count(*total),
                format_count(total.saturating_sub(rows))
            ),
            _ => LOAD_ALL_ASK.to_owned(),
        }
    }

    /// Lets the run read `limit` rows more before it pauses again.
    fn load_more(&mut self, profile_id: i64, limit: u64) {
        let Some(Backend::Sql(handle)) = self.link(profile_id).map(|link| &link.backend) else {
            return;
        };
        let _ = handle
            .allowance
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |held| {
                Some(held.saturating_add(limit))
            });
        self.paused.remove(&profile_id);
    }

    /// Lets the run read to its end.
    fn load_all(&mut self, profile_id: i64) {
        let Some(Backend::Sql(handle)) = self.link(profile_id).map(|link| &link.backend) else {
            return;
        };
        handle.allowance.store(u64::MAX, Ordering::Relaxed);
        self.paused.remove(&profile_id);
    }

    /// Cancels the paused run; the rows already loaded stay.
    fn stop_paused(&mut self, profile_id: i64) {
        if let Some(link) = self.link_mut(profile_id) {
            link.cancel_flag().store(true, Ordering::Relaxed);
            link.cancelling = true;
        }
        if let Some(pause) = self.paused.get_mut(&profile_id) {
            pause.stopped = true;
        }
    }
}
