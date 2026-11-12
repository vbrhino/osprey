//! The count, sum and average of the block of cells selected in the grid, computed on a thread of
//! its own and shown in the status line.

use std::sync::Arc;

use crate::model::aggregate::{Aggregate, aggregate, describe};
use crate::ui::grid::Selection;

use super::filter;
use super::sort::order_of;
use super::{App, ResultsTab, set_of, slot_index};

/// What the app waits an aggregate thread for: the block, and the rows and order it was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Asking {
    /// Tab the block was selected in.
    tab: u64,
    /// Query the rows came from; a later run makes the answer stale.
    query_id: u64,
    /// Result tab whose set the block lies in.
    slot: ResultsTab,
    /// The selected cell, one corner of the block.
    from: Selection,
    /// The far corner of the block.
    to: Selection,
    /// The column and direction the rows are ordered by; display rows mean other cells after a sort.
    sorted: Option<(usize, bool)>,
    /// The filter the rows are drawn under; display rows mean other cells after it changes.
    filter: Option<u64>,
}

/// What an aggregate thread reports back: the ask it answers, and the aggregate it found.
pub(super) struct Answer {
    /// The ask the thread was started for.
    asking: Asking,
    /// The aggregate of that ask's block.
    result: Aggregate,
}

impl App {
    /// Files every aggregate a thread reported since the last frame; an answer for a block the user
    /// has left changes nothing.
    pub(super) fn drain_aggregates(&mut self) {
        while let Ok(answer) = self.aggregate_rx.try_recv() {
            if let Some((asking, result)) = &mut self.aggregate
                && *asking == answer.asking
            {
                *result = Some(answer.result);
            }
        }
    }

    /// Keeps the aggregate in step with the block selected in `slot`: a new block starts a thread
    /// over a clone of the set, no block drops what was computed.
    pub(super) fn track_aggregate(&mut self, ctx: &egui::Context, slot: ResultsTab) {
        let index = slot_index(self.tabs.active(), slot);
        let (Some(from), Some(to)) = (
            self.cell.get(index).copied().flatten(),
            self.extent.get(index).copied().flatten(),
        ) else {
            self.aggregate = None;
            return;
        };
        let query_id = self.active_query_id();
        let tab = self.tabs.active();
        let order = order_of(tab, self.sorted_slot, self.filtered.as_ref(), slot);
        let asking = Asking {
            tab: tab.id,
            query_id,
            slot,
            from,
            to,
            sorted: match (order, &tab.order) {
                (Some(_), Some((col, descending, _))) => Some((*col, *descending)),
                _ => None,
            },
            filter: filter::serial_of(tab, self.sorted_slot, self.filtered.as_ref(), slot),
        };
        if self
            .aggregate
            .as_ref()
            .is_some_and(|(held, _)| *held == asking)
        {
            return;
        }
        let Some(set) = set_of(tab, slot) else {
            return;
        };
        let (set, order) = (Arc::clone(set), order.map(<[u32]>::to_vec));
        self.aggregate = Some((asking, None));
        let sender = self.aggregate_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let rows = from.row.min(to.row)..from.row.max(to.row) + 1;
            let cols = from.col.min(to.col)..from.col.max(to.col) + 1;
            let result = aggregate(&set, order.as_deref(), rows, cols);
            let _ = sender.send(Answer { asking, result });
            ctx.request_repaint();
        });
    }

    /// The status line's words for the block selected in the grid on screen: nothing while one
    /// cell is selected, "computing" until the thread answers.
    pub(super) fn aggregate_text(&mut self) -> Option<String> {
        let (asking, result) = self.aggregate.as_ref()?;
        if asking.tab != self.tabs.active().id || asking.slot != self.tab {
            return None;
        }
        Some(match result {
            Some(result) => describe(result),
            None => "computing…".to_owned(),
        })
    }
}
