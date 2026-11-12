//! Filtering the rows of the set on screen locally: the box Ctrl+F opens, the thread that finds the
//! matching rows, and the row order they land on.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::model::filter::filter_rows;
use crate::ui::icons;
use crate::ui::session::Status;
use crate::ui::tabs::Tab;
use crate::ui::theme;

use super::sort::local_sort;
use super::{App, ResultsTab, set_of};

/// Hover text of the button that closes the filter box.
const CLOSE_FILTER: &str = "Close filter";
/// How long the text of the box stands still before a thread filters the set: typing a word
/// starts one scan, not one per letter.
const FILTER_DEBOUNCE: Duration = Duration::from_millis(150);
/// Hint in the empty filter box.
const HINT: &str = "Filter rows";

/// The filter box: what the user typed, and whether it takes the keyboard on the next frame.
#[derive(Default)]
pub(super) struct FilterBox {
    /// The text a row must contain, in any cell.
    text: String,
    /// Whether the box asks for the keyboard this frame.
    focus: bool,
}

/// The rows a filter is asked of: where they are and how they are ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rows {
    /// Tab the filter was asked in.
    tab: u64,
    /// Query the rows on screen came from; a later run makes the answer stale.
    query_id: u64,
    /// Result tab whose set was filtered.
    slot: ResultsTab,
    /// Rows the set held; rows that arrive later are not in the answer.
    rows: usize,
    /// The column and direction the rows were ordered by, which the answer keeps.
    sorted: Option<(usize, bool)>,
}

/// What the app waits a filter thread for: the rows, and the text a row must contain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asking {
    /// The rows to filter.
    rows: Rows,
    /// The text a row must contain.
    needle: String,
}

/// What a filter thread reports back: the ask it answers, and the rows it kept.
pub(super) struct Answer {
    /// The ask the thread was started for.
    asking: Asking,
    /// Display row `i` shows source row `order[i]`; the order of the sorted rows is kept.
    order: Vec<u32>,
    /// Which answer this is among those the app took in, so a block computed over one is not
    /// mistaken for a block over the next.
    serial: u64,
}

impl Answer {
    /// Whether the rows this answer kept are the rows of `slot` of `tab`, drawn in the order they
    /// were filtered in.
    fn holds(&self, tab: &Tab, slot: ResultsTab, sorted: Option<(usize, bool)>) -> bool {
        let rows = &self.asking.rows;
        rows.tab == tab.id
            && rows.slot == slot
            && rows.sorted == sorted
            && set_of(tab, slot).is_some_and(|set| set.row_count() == rows.rows)
    }
}

/// The answer that applies to `slot` of `tab` now: its filter, while the rows and their order are
/// still the ones it was found in.
pub(super) fn live<'a>(
    tab: &Tab,
    sorted_slot: Option<(u64, ResultsTab)>,
    filtered: Option<&'a Answer>,
    slot: ResultsTab,
) -> Option<&'a Answer> {
    let sorted = local_sort(tab, sorted_slot, slot).map(|&(col, descending, _)| (col, descending));
    filtered.filter(|answer| answer.holds(tab, slot, sorted))
}

/// The row order the filter gives `slot` of `tab`, if it filters it.
pub(super) fn order_in<'a>(
    tab: &Tab,
    sorted_slot: Option<(u64, ResultsTab)>,
    filtered: Option<&'a Answer>,
    slot: ResultsTab,
) -> Option<&'a [u32]> {
    live(tab, sorted_slot, filtered, slot).map(|answer| answer.order.as_slice())
}

/// Which filter the rows on screen are drawn under, for a computation that must start over when it
/// changes.
pub(super) fn serial_of(
    tab: &Tab,
    sorted_slot: Option<(u64, ResultsTab)>,
    filtered: Option<&Answer>,
    slot: ResultsTab,
) -> Option<u64> {
    live(tab, sorted_slot, filtered, slot).map(|answer| answer.serial)
}

impl App {
    /// Hands the rows a filter thread kept to the app; an answer to a question the app has moved
    /// on from changes nothing, and neither does a filter of rows a new run of the tab replaced.
    pub(super) fn drain_filters(&mut self) {
        while let Ok(mut answer) = self.filter_rx.try_recv() {
            if self.filtering.as_ref() != Some(&answer.asking) {
                continue;
            }
            self.filtering = None;
            self.filter_serial += 1;
            answer.serial = self.filter_serial;
            self.filtered = Some(answer);
        }
        let (active, query_id) = (self.tabs.active().id, self.active_query_id());
        if self.filtered.as_ref().is_some_and(|held| {
            held.asking.rows.tab == active && held.asking.rows.query_id != query_id
        }) {
            self.filtered = None;
        }
    }

    /// Ctrl+F on a result set opens the filter box and puts the keyboard in it; the text already
    /// typed stays.
    pub(super) fn open_filter_on_shortcut(&mut self, ui: &egui::Ui) {
        if !self.shows_set() {
            return;
        }
        let asked = ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        if asked {
            self.filter_box.get_or_insert_with(FilterBox::default).focus = true;
        }
    }

    /// Whether the results area draws a result set, which is what a filter applies to.
    fn shows_set(&self) -> bool {
        matches!(self.tab, ResultsTab::Set(_) | ResultsTab::Pinned(_))
    }

    /// The box above the grid: the text, how many rows it keeps of how many there are, and a
    /// button that closes it. Esc closes it too, and closing it shows every row again.
    pub(super) fn show_filter_box(&mut self, ui: &mut egui::Ui) {
        if !self.shows_set() {
            return;
        }
        let Some(filter) = &mut self.filter_box else {
            return;
        };
        let mut close = false;
        ui.horizontal(|ui| {
            ui.label(icons::MAGNIFYING_GLASS);
            let response = ui.add(
                egui::TextEdit::singleline(&mut filter.text)
                    .hint_text(HINT)
                    .desired_width(240.0),
            );
            if std::mem::take(&mut filter.focus) {
                response.request_focus();
            }
            // the text edit gives up the keyboard on Esc, so the key is read on the frame it does.
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                close = true;
            }
            let tab = self.tabs.active();
            if !filter.text.is_empty()
                && let Some(set) = set_of(tab, self.tab)
            {
                let kept = order_in(tab, self.sorted_slot, self.filtered.as_ref(), self.tab)
                    .map_or_else(|| "…".to_owned(), |order| grouped(order.len()));
                ui.weak(format!("{kept} of {}", grouped(set.row_count())));
            }
            if theme::icon_button(ui, icons::X, CLOSE_FILTER).clicked() {
                close = true;
            }
        });
        if close {
            self.filter_box = None;
        }
    }

    /// Keeps the filter thread in step with the box and the rows on screen: once the text has stood
    /// still for a moment, or the rows or their order changed, a thread starts over a clone of the
    /// set and the one it replaces is told to stop. An emptied or closed box drops the filter.
    /// Nothing is filtered while the tab still streams its rows.
    pub(super) fn sync_filter(&mut self, ctx: &egui::Context) {
        let Some(rows) = self.wanted_rows() else {
            self.drop_filter();
            return;
        };
        let text = self
            .filter_box
            .as_ref()
            .map_or("", |held| held.text.as_str());
        let current = |asking: &Asking| asking.rows == rows && asking.needle == text;
        if self
            .filtered
            .as_ref()
            .is_some_and(|held| held.asking.rows != rows)
        {
            self.filtered = None;
        }
        if self
            .filtered
            .as_ref()
            .is_some_and(|held| current(&held.asking))
            || self.filtering.as_ref().is_some_and(current)
        {
            self.filter_wait = None;
            return;
        }
        if self.filtering.take().is_some() {
            self.filter_cancel.store(true, Ordering::Relaxed);
        }
        let started = match &self.filter_wait {
            Some((asking, since)) if current(asking) => *since,
            _ => {
                let since = Instant::now();
                self.filter_wait = Some((
                    Asking {
                        rows,
                        needle: text.to_owned(),
                    },
                    since,
                ));
                since
            }
        };
        let waited = started.elapsed();
        if waited < FILTER_DEBOUNCE {
            ctx.request_repaint_after(FILTER_DEBOUNCE - waited);
            return;
        }
        let Some((wanted, _)) = self.filter_wait.take() else {
            return;
        };
        self.start_filter(ctx, wanted);
    }

    /// Starts the thread that filters the set on screen as `wanted` asks.
    fn start_filter(&mut self, ctx: &egui::Context, wanted: Asking) {
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, wanted.rows.slot) else {
            return;
        };
        let base =
            local_sort(tab, self.sorted_slot, wanted.rows.slot).map(|(_, _, order)| order.clone());
        let set = Arc::clone(set);
        self.filter_cancel = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&self.filter_cancel);
        self.filtering = Some(wanted.clone());
        let sender = self.filter_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let order = filter_rows(&set, base.as_deref(), &wanted.needle, &cancel);
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let _ = sender.send(Answer {
                asking: wanted,
                order,
                serial: 0,
            });
            ctx.request_repaint();
        });
    }

    /// Forgets the filter, the one being found and the one being waited for, and stops the thread.
    fn drop_filter(&mut self) {
        self.filtered = None;
        self.filtering = None;
        self.filter_wait = None;
        self.filter_cancel.store(true, Ordering::Relaxed);
    }

    /// The rows the box asks to filter: None without text, without a set, or while the tab still
    /// streams its rows.
    fn wanted_rows(&mut self) -> Option<Rows> {
        if self
            .filter_box
            .as_ref()
            .is_none_or(|held| held.text.is_empty())
            || !self.shows_set()
            || matches!(self.tabs.active().status, Status::Running { .. })
        {
            return None;
        }
        let query_id = self.active_query_id();
        let slot = self.tab;
        let tab = self.tabs.active();
        let set = set_of(tab, slot)?;
        Some(Rows {
            tab: tab.id,
            query_id,
            slot,
            rows: set.row_count(),
            sorted: local_sort(tab, self.sorted_slot, slot)
                .map(|&(col, descending, _)| (col, descending)),
        })
    }
}

/// `n` with a space between its thousands: `1 204 000`.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    out
}
