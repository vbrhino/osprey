//! The details view of an index tab: asked for once per connection and index, filed by the query
//! id it was asked under.

use std::collections::HashMap;

use crate::db::protocol::Event;
use crate::es::protocol::EsCommand;
use crate::model::result::ResultSet;

use super::App;

/// The first query id the app asks details under: between the ids the tabs count up from zero and
/// the ids the field listings take, so no answer is taken by the wrong asker.
const FIRST_ID: u64 = 1 << 62;

/// What the app knows of the details of one index.
pub(super) enum IndexDetails {
    /// Asked under this query id; the sets that came in so far.
    Loading(u64, Vec<ResultSet>),
    /// Every set arrived.
    Ready(Vec<ResultSet>),
    /// The cluster refused or could not be reached.
    Failed(String),
}

/// The details of every index the app asked for, per connection.
pub(super) struct IndexDetailsStore {
    by_index: HashMap<(i64, String), IndexDetails>,
    next_id: u64,
}

impl Default for IndexDetailsStore {
    fn default() -> Self {
        Self {
            by_index: HashMap::new(),
            next_id: FIRST_ID,
        }
    }
}

impl IndexDetailsStore {
    /// Drops what was asked and learnt on `profile_id`: a new connection may reach another cluster.
    pub(super) fn forget(&mut self, profile_id: i64) {
        self.by_index.retain(|(id, _), _| *id != profile_id);
    }

    /// What the app knows of `index` on `profile_id`.
    pub(super) fn get(&self, profile_id: i64, index: &str) -> Option<&IndexDetails> {
        self.by_index.get(&(profile_id, index.to_owned()))
    }

    /// Forgets a failure so the next frame asks again.
    pub(super) fn retry_failed(&mut self, profile_id: i64, index: &str) {
        let key = (profile_id, index.to_owned());
        if matches!(self.by_index.get(&key), Some(IndexDetails::Failed(_))) {
            self.by_index.remove(&key);
        }
    }

    /// Files the sets and the end of a query the app asked details under; any other event comes
    /// back unchanged.
    pub(super) fn apply(&mut self, profile_id: i64, event: Event) -> Option<Event> {
        let query_id = match &event {
            Event::ResultStarted { query_id, .. }
            | Event::Rows { query_id, .. }
            | Event::QueryDone { query_id, .. }
            | Event::QueryFailed { query_id, .. } => *query_id,
            _ => return Some(event),
        };
        let Some(state) = self
            .by_index
            .iter_mut()
            .find(|((id, _), state)| {
                *id == profile_id
                    && matches!(state, IndexDetails::Loading(asked, _) if *asked == query_id)
            })
            .map(|(_, state)| state)
        else {
            return Some(event);
        };
        match event {
            Event::Rows { rows, .. } => {
                if let IndexDetails::Loading(_, sets) = state {
                    sets.push(rows);
                }
            }
            Event::QueryDone { .. } => {
                if let IndexDetails::Loading(_, sets) = state {
                    *state = IndexDetails::Ready(std::mem::take(sets));
                }
            }
            Event::QueryFailed { message, .. } => *state = IndexDetails::Failed(message),
            _ => {}
        }
        None
    }
}

impl App {
    /// Asks the Elasticsearch thread for the details of the index the active tab searches, unless
    /// the app has them, is waiting for them or was told they failed.
    pub(super) fn load_index_details(&mut self) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(query)) = (tab.profile_id, tab.index.as_ref()) else {
            return;
        };
        let index = query.index.clone();
        let key = (profile_id, index.clone());
        if self.index_details.by_index.contains_key(&key) {
            return;
        }
        let query_id = self.index_details.next_id;
        self.index_details.next_id += 1;
        self.index_details
            .by_index
            .insert(key, IndexDetails::Loading(query_id, Vec::new()));
        self.send_es(profile_id, EsCommand::IndexDetails { query_id, index });
    }
}

impl App {
    /// Draws the details of the index the active tab searches.
    pub(super) fn show_index_details(&mut self, ui: &mut egui::Ui) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(query)) = (tab.profile_id, tab.index.as_ref()) else {
            return;
        };
        match self.index_details.get(profile_id, &query.index) {
            Some(IndexDetails::Ready(sets)) => draw(ui, sets),
            Some(IndexDetails::Failed(message)) => {
                ui.colored_label(ui.visuals().error_fg_color, message);
            }
            Some(IndexDetails::Loading(..)) | None => {
                ui.spinner();
            }
        }
    }
}

fn draw(ui: &mut egui::Ui, sets: &[ResultSet]) {
    const TITLES: [&str; 3] = ["Summary", "Fields", "Aliases"];
    egui::ScrollArea::both().show(ui, |ui| {
        for (number, (set, title)) in sets.iter().zip(TITLES).enumerate() {
            if number > 0 {
                ui.separator();
            }
            ui.strong(title);
            egui::Grid::new(("index details", number))
                .striped(true)
                .show(ui, |ui| {
                    for column in set.columns() {
                        ui.strong(&column.name);
                    }
                    ui.end_row();
                    for row in 0..set.row_count() {
                        for col in 0..set.columns().len() {
                            ui.label(set.cell(row, col).unwrap_or(""));
                        }
                        ui.end_row();
                    }
                });
        }
    });
}
