//! The view of one Elasticsearch index: which of its fields the tab draws and in what order, and
//! what the store keeps of that between openings.

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use crate::es::index_query::IndexView;
use crate::model::result::ResultSet;
use crate::ui::icons;
use crate::ui::theme;

use super::export::menu_label;
use super::{App, ResultsTab, set_of};

/// How long the app waits after the last change to an index tab before it writes what the tab left:
/// a user hiding three fields in a row gets one write.
const SAVED_AFTER: Duration = Duration::from_secs(1);

/// What the menu beside the grid of an index tab is called.
pub(super) const VIEW: &str = "view";

/// What the entry that forgets what the store keeps of the index is called.
pub(super) const RESET_VIEW: &str = "Reset view";

/// What moves a field one place up in the order the grid draws them.
const MOVE_UP: &str = "Move up";

/// What moves a field one place down in the order the grid draws them.
const MOVE_DOWN: &str = "Move down";

/// What an index tab draws of its index's fields: the ones it draws, in that order, and the ones it
/// leaves out.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Layout {
    /// The fields the grid draws, in the order it draws them.
    columns: Vec<String>,
    /// The fields the grid leaves out.
    hidden: Vec<String>,
}

impl Layout {
    /// The fields the grid draws, in the order it draws them: the ones this layout names that
    /// `fields` has, then the fields it never saw, and never one that is hidden.
    fn drawn(&self, fields: &[String]) -> Vec<String> {
        let mut drawn: Vec<String> = self
            .columns
            .iter()
            .filter(|field| fields.contains(field) && !self.hidden.contains(field))
            .cloned()
            .collect();
        for field in fields {
            if !self.hidden.contains(field) && !drawn.contains(field) {
                drawn.push(field.clone());
            }
        }
        drawn
    }

    /// Leaves `field` out of the grid of `fields`.
    fn hide(&mut self, field: &str, fields: &[String]) {
        let mut drawn = self.drawn(fields);
        drawn.retain(|held| held != field);
        *self = Self::of(drawn, fields);
    }

    /// Puts `field` back in the grid, after the fields it already draws.
    fn show(&mut self, field: &str, fields: &[String]) {
        self.hidden.retain(|held| held != field);
        let drawn = self.drawn(fields);
        *self = Self::of(drawn, fields);
    }

    /// Moves `field` `by` places among the fields the grid draws.
    fn shift(&mut self, field: &str, by: isize, fields: &[String]) {
        let mut drawn = self.drawn(fields);
        let Some(at) = drawn.iter().position(|held| held == field) else {
            return;
        };
        let to = at as isize + by;
        if to < 0 || to as usize >= drawn.len() {
            return;
        }
        let moved = drawn.remove(at);
        drawn.insert(to as usize, moved);
        *self = Self::of(drawn, fields);
    }

    /// The layout that draws `drawn` in that order and leaves out every other one of `fields`.
    fn of(drawn: Vec<String>, fields: &[String]) -> Self {
        let hidden = fields
            .iter()
            .filter(|field| !drawn.contains(field))
            .cloned()
            .collect();
        Self {
            columns: drawn,
            hidden,
        }
    }
}

/// The columns of `set` the grid draws for `layout`, as indices into the set, in the order it draws
/// them; None when the tab has no layout and draws the set's columns in the order the set has them.
pub(super) fn drawn_columns(layout: Option<&Layout>, set: &ResultSet) -> Option<Vec<usize>> {
    let layout = layout?;
    let fields: Vec<String> = set
        .columns()
        .iter()
        .map(|column| column.name.clone())
        .collect();
    let named = |field: &str| fields.iter().position(|held| held == field);
    Some(
        layout
            .drawn(&fields)
            .iter()
            .filter_map(|field| named(field))
            .collect(),
    )
}

/// What the app keeps of the index tabs' views: what each draws, what the store holds, and what it
/// still owes the store.
pub(super) struct IndexViews {
    /// What each index tab draws, by tab id.
    layout: HashMap<u64, Layout>,
    /// Field → ES mapping type the view a tab was opened with carried: what its chips are typed by
    /// until the cluster answers for the index.
    types: HashMap<u64, BTreeMap<String, String>>,
    /// What the store holds, per cluster and index.
    saved: HashMap<(String, String), IndexView>,
    /// What the store should hold, per cluster and index, as of the last change.
    pending: HashMap<(String, String), IndexView>,
    /// When the app last wrote what it owed the store.
    pub(super) written: Instant,
}

impl Default for IndexViews {
    fn default() -> Self {
        Self {
            layout: HashMap::new(),
            types: HashMap::new(),
            saved: HashMap::new(),
            pending: HashMap::new(),
            written: Instant::now(),
        }
    }
}

impl IndexViews {
    /// The columns of `set` the grid of `tab_id` draws, as indices into the set, in the order it
    /// draws them; None for a tab that draws them as the index has them.
    pub(super) fn drawn(&self, tab_id: u64, set: &ResultSet) -> Option<Vec<usize>> {
        drawn_columns(self.layout.get(&tab_id), set)
    }

    /// Field → ES mapping type the view `tab_id` was opened with carried, so its chips are typed
    /// before the cluster has answered for the index.
    pub(super) fn saved_types(&self, tab_id: u64) -> Option<&BTreeMap<String, String>> {
        self.types.get(&tab_id)
    }
}

impl App {
    /// Reads back how the user left `index` on `profile_id` and puts it on the tab just opened for
    /// it: its chips, its order, and the fields the grid draws.
    pub(super) fn load_index_view(&mut self, profile_id: i64, index: &str) {
        let Some(server_name) = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|key| key.server_name.clone())
        else {
            return;
        };
        let stored = self
            .store
            .as_ref()
            .map(|store| store.index_view(&server_name, index));
        let view = match stored {
            Some(Ok(view)) => view,
            Some(Err(error)) => {
                self.index_view_error = Some(format!("index view is not shown: {error}"));
                None
            }
            None => None,
        };
        let Some(view) = view else {
            return;
        };
        let tab_id = self.tabs.active().id;
        if let Some(query) = self.tabs.active().index_mut() {
            query.filters = view.filters.clone();
            query.order = view.order.clone();
        }
        self.index_views.layout.insert(
            tab_id,
            Layout {
                columns: view.columns.clone(),
                hidden: view.hidden.clone(),
            },
        );
        self.index_views.types.insert(tab_id, view.types.clone());
        self.index_views
            .saved
            .insert((server_name, index.to_owned()), view);
    }

    /// Remembers what the index tab on screen stands for as what the store should hold; the write
    /// itself follows at most [`SAVED_AFTER`] later.
    pub(super) fn mark_index_view(&mut self) {
        if let Some((server_name, index, view)) = self.view_of_active_tab() {
            self.index_views.pending.insert((server_name, index), view);
        }
    }

    /// Writes what the index tabs owe the store, at most once every [`SAVED_AFTER`], and wakes the
    /// window up for the moment the write is due; a store that refuses says so in the status line and
    /// is asked again in a while, and the tab keeps working.
    pub(super) fn save_index_views_when_due(&mut self, ctx: &egui::Context) {
        let since = self.index_views.written.elapsed();
        if since < SAVED_AFTER {
            if !self.index_views.pending.is_empty() {
                ctx.request_repaint_after(SAVED_AFTER - since);
            }
            return;
        }
        self.index_views.written = Instant::now();
        let owed: Vec<(String, String, IndexView)> = self
            .index_views
            .pending
            .iter()
            .map(|((server_name, index), view)| (server_name.clone(), index.clone(), view.clone()))
            .collect();
        for (server_name, index, view) in owed {
            let key = (server_name.clone(), index.clone());
            let kept = self.index_views.saved.get(&key);
            if kept == Some(&view) || (view == IndexView::default() && kept.is_none()) {
                self.index_views.pending.remove(&key);
                continue;
            }
            let written = self
                .store
                .as_ref()
                .map(|store| store.set_index_view(&server_name, &index, &view));
            match written {
                Some(Ok(())) => {
                    self.index_views.saved.insert(key.clone(), view);
                    self.index_views.pending.remove(&key);
                    self.index_view_error = None;
                }
                Some(Err(error)) => {
                    self.index_view_error = Some(format!("index view is not saved: {error}"));
                }
                None => {}
            }
        }
    }

    /// The `view` menu of the index tab on screen: a tick for every field the grid draws and one for
    /// every field it leaves out, an arrow to move a field in that order, and `Reset view`. Nothing
    /// for a tab that draws no index, or one whose hits have not arrived.
    pub(super) fn show_index_view_menu(&mut self, ui: &mut egui::Ui) {
        let (tab_id, slot) = {
            let tab = self.tabs.active();
            (tab.index().map(|_| tab.id), self.tab)
        };
        let Some(tab_id) = tab_id else {
            return;
        };
        let fields = self.shown_fields(slot);
        if fields.is_empty() {
            return;
        }
        let mut layout = self
            .index_views
            .layout
            .get(&tab_id)
            .cloned()
            .unwrap_or_default();
        let drawn = layout.drawn(&fields);
        let hidden: Vec<String> = fields
            .iter()
            .filter(|field| !drawn.contains(field))
            .cloned()
            .collect();
        let mut changed = false;
        let mut reset = false;
        ui.menu_button(menu_label(icons::EYE, VIEW), |ui| {
            for field in &drawn {
                ui.horizontal(|ui| {
                    let mut shown = true;
                    if ui.checkbox(&mut shown, field.as_str()).changed() {
                        layout.hide(field, &fields);
                        changed = true;
                    }
                    if theme::icon_button(ui, icons::CARET_UP, MOVE_UP).clicked() {
                        layout.shift(field, -1, &fields);
                        changed = true;
                    }
                    if theme::icon_button(ui, icons::CARET_DOWN, MOVE_DOWN).clicked() {
                        layout.shift(field, 1, &fields);
                        changed = true;
                    }
                });
            }
            for field in &hidden {
                let mut shown = false;
                if ui.checkbox(&mut shown, field.as_str()).changed() {
                    layout.show(field, &fields);
                    changed = true;
                }
            }
            ui.separator();
            if ui.button(RESET_VIEW).clicked() {
                reset = true;
                ui.close();
            }
        });
        if changed {
            self.index_views.layout.insert(tab_id, layout);
            self.mark_index_view();
        }
        if reset {
            self.reset_index_view();
        }
    }

    /// `Hide column` in the menu of a column header: the field leaves the grid of the index tab on
    /// screen; the store catches up with the next write.
    pub(super) fn hide_index_column(&mut self, field: &str) {
        let index_tab = self.tabs.active().index().is_some();
        if !index_tab {
            return;
        }
        let tab_id = self.tabs.active().id;
        let fields = self.shown_fields(self.tab);
        let mut layout = self
            .index_views
            .layout
            .get(&tab_id)
            .cloned()
            .unwrap_or_default();
        layout.hide(field, &fields);
        self.index_views.layout.insert(tab_id, layout);
        self.mark_index_view();
    }

    /// `Reset view`: what the store keeps of the index is dropped and the tab opens as one nobody
    /// changed — every field drawn, no chip, no order. A store that refuses says so; the tab resets
    /// either way, because that is what the user asked for.
    pub(super) fn reset_index_view(&mut self) {
        let opened = {
            let tab = self.tabs.active();
            tab.index()
                .zip(tab.profile_id)
                .map(|(query, profile_id)| (tab.id, profile_id, query.index.clone()))
        };
        let Some((tab_id, profile_id, index)) = opened else {
            return;
        };
        let Some(server_name) = self
            .link(profile_id)
            .and_then(|link| link.session.context.as_ref())
            .map(|key| key.server_name.clone())
        else {
            return;
        };
        let cleared = self
            .store
            .as_ref()
            .map(|store| store.clear_index_view(&server_name, &index));
        let key = (server_name.clone(), index.clone());
        match cleared {
            Some(Ok(())) => {
                self.index_views.saved.remove(&key);
                self.index_view_error = None;
            }
            Some(Err(error)) => {
                self.index_view_error = Some(format!("index view is not reset: {error}"));
            }
            None => {}
        }
        self.index_views.layout.remove(&tab_id);
        self.index_views.types.remove(&tab_id);
        self.index_views.pending.remove(&key);
        if let Some(query) = self.tabs.active().index_mut() {
            query.filters.clear();
            query.order = None;
        }
        self.run_index_query();
    }

    /// What the index tab on screen stands for: the cluster and index it searches, and the view its
    /// chips, its order and its columns add up to. None for a tab that searches no index, or one
    /// whose connection has not said what cluster it is on.
    fn view_of_active_tab(&mut self) -> Option<(String, String, IndexView)> {
        let (tab_id, profile_id, query) = {
            let tab = self.tabs.active();
            let query = tab.index()?.clone();
            (tab.id, tab.profile_id?, query)
        };
        let server_name = self
            .link(profile_id)?
            .session
            .context
            .as_ref()?
            .server_name
            .clone();
        let layout = self
            .index_views
            .layout
            .get(&tab_id)
            .cloned()
            .unwrap_or_default();
        let types = self.index_types(tab_id, profile_id, &query.index);
        Some((
            server_name,
            query.index.clone(),
            IndexView::of(&query, &layout.columns, &layout.hidden, &types),
        ))
    }

    /// Field → ES mapping type of the fields the chips and the order of a tab name: what the cluster
    /// answered for its index, over what the view the store saved carried.
    fn index_types(
        &mut self,
        tab_id: u64,
        profile_id: i64,
        index: &str,
    ) -> BTreeMap<String, String> {
        let mut types = self
            .index_views
            .types
            .get(&tab_id)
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

    /// The fields of the set the results area draws, in the order the set has them; empty while that
    /// slot draws no set.
    fn shown_fields(&mut self, slot: ResultsTab) -> Vec<String> {
        set_of(self.tabs.active(), slot)
            .map(|set| {
                set.columns()
                    .iter()
                    .map(|column| column.name.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
}
