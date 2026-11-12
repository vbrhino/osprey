//! Ordering the rows of one result set locally: the ask, the thread that answers it, and the set
//! the row order lands on.

use std::sync::Arc;

use crate::model::result::ResultSet;
use crate::model::sort::{sort_order, value_kind};
use crate::ui::session::Status;
use crate::ui::tabs::Tab;

use super::{App, ResultsTab, filter, set_of};

/// What the app waits a sort thread for: the tab and the result tab its header was clicked in, the
/// query those rows came from, and the column and direction they were asked to be ordered in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Asking {
    /// Tab the header was clicked in.
    tab: u64,
    /// Query the rows on screen came from; a later run makes the answer stale.
    query_id: u64,
    /// Result tab whose set was ordered.
    slot: ResultsTab,
    /// Column the rows were sorted on.
    col: usize,
    /// Whether that column was sorted descending.
    descending: bool,
}

/// What a sort thread reports back: the ask it answers, and the row order it found for it.
pub(super) struct Answer {
    /// The ask the thread was started for.
    asking: Asking,
    /// Row order of that ask's set: display row `i` shows source row `order[i]`.
    order: Vec<u32>,
}

/// What a click on a column header does to the order of the set it was clicked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// Order these rows on that column, ascending.
    Ascending,
    /// Order them again, the other way.
    Descending,
    /// Draw them in the order the server sent them.
    Off,
    /// Nothing happens: the tab's rows are still arriving.
    Ignored,
}

impl App {
    /// Hands every row order a sort thread reported since the last frame to the tab that asked for
    /// it; an answer the app has moved on from changes nothing.
    pub(super) fn drain_sorts(&mut self) {
        while let Ok(answer) = self.sort_rx.try_recv() {
            self.apply_sort(answer);
        }
    }

    /// A click on a header of a tab whose SQL is typed by hand: its order cycles ascending,
    /// descending, off, and the row order for the new one is computed on a thread of its own with a
    /// clone of the set. While that tab streams its rows the click is ignored: an order over the
    /// rows received so far would drop the ones that arrive after it.
    pub(super) fn sort_local(&mut self, ctx: &egui::Context, slot: ResultsTab, col: usize) {
        let next = self.next_order(slot, col);
        if next == Next::Ignored {
            return;
        }
        if next == Next::Off {
            self.tabs.active().order = None;
            self.sorted_slot = None;
            self.sort = None;
            return;
        }
        let descending = next == Next::Descending;
        let query_id = self.active_query_id();
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, slot) else {
            return;
        };
        let Some(column) = set.columns().get(col) else {
            return;
        };
        let asking = Asking {
            tab: tab.id,
            query_id,
            slot,
            col,
            descending,
        };
        let (type_name, set) = (column.type_name.clone(), Arc::clone(set));
        self.sort = Some(asking);
        let sender = self.sort_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let order = sort_order(&set, col, value_kind(&type_name), descending);
            let _ = sender.send(Answer { asking, order });
            ctx.request_repaint();
        });
    }

    /// What the header of `col` does to the order of `slot`: a column not ordered yet starts
    /// ascending, an ordered column turns around and then turns the order off, and a column of
    /// another set starts over — the order of another set says nothing about these rows. Ignored
    /// while the tab on screen still streams its rows.
    fn next_order(&mut self, slot: ResultsTab, col: usize) -> Next {
        if matches!(self.tabs.active().status, Status::Running { .. }) {
            return Next::Ignored;
        }
        match self.sorted_of(slot) {
            Some((sorted, descending)) if sorted == col && descending => Next::Off,
            Some((sorted, _)) if sorted == col => Next::Descending,
            _ => Next::Ascending,
        }
    }

    /// The order the tab on screen holds for `slot`: its `order` field, and only while that order
    /// was computed for this very set — a tab keeps one order, so the app remembers which of its
    /// sets the permutation belongs to.
    fn sorted_of(&mut self, slot: ResultsTab) -> Option<(usize, bool)> {
        local_sort(self.tabs.active(), self.sorted_slot, slot)
            .map(|&(col, descending, _)| (col, descending))
    }

    /// Files the row order a thread found on the tab and set that asked for it. An answer for an
    /// ask the app replaced, or for a tab, a set or a query the user has moved on from, is stale
    /// and lands nowhere: it permutes rows that are no longer on screen.
    fn apply_sort(&mut self, answer: Answer) {
        let Some(asking) = self.sort.filter(|asked| *asked == answer.asking) else {
            return;
        };
        self.sort = None;
        let query_id = self.active_query_id();
        let tab = self.tabs.active();
        if tab.id != asking.tab || self.tab != asking.slot || query_id != asking.query_id {
            return;
        }
        tab.order = Some((asking.col, asking.descending, answer.order));
        self.sorted_slot = Some((asking.tab, asking.slot));
    }
}

/// The row order to draw `slot` of `tab` with: the rows its filter kept, in the order they were
/// filtered in, else the tab's permutation, and only while it was computed for that set.
pub(super) fn order_of<'a>(
    tab: &'a Tab,
    sorted_slot: Option<(u64, ResultsTab)>,
    filtered: Option<&'a filter::Answer>,
    slot: ResultsTab,
) -> Option<&'a [u32]> {
    filter::order_in(tab, sorted_slot, filtered, slot)
        .or_else(|| local_sort(tab, sorted_slot, slot).map(|(_, _, order)| order.as_slice()))
}

/// The local sort of `tab`: column, direction and permutation, and only while it was computed for
/// the set in `slot`.
pub(super) fn local_sort(
    tab: &Tab,
    sorted_slot: Option<(u64, ResultsTab)>,
    slot: ResultsTab,
) -> Option<&(usize, bool, Vec<u32>)> {
    (sorted_slot == Some((tab.id, slot)))
        .then_some(tab.order.as_ref())
        .flatten()
}

/// The row of the set behind display row `row`; None when the order does not reach that row.
pub(super) fn source_row(order: Option<&[u32]>, row: usize) -> Option<usize> {
    order.map_or(Some(row), |order| order.get(row).map(|&row| row as usize))
}

/// The rows of `set` the order shows: as many as it permutes.
pub(super) fn display_rows(set: &ResultSet, order: Option<&[u32]>) -> usize {
    order.map_or(set.row_count(), |order| order.len().min(set.row_count()))
}
