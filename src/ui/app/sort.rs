//! Ordering the rows of one result set locally: the ask, the thread that answers it, and the tab
//! the row order lands on.

use crate::model::result::ResultSet;
use crate::model::sort::{sort_order, value_kind};
use crate::ui::session::Status;
use crate::ui::tabs::Tab;

use super::{App, ResultsTab, set_of};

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

impl App {
    /// Hands every row order a sort thread reported since the last frame to the tab that asked for
    /// it; an answer the app has moved on from changes nothing.
    pub(super) fn drain_sorts(&mut self) {
        for answer in self.sort_rx.try_iter().collect::<Vec<_>>() {
            self.apply_sort(answer);
        }
    }

    /// A click on a header of a tab whose SQL is typed by hand: its order cycles ascending,
    /// descending, off, and the row order for the new one is computed on a thread of its own with a
    /// clone of the set. While that tab streams its rows the click is ignored: an order over the
    /// rows received so far would drop the ones that arrive after it.
    pub(super) fn sort_local(&mut self, ctx: &egui::Context, slot: ResultsTab, col: usize) {
        let Some((descending, type_name, set)) = self.sort_request(slot, col) else {
            return;
        };
        let asking = Asking {
            tab: self.tabs.active().id,
            query_id: self.session.query_id,
            slot,
            col,
            descending,
        };
        self.sort = Some(asking);
        let sender = self.sort_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let order = sort_order(&set, col, value_kind(&type_name), descending);
            let _ = sender.send(Answer { asking, order });
            ctx.request_repaint();
        });
    }

    /// The direction the header of `col` cycles the tab on screen to, with the server type of that
    /// column and a clone of the set to order; None when the tab streams its rows, has no such
    /// column, or cycles its order off — which happens here, leaving nothing to compute.
    fn sort_request(&mut self, slot: ResultsTab, col: usize) -> Option<(bool, String, ResultSet)> {
        let tab = self.tabs.active();
        if matches!(tab.status, Status::Running { .. }) {
            return None;
        }
        // the cycle: a column not sorted yet starts ascending, an ascending column turns around,
        // a descending one turns the order off
        let (descending, turning_off) = match tab.order.as_ref() {
            Some(&(sorted, descending, _)) if sorted == col => (!descending, descending),
            _ => (false, false),
        };
        let set = set_of(tab, slot).cloned()?;
        let column = set.columns().get(col)?;
        if turning_off {
            self.tabs.active().order = None;
            self.sort = None;
            return None;
        }
        Some((descending, column.type_name.clone(), set))
    }

    /// Files the row order a thread found on the tab that asked for it. An answer for an ask the
    /// app replaced, or for a tab, a set or a query the user has moved on from, is stale and lands
    /// nowhere: it permutes rows that are no longer on screen.
    fn apply_sort(&mut self, answer: Answer) {
        let Some(asking) = self.sort.filter(|asked| *asked == answer.asking) else {
            return;
        };
        self.sort = None;
        let tab = self.tabs.active();
        if tab.id != asking.tab
            || self.tab != asking.slot
            || self.session.query_id != asking.query_id
        {
            return;
        }
        tab.order = Some((asking.col, asking.descending, answer.order));
    }
}

/// The row order `tab` draws, copies and exports its sets in; None while it sorts nothing.
pub(super) fn order_of(tab: &Tab) -> Option<&[u32]> {
    tab.order.as_ref().map(|(_, _, order)| order.as_slice())
}

/// The row of the set behind display row `row`; None when the order does not reach that row.
pub(super) fn source_row(order: Option<&[u32]>, row: usize) -> Option<usize> {
    order.map_or(Some(row), |order| order.get(row).map(|&row| row as usize))
}

/// The rows of `set` the order shows: as many as it permutes.
pub(super) fn display_rows(set: &ResultSet, order: Option<&[u32]>) -> usize {
    order.map_or(set.row_count(), |order| order.len().min(set.row_count()))
}
