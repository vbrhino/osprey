//! Index tabs: the mapping types that pick their clauses, the search their box, chips and order
//! stand for, and the runs those set off.

use std::collections::{BTreeMap, HashMap};

use crate::db::protocol::Event;
use crate::es::index_query::operators;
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

    /// Field → ES mapping type the app learnt for `index` on `profile_id`; None while it never asked.
    pub(super) fn learnt(&self, profile_id: i64, index: &str) -> Option<&BTreeMap<String, String>> {
        self.types.get(&(profile_id, index.to_owned()))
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
            .link_mut(profile_id)
            .and_then(|link| link.tree.indices_mut())
            .is_some_and(|indices| indices.fields(index).is_some());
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

    /// Field → ES mapping type of the index the tab on screen searches, as [`App::field_types`];
    /// empty for a tab that is not an index tab.
    fn active_types(&mut self) -> BTreeMap<String, String> {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(query)) = (tab.profile_id, tab.index()) else {
            return BTreeMap::new();
        };
        let (index, tab_id) = (query.index.clone(), tab.id);
        self.field_types(tab_id, profile_id, &index)
    }

    /// Field → ES mapping type of `index` on `profile_id`, as the tab `tab_id` sees it: what the
    /// view the store saved for it carried, with the cluster's answer over it — the tree's listing,
    /// then the listing this app asked for itself. The saved types are the base so that the chips a
    /// reopened index came back with are typed before the cluster has answered for the index.
    pub(super) fn field_types(
        &mut self,
        tab_id: u64,
        profile_id: i64,
        index: &str,
    ) -> BTreeMap<String, String> {
        let mut types = self
            .index_views
            .saved_types(tab_id)
            .cloned()
            .unwrap_or_default();
        let listed = self
            .link_mut(profile_id)
            .and_then(|link| link.tree.indices_mut())
            .and_then(|indices| indices.fields(index))
            .map(|items| {
                items
                    .iter()
                    .map(|item| (item.name.clone(), item.detail.clone()))
                    .collect::<Vec<(String, String)>>()
            });
        if let Some(items) = listed {
            types.extend(items);
        }
        if let Some(own) = self.index_fields.learnt(profile_id, index) {
            types.extend(
                own.iter()
                    .map(|(field, es_type)| (field.clone(), es_type.clone())),
            );
        }
        types
    }

    /// Writes the request the index tab on screen stands for into its editor and runs it through
    /// the same gate as a typed request; a chip the translator refuses says so in the status line
    /// and sends nothing.
    pub(super) fn run_index_query(&mut self) {
        self.try_run_index_query();
    }

    /// [`App::run_index_query`]; false when there was nothing to run or the translator refused.
    fn try_run_index_query(&mut self) -> bool {
        let types = self.active_types();
        let Some(query) = self.tabs.active().index() else {
            return false;
        };
        match query.console(&types) {
            Ok(request) => {
                // written by the app, not typed: the tab keeps its search.
                self.editor_text.clone_from(&request);
                self.tabs.active().editor.set_text(request.clone());
                self.run(request);
                self.mark_index_view();
                true
            }
            Err(message) => {
                self.run_error = Some(message);
                false
            }
        }
    }

    /// Runs what the bar of the tab on screen stands for: its index search or its table query.
    pub(super) fn run_tab_query(&mut self) {
        if self.tabs.active().index().is_some() {
            self.run_index_query();
        } else {
            self.run_table_query();
        }
    }

    /// A header click on an index tab: the server orders on `field` (ascending, descending, off)
    /// and the tab runs again. An order the server cannot sort on says so and is not kept.
    pub(super) fn sort_index_tab(&mut self, field: &str) {
        let Some(query) = self.tabs.active().index_mut() else {
            return;
        };
        let previous = query.order.clone();
        query.cycle_order(field);
        if !self.try_run_index_query()
            && let Some(query) = self.tabs.active().index_mut()
        {
            query.order = previous;
        }
    }

    /// `Filter on column` on an index tab: a chip with the default operator of the field's mapping
    /// type, its value box taking the keyboard next frame. Nothing runs.
    pub(super) fn add_index_column_filter(&mut self, field: &str) {
        let added = self.add_index_chip(field, |es_type| {
            let mut chip = Filter::new(field, es_type);
            if let Some(op) = operators(es_type).first() {
                chip.op = *op;
            }
            chip
        });
        if let Some(position) = added {
            self.filter_focus = Some(position);
        }
    }

    /// `Filter on this value` or `Exclude this value` on an index tab: Equals or NotEquals on the
    /// clicked cell (exists or not for an empty one), and the tab runs at once.
    pub(super) fn add_index_value_filter(
        &mut self,
        field: &str,
        value: Option<&str>,
        exclude: bool,
    ) {
        if self
            .add_index_chip(field, |es_type| {
                Filter::on_value(field, es_type, value, exclude)
            })
            .is_some()
        {
            self.run_index_query();
        }
    }

    /// Adds the chip `chip_of` builds from the mapping type of `field` to the index tab on screen;
    /// a field the mapping lacks (`_id`, `_index`) gets the type the translator sees for it: none.
    /// Returns the chip's position; None for a tab that is not an index tab.
    fn add_index_chip(
        &mut self,
        field: &str,
        chip_of: impl FnOnce(&str) -> Filter,
    ) -> Option<usize> {
        let types = self.active_types();
        let query = self.tabs.active().index_mut()?;
        query
            .filters
            .push(chip_of(types.get(field).map_or("", String::as_str)));
        Some(query.filters.len() - 1)
    }
}
