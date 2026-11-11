//! Filtering the rows of the set on screen locally: the box Ctrl+F opens, the thread that finds the
//! matching rows, and the row order they land on.

use crate::model::filter::filter_rows;
use crate::ui::icons;
use crate::ui::session::Status;
use crate::ui::tabs::Tab;
use crate::ui::theme;

use super::{App, ResultsTab, set_of};

/// Hover text of the button that closes the filter box.
const CLOSE_FILTER: &str = "Close filter";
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

/// What the app waits a filter thread for: where the rows are, how they were ordered and what they
/// must contain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Asking {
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
    /// The text a row must contain.
    needle: String,
}

impl Asking {
    /// Whether `other` filters the same rows in the same order, whatever text it looks for.
    fn same_rows(&self, other: &Asking) -> bool {
        Asking {
            needle: String::new(),
            ..self.clone()
        } == Asking {
            needle: String::new(),
            ..other.clone()
        }
    }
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
        self.asking.tab == tab.id
            && self.asking.slot == slot
            && self.asking.sorted == sorted
            && set_of(tab, slot).is_some_and(|set| set.row_count() == self.asking.rows)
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
    let sorted = (sorted_slot == Some((tab.id, slot)))
        .then(|| {
            tab.order
                .as_ref()
                .map(|&(col, descending, _)| (col, descending))
        })
        .flatten();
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
    /// on from changes nothing.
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
    }

    /// Ctrl+F on a result set opens the filter box and puts the keyboard in it.
    pub(super) fn open_filter_on_shortcut(&mut self, ui: &egui::Ui) {
        if !matches!(self.tab, ResultsTab::Set(_) | ResultsTab::Pinned(_)) {
            return;
        }
        let asked = ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        if asked {
            self.filter_box.get_or_insert_with(FilterBox::default).focus = true;
        }
    }

    /// The box above the grid: the text, how many rows it keeps of how many there are, and a
    /// button that closes it. Esc closes it too, and closing it shows every row again.
    pub(super) fn show_filter_box(&mut self, ui: &mut egui::Ui) {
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
                    .map_or("…".to_owned(), |order| grouped(order.len()));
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

    /// Keeps the filter thread in step with the box and the rows on screen: a new text, a new order
    /// or new rows start a thread over a clone of the set, an emptied or closed box drops the
    /// filter. Nothing is filtered while the tab still streams its rows.
    pub(super) fn sync_filter(&mut self, ctx: &egui::Context) {
        let Some(wanted) = self.wanted_filter() else {
            self.filtered = None;
            self.filtering = None;
            return;
        };
        if self
            .filtered
            .as_ref()
            .is_some_and(|held| !held.asking.same_rows(&wanted))
        {
            self.filtered = None;
        }
        if self
            .filtered
            .as_ref()
            .is_some_and(|held| held.asking == wanted)
            || self.filtering.as_ref() == Some(&wanted)
        {
            return;
        }
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, wanted.slot) else {
            return;
        };
        let base = (self.sorted_slot == Some((tab.id, wanted.slot)))
            .then(|| tab.order.as_ref().map(|(_, _, order)| order.clone()))
            .flatten();
        let set = set.clone();
        self.filtering = Some(wanted.clone());
        let sender = self.filter_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let order = filter_rows(&set, base.as_deref(), &wanted.needle);
            let _ = sender.send(Answer {
                asking: wanted,
                order,
                serial: 0,
            });
            ctx.request_repaint();
        });
    }

    /// What the box asks of the set on screen: None without text, without a set, or while the tab
    /// still streams its rows.
    fn wanted_filter(&mut self) -> Option<Asking> {
        let needle = self.filter_box.as_ref()?.text.clone();
        if needle.is_empty()
            || !matches!(self.tab, ResultsTab::Set(_) | ResultsTab::Pinned(_))
            || matches!(self.tabs.active().status, Status::Running { .. })
        {
            return None;
        }
        let query_id = self.active_query_id();
        let slot = self.tab;
        let tab = self.tabs.active();
        let set = set_of(tab, slot)?;
        let sorted = (self.sorted_slot == Some((tab.id, slot)))
            .then(|| {
                tab.order
                    .as_ref()
                    .map(|&(col, descending, _)| (col, descending))
            })
            .flatten();
        Some(Asking {
            tab: tab.id,
            query_id,
            slot,
            rows: set.row_count(),
            sorted,
            needle,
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
