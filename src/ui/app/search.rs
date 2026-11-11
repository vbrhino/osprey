//! Index tabs: the mapping types that pick their clauses, the search their box, chips and order
//! stand for, and the runs those set off.

use std::collections::{BTreeMap, HashMap};

use crate::db::protocol::Event;
use crate::es::index_query::{IndexQuery, operators};
use crate::es::protocol::EsCommand;
use crate::sql::table_query::Filter;

use super::App;

/// The first request id the app asks fields under: far above the ids the index tree counts up from
/// zero, so neither ever takes the other's answer.
const FIRST_ID: u64 = 1 << 63;

/// The mapping types the app asked for itself, per connection and index: an index tab opened
/// without its index ever being expanded in the tree still needs them.
pub(super) struct IndexFields {
    /// The listings on their way: connection and index → request id.
    asked: HashMap<(i64, String), u64>,
    /// Field → ES mapping type of every index whose listing came back.
    types: HashMap<(i64, String), BTreeMap<String, String>>,
    next_id: u64,
}

impl Default for IndexFields {
    fn default() -> Self {
        Self {
            asked: HashMap::new(),
            types: HashMap::new(),
            next_id: FIRST_ID,
        }
    }
}

impl IndexFields {
    /// Drops what was asked and learnt on `profile_id`: a new connection may reach another cluster.
    pub(super) fn forget(&mut self, profile_id: i64) {
        self.asked.retain(|(id, _), _| *id != profile_id);
        self.types.retain(|(id, _), _| *id != profile_id);
    }

    /// Files the answer to a listing the app asked for; any other event changes nothing. A failed
    /// listing is asked again the next time its index opens.
    pub(super) fn apply(&mut self, profile_id: i64, event: &Event) {
        let (request_id, index, items) = match event {
            Event::EsListed {
                request_id,
                index: Some(index),
                items,
            } => (*request_id, index, Some(items)),
            Event::EsListFailed {
                request_id,
                index: Some(index),
                ..
            } => (*request_id, index, None),
            _ => return,
        };
        let key = (profile_id, index.clone());
        if self.asked.get(&key) != Some(&request_id) {
            return;
        }
        self.asked.remove(&key);
        if let Some(items) = items {
            let types = items
                .iter()
                .map(|item| (item.name.clone(), item.detail.clone()))
                .collect();
            self.types.insert(key, types);
        }
    }
}

impl App {
    /// Asks the Elasticsearch thread of `profile_id` for the mapping of `index`, unless the tree
    /// or an earlier ask already has it or has it on its way.
    pub(super) fn ask_index_fields(&mut self, profile_id: i64, index: &str) {
        let key = (profile_id, index.to_owned());
        let in_tree = self
            .link(profile_id)
            .is_some_and(|link| link.indices.fields(index).is_some());
        if in_tree
            || self.index_fields.types.contains_key(&key)
            || self.index_fields.asked.contains_key(&key)
        {
            return;
        }
        let request_id = self.index_fields.next_id;
        self.index_fields.next_id += 1;
        self.index_fields.asked.insert(key, request_id);
        self.send_es(
            profile_id,
            EsCommand::ListFields {
                request_id,
                index: index.to_owned(),
            },
        );
    }

    /// Field → ES mapping type of `index` on `profile_id`: the tree's listing, else the app's own;
    /// empty while neither answered.
    fn index_types(&self, profile_id: i64, index: &str) -> BTreeMap<String, String> {
        if let Some(fields) = self
            .link(profile_id)
            .and_then(|link| link.indices.fields(index))
        {
            return fields
                .iter()
                .map(|item| (item.name.clone(), item.detail.clone()))
                .collect();
        }
        self.index_fields
            .types
            .get(&(profile_id, index.to_owned()))
            .cloned()
            .unwrap_or_default()
    }

    /// The search of the tab on screen and the mapping types of its index; None for a tab that is
    /// not an index tab.
    fn active_search(&mut self) -> Option<(IndexQuery, BTreeMap<String, String>)> {
        let tab = self.tabs.active();
        let query = tab.index.clone()?;
        let types = tab
            .profile_id
            .map(|profile_id| self.index_types(profile_id, &query.index))
            .unwrap_or_default();
        Some((query, types))
    }

    /// Writes the request the index tab on screen stands for into its editor and runs it through
    /// the same gate as a typed request; a chip the translator refuses says so in the status line
    /// and sends nothing.
    pub(super) fn run_index_query(&mut self) {
        let Some((query, types)) = self.active_search() else {
            return;
        };
        match query.console(&types) {
            Ok(request) => {
                self.tabs.active().editor.set_text(request.clone());
                // written by the app, not typed: the tab keeps its search.
                self.editor_text.clone_from(&request);
                self.run(request);
            }
            Err(message) => self.run_error = Some(message),
        }
    }

    /// Runs what the bar of the tab on screen stands for: its index search or its table query.
    pub(super) fn run_tab_query(&mut self) {
        if self.tabs.active().index.is_some() {
            self.run_index_query();
        } else {
            self.run_table_query();
        }
    }

    /// A header click on an index tab: the server orders on `field` (ascending, descending, off)
    /// and the tab runs again. An order the server cannot sort on says so and is not kept.
    pub(super) fn sort_index_tab(&mut self, field: &str) {
        let Some((mut query, types)) = self.active_search() else {
            return;
        };
        query.cycle_order(field);
        if let Err(message) = query.console(&types) {
            self.run_error = Some(message);
            return;
        }
        self.tabs.active().index = Some(query);
        self.run_index_query();
    }

    /// `Filter on column` on an index tab: a chip with the default operator of the field's mapping
    /// type (`type_name`, the grid's guess, for a field the mapping lacks), its value box taking
    /// the keyboard next frame. Nothing runs.
    pub(super) fn add_index_column_filter(&mut self, field: &str, type_name: &str) {
        let Some((_, types)) = self.active_search() else {
            return;
        };
        let es_type = types.get(field).map_or(type_name, String::as_str);
        let mut chip = Filter::new(field, es_type);
        if let Some(op) = operators(es_type).first() {
            chip.op = *op;
        }
        let Some(query) = self.tabs.active().index.as_mut() else {
            return;
        };
        query.filters.push(chip);
        self.filter_focus = Some(query.filters.len() - 1);
    }

    /// `Filter on this value` or `Exclude this value` on an index tab: Equals or NotEquals on the
    /// clicked cell (exists or not for an empty one), and the tab runs at once.
    pub(super) fn add_index_value_filter(
        &mut self,
        field: &str,
        type_name: &str,
        value: Option<&str>,
        exclude: bool,
    ) {
        let Some((_, types)) = self.active_search() else {
            return;
        };
        let es_type = types.get(field).map_or(type_name, String::as_str);
        let chip = Filter::on_value(field, es_type, value, exclude);
        let Some(query) = self.tabs.active().index.as_mut() else {
            return;
        };
        query.filters.push(chip);
        self.run_index_query();
    }
}
