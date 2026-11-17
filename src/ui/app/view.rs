//! What a frame draws: the bars, the panels, the dialog, the result sets and the status line.

use std::collections::HashMap;

use egui::RichText;

use crate::db::protocol::Command;
use crate::engine::Kind;
use crate::es::reply::ID_COLUMN;
use crate::kv::reply::{KEY_COLUMN, MAX_VALUE_BYTES, MAX_VALUE_LABEL};
use crate::model::format::{DateFormat, NullDisplay, NumberFormat};
use crate::model::result::ResultSet;
use crate::store::profiles::{Environment, Profile};
use crate::store::settings::{EditorFontSize, Preferences, TabWidth, TextSize, TreeView};
use crate::ui::conn_tree;
use crate::ui::details_view::{Details, show_details};
use crate::ui::doc_view;
use crate::ui::filter_bar::{FilterBarAction, show_filter_bar};
use crate::ui::grid::{Forms, GridAction, GridView, column_widths, show_grid};
use crate::ui::health_widget::show_health;
use crate::ui::icons;
use crate::ui::key_header;
use crate::ui::key_view;
use crate::ui::plan_view::show_plan;
use crate::ui::profiles::profile_color;
use crate::ui::run_gate::ConfirmKind;
use crate::ui::session::Status;
use crate::ui::tabs::{Tab, TabSource};
use crate::ui::theme;
use crate::ui::topic_view;
use crate::ui::tree::TreeLook;
use crate::ui::value_view;

use super::kill::grid_links;
use super::messages::show_messages;
use super::now_ms;
use super::plan_ai::EXPLAIN_WITH_AI;
use super::plan_file::OPEN_PLAN;
use super::refresh::Refresh;
use super::run::TAB_GONE;
use super::run_on::RUN_ON;
use super::schema_compare::COMPARE_SCHEMAS;
use super::sort::{local_sort, order_of, source_row};
use super::transfer::{EXPORT_PROFILES, IMPORT_PROFILES};
use super::{App, Asked, ResultsTab, Side, link_id, set_of, slot_count, slot_index};

/// Button under the grid of a key tab that reads the next page of its value.
pub(super) const LOAD_MORE: &str = "Load more";

/// Rows of a result set sampled once for its column widths.
const SAMPLE_ROWS: usize = 200;

/// The narrowest width `column_widths` accepts for a sampled column.
const MIN_SAMPLED_WIDTH: f32 = 40.0;

/// The widest width `column_widths` accepts for a sampled column.
const MAX_SAMPLED_WIDTH: f32 = 400.0;

/// Width of the connections panel before the user drags it.
pub(super) const CONNECTIONS_WIDTH: f32 = 260.0;

/// Width of the side panel before the user drags it.
pub(super) const SIDE_WIDTH: f32 = 320.0;

/// The panel salt, and the name the store keeps its folded state under, of the connections panel.
pub(super) const CONNECTIONS_PANEL: &str = "connections";

/// The panel salt, and the name the store keeps its folded state under, of the side panel.
pub(super) const SIDE_PANEL: &str = "side";

/// What the button that folds the connections panel away is called.
pub(super) const HIDE_CONNECTIONS: &str = "Hide connections";

/// What the button on the strip that brings the connections panel back is called.
pub(super) const SHOW_CONNECTIONS: &str = "Show connections";

/// What the button that folds the side panel away is called.
pub(super) const HIDE_SIDE: &str = "Hide history and AI";

/// What the button on the strip that brings the side panel back is called.
pub(super) const SHOW_SIDE: &str = "Show history and AI";

/// The panel salt, and the name the store keeps its folded state under, of the value pane beside
/// the grid.
pub(super) const VALUE_PANEL: &str = "value";

/// The panel of the strip a folded value pane leaves.
const VALUE_STRIP: &str = "value strip";

/// What the button that folds the value pane away is called.
pub(super) const HIDE_VALUE: &str = "Hide value";

/// What the button on the strip that brings the value pane back is called.
pub(super) const SHOW_VALUE: &str = "Show value";

/// What the value pane says while the grid holds no picked cell.
pub(super) const NO_CELL: &str = "no cell picked";

/// The button in the value pane that puts the picked cell on the clipboard.
pub(super) const COPY: &str = "Copy";

/// The button in the document pane that puts the `_source` of the picked hit on the clipboard.
pub(super) const COPY_AS_JSON: &str = "Copy as JSON";

/// What the document pane says while the grid holds no picked hit.
pub(super) const NO_HIT: &str = "no hit picked";

/// Width of the strip a folded panel leaves.
const STRIP_WIDTH: f32 = 28.0;

/// What the fraction of the window a panel takes is kept under between frames.
const PANEL_FRACTION: &str = "panel fraction";

/// A panel counts as dragged by hand when its width differs this many points from the one given.
const PANEL_TOLERANCE: f32 = 0.5;

/// A side panel's width as a fraction of the window, and the window width that fraction was last
/// applied to.
#[derive(Clone, Copy)]
struct PanelFit {
    /// Share of the window the panel takes.
    fraction: f32,
    /// Window width the panel was last given its width for.
    window: f32,
}

/// Gives the side panel `salt` the share of the window it had before the window changed size: the
/// share the user dragged it to, or `default` points of the first window. Returns what the panel is
/// to be shown with; hand the result to [`remember_panel`] after the panel is drawn.
fn fit_panel(ui: &egui::Ui, salt: &'static str, default: f32) -> PanelFit {
    let window = ui.ctx().content_rect().width();
    let key = ui.scope_id().with((PANEL_FRACTION, salt));
    let fit = ui
        .ctx()
        .data(|data| data.get_temp::<PanelFit>(key))
        .unwrap_or(PanelFit {
            fraction: default / window.max(1.0),
            window,
        });
    if (fit.window - window).abs() > PANEL_TOLERANCE {
        let id = ui.scope_id().with(salt);
        ui.ctx()
            .data_mut(|data| data.remove::<egui::PanelState>(id));
    }
    PanelFit {
        fraction: fit.fraction,
        window,
    }
}

/// Shows the strip of a folded panel: the panel's `icon` over a `caret`, lit when hovered, one
/// button named `name` over its whole height; says whether it was clicked.
fn show_strip(ui: &mut egui::Ui, panel: egui::Panel, icon: &str, caret: &str, name: &str) -> bool {
    let fill = ui.visuals().widgets.inactive.weak_bg_fill;
    panel
        .resizable(false)
        .exact_size(STRIP_WIDTH)
        .frame(egui::Frame::NONE.fill(fill))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let response = ui
                .interact(
                    rect,
                    ui.scope_id().with("strip button"),
                    egui::Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(name);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name)
            });
            let visuals = ui.style().interact(&response);
            if response.hovered() {
                ui.painter()
                    .rect_filled(rect, 0.0, ui.visuals().widgets.hovered.bg_fill);
            }
            let font = egui::FontId::proportional(18.0);
            let top = rect.center_top() + egui::vec2(0.0, 24.0);
            ui.painter().text(
                top,
                egui::Align2::CENTER_CENTER,
                icon,
                font.clone(),
                visuals.fg_stroke.color,
            );
            ui.painter().text(
                top + egui::vec2(0.0, 28.0),
                egui::Align2::CENTER_CENTER,
                caret,
                font,
                visuals.fg_stroke.color,
            );
            response.clicked()
        })
        .inner
}

/// Keeps the share of the window the panel `salt` ended up with, when the user dragged it.
fn remember_panel(ui: &egui::Ui, salt: &'static str, fit: PanelFit, shown: f32) {
    let dragging = ui.input(|input| input.pointer.primary_down());
    let fraction = if dragging && (shown - fit.fraction * fit.window).abs() > PANEL_TOLERANCE {
        shown / fit.window.max(1.0)
    } else {
        fit.fraction
    };
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            ui.scope_id().with((PANEL_FRACTION, salt)),
            PanelFit { fraction, ..fit },
        );
    });
}

/// Button in the connection bar that opens the AI provider settings window.
pub(super) const SETTINGS: &str = icons::GEAR;

/// The menu right of `File`: the way the trees draw and the size of the text.
pub(super) const PREFERENCES: &str = "Preferences";

/// The submenu of the way every object tree draws.
pub(super) const TREE: &str = "Tree";

/// The `Tree` entry that pins the path of the header the tree scrolled past.
pub(super) const STICKY_PATH: &str = "Sticky path";

/// The `Tree` entry that says how many rows a table holds on its row.
pub(super) const ROW_COUNTS: &str = "Row counts";

/// The `Tree` entry that gives the objects opened last a branch of their own.
pub(super) const RECENT: &str = "Recent";

/// The submenu of the size of the app's text.
pub(super) const TEXT_SIZE: &str = "Text size";

/// The submenu of how the grid draws a cell.
pub(super) const GRID: &str = "Grid";

/// The `Grid` submenu of how a number is spelled.
pub(super) const NUMBERS: &str = "Numbers";

/// The `Grid` submenu of how a date is spelled.
pub(super) const DATES: &str = "Dates";

/// The `Grid` submenu of what a NULL cell shows.
pub(super) const NULL: &str = "NULL";

/// The submenu of how the SQL editor draws its buffer.
pub(super) const EDITOR: &str = "Editor";

/// The `Editor` entry that numbers every line of the buffer.
pub(super) const LINE_NUMBERS: &str = "Line numbers";

/// The `Editor` entry that wraps a line longer than the editor.
pub(super) const WRAP_LINES: &str = "Wrap lines";

/// The submenu of what the app does when it starts.
pub(super) const START: &str = "Start";

/// The `Start` entry that opens the connections the app had when it last closed.
pub(super) const RECONNECT_AT_START: &str = "Reconnect at start";

/// The menu entry that opens the Settings window.
pub(super) const ALL_SETTINGS: &str = "All settings…";

/// What the settings button is called: in the accessibility tree and on hover.
pub(super) const SETTINGS_NAME: &str = "Settings";

/// What the mark that forgets the pinned set on screen is called.
const CLOSE_RESULT: &str = "Close result";

/// What the button that keeps the set on screen for the next run is called.
const PIN_RESULT: &str = "Pin result";

/// What the chip of a connection that cannot write says.
pub(super) const READ_ONLY: &str = "READ ONLY";

/// How thick the line under the bar of a production connection is.
const PRODUCTION_LINE: f32 = 2.0;

/// Air between the edge of the connection bar and what it holds.
const BAR_MARGIN: f32 = 8.0;

/// Air between the edge of the read-only chip and what it holds, and how round that edge is.
const CHIP_MARGIN_X: i8 = 6;
const CHIP_MARGIN_Y: i8 = 2;
const CHIP_RADIUS: u8 = 6;

/// Tab of the side panel that shows the query log of the database queries run in.
pub(super) const HISTORY_TAB: &str = "History";

/// Tab of the side panel that shows the AI panel.
pub(super) const AI_TAB: &str = "AI";

/// Toggle in the editor bar that lets the next run write on a read-only connection.
pub(super) const OVERRIDE: &str = "Allow writes for next run";

/// Toggle in the editor bar that profiles the searches of an Elasticsearch run.
pub(super) const PROFILE: &str = "Profile";

/// Button that asks the DB thread to stop the query it is running.
pub(super) const CANCEL: &str = "Cancel";

/// The label of the button that starts the memory analysis of a Redis connection.
pub(super) const ANALYSE: &str = "Analyse";

/// Tab of the results area that shows the execution plans of the query.
pub(super) const PLAN_TAB: &str = "Plan";

/// Tab of the results area that shows the info messages of the query.
pub(super) const MESSAGES_TAB: &str = "Messages";

/// Toggle in the editor bar that sends `SET STATISTICS IO, TIME ON` with the next runs.
pub(super) const IO_TIME: &str = "IO/Time";

/// Label of the tab that shows the details of a table.
const DETAILS_TAB: &str = "Details";

/// What the status line says about a query whose cancel the DB thread has not answered yet.
pub(super) const CANCELLING: &str = "cancelling…";

impl App {
    /// Brings the results area to the state of the tab on screen: another tab means its own first
    /// result tab, its own sampled widths, its own open cell, and its own script. A tab that took
    /// another's place when one was closed is another tab; a tab that was only renamed is not.
    pub(super) fn show_tab_results(&mut self) {
        let tab = self.tabs.active().id;
        if self.results_of == tab {
            return;
        }
        self.results_of = tab;
        self.tab = ResultsTab::Set(0);
        self.widths.clear();
        self.forms.clear();
        self.cell.clear();
        self.extent.clear();
        self.query_sql = None;
        self.plan_error = None;
        self.plan_compare = None;
        self.editor_text.clone_from(&self.tabs.active().editor.text);
    }
    /// A buffer the user changed since the last frame is a hand edit: the tab stops browsing its
    /// table, because its filters and its order would overwrite what was typed. A buffer that did
    /// not change is left alone, so a chip can hold a value the editor has not taken yet.
    fn sync_table_tab(&mut self) {
        let tab = self.tabs.active();
        if tab.editor.text != self.editor_text {
            tab.sync_table();
        }
        self.editor_text.clone_from(&tab.editor.text);
    }
    /// The slots of the results area of the tab on screen, in the order they are drawn: its own
    /// result sets, the sets it pinned, and its plans when its query had any.
    pub(super) fn result_slots(&mut self) -> Vec<(ResultsTab, String)> {
        let tab = self.tabs.active();
        let mut slots = tab
            .sets
            .iter()
            .enumerate()
            .map(|(index, set)| {
                (
                    ResultsTab::Set(index),
                    format!("Result {} ({} rows)", index + 1, set.row_count()),
                )
            })
            .collect::<Vec<_>>();
        slots.extend(tab.pinned.iter().enumerate().map(|(index, (title, _))| {
            (
                ResultsTab::Pinned(index),
                format!("{} {title}", icons::PUSH_PIN),
            )
        }));
        if !tab.plans.is_empty() {
            slots.push((ResultsTab::Plan, PLAN_TAB.to_owned()));
        }
        if !tab.messages.is_empty() {
            slots.push((ResultsTab::Messages, MESSAGES_TAB.to_owned()));
        }
        if tab.table().is_some() || tab.index().is_some() {
            slots.push((ResultsTab::Details, DETAILS_TAB.to_owned()));
        }
        slots
    }
    /// Samples the widths of the set in `slot` on the first frame it has rows and keeps them after
    /// that; a set without rows has nothing to sample and stays without widths. Widths of another
    /// column count than the set on hand are sampled again: the slot can hold the sample of a set
    /// that is no longer there.
    pub(super) fn ensure_widths(&mut self, slot: ResultsTab, char_width: f32) {
        let formats = self.preferences.cell_format();
        if formats != self.width_formats {
            // another format draws every cell wider or narrower: the sample of the old one is gone
            self.width_formats = formats;
            self.widths.iter_mut().for_each(Vec::clear);
        }
        let index = slot_index(self.tabs.active(), slot);
        let slots = slot_count(self.tabs.active());
        self.widths.resize(slots, Vec::new());
        let documents = self.tabs.active().index().is_some();
        let Some(set) = set_of(self.tabs.active(), slot) else {
            return;
        };
        let fits = self.widths[index].len() == set.columns().len();
        if set.row_count() == 0 || fits {
            return;
        }
        self.widths[index] = column_widths(
            set,
            SAMPLE_ROWS,
            char_width,
            MIN_SAMPLED_WIDTH,
            MAX_SAMPLED_WIDTH,
            formats,
            documents,
        );
    }

    /// The menu bar: File, with the entries that open a plan file, compare schemas, and export or
    /// import profiles; and Preferences, with the way the trees draw and the size of the text.
    pub(super) fn show_menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button(OPEN_PLAN).clicked() {
                    ui.close();
                    self.open_plan_dialog();
                }
                if ui.button(COMPARE_SCHEMAS).clicked() {
                    ui.close();
                    self.open_schema_compare();
                }
                ui.separator();
                if ui.button(EXPORT_PROFILES).clicked() {
                    ui.close();
                    self.open_export(Vec::new());
                }
                if ui.button(IMPORT_PROFILES).clicked() {
                    ui.close();
                    self.open_import();
                }
            });
            ui.menu_button(PREFERENCES, |ui| {
                self.show_tree_preferences(ui);
                self.show_text_size(ui);
                self.show_grid_preferences(ui);
                self.show_editor_preferences(ui);
                self.show_start_preferences(ui);
                ui.separator();
                if ui.button(ALL_SETTINGS).clicked() {
                    ui.close();
                    self.settings_open = true;
                }
            });
        });
    }
    /// The `Tree` submenu: the two views, marked with the one every tree draws now, and the switches
    /// of the pinned path, the row counts and the `Recent` branch. Every choice applies to every
    /// tree at once and is saved.
    fn show_tree_preferences(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(TREE, |ui| {
            let mut preferences = self.preferences;
            for view in TreeView::ALL {
                if ui
                    .radio_value(&mut preferences.tree_view, view, view.entry())
                    .clicked()
                {
                    self.set_tree_view(view);
                    ui.close();
                }
            }
            ui.separator();
            if ui
                .checkbox(&mut preferences.sticky_path, STICKY_PATH)
                .clicked()
            {
                self.save_preferences(preferences);
            }
            if ui
                .checkbox(&mut preferences.row_counts, ROW_COUNTS)
                .clicked()
            {
                self.save_preferences(preferences);
            }
            if ui.checkbox(&mut preferences.recent, RECENT).clicked() {
                self.save_preferences(preferences);
            }
        });
    }
    /// The `Text size` submenu: the three presets, the one drawn now marked.
    fn show_text_size(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(TEXT_SIZE, |ui| {
            let mut preferences = self.preferences;
            for size in TextSize::ALL {
                if ui
                    .radio_value(&mut preferences.text_size, size, size.entry())
                    .clicked()
                {
                    self.save_preferences(preferences);
                    self.apply_text_size(ui.ctx());
                    ui.close();
                }
            }
        });
    }
    /// The `Grid` submenu: how a number, a date and a NULL are drawn. Every choice applies to every
    /// open result at once and is saved; the rows on screen are drawn again, the query is never run
    /// again.
    fn show_grid_preferences(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(GRID, |ui| {
            self.show_number_formats(ui);
            self.show_date_formats(ui);
            self.show_null_display(ui);
        });
    }
    /// The `Numbers` submenu: the three ways a number groups its thousands and spells its decimal
    /// point, the one the grid draws now marked.
    fn show_number_formats(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(NUMBERS, |ui| {
            let mut preferences = self.preferences;
            if choices(
                ui,
                &mut preferences.numbers,
                &NumberFormat::ALL,
                NumberFormat::entry,
            ) {
                self.save_preferences(preferences);
                ui.close();
            }
        });
    }
    /// The `Dates` submenu: the two ways a day is spelled, the one the grid draws now marked.
    fn show_date_formats(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(DATES, |ui| {
            let mut preferences = self.preferences;
            if choices(
                ui,
                &mut preferences.dates,
                &DateFormat::ALL,
                DateFormat::entry,
            ) {
                self.save_preferences(preferences);
                ui.close();
            }
        });
    }
    /// The `NULL` submenu: what stands for a cell the server sent no value for, the one the grid
    /// draws now marked.
    fn show_null_display(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(NULL, |ui| {
            let mut preferences = self.preferences;
            if choices(
                ui,
                &mut preferences.null,
                &NullDisplay::ALL,
                NullDisplay::entry,
            ) {
                self.save_preferences(preferences);
                ui.close();
            }
        });
    }
    /// The `Editor` submenu: the size of the editor's text, the numbers beside its lines, whether a
    /// long line wraps and what Tab inserts. Every choice applies to every editor at once and is
    /// saved; the buffer on screen is drawn again, the query is never run again.
    fn show_editor_preferences(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(EDITOR, |ui| {
            let mut preferences = self.preferences;
            if choices(
                ui,
                &mut preferences.editor.font_size,
                &EditorFontSize::ALL,
                EditorFontSize::entry,
            ) {
                self.save_preferences(preferences);
                ui.close();
            }
            if ui
                .checkbox(&mut preferences.editor.line_numbers, LINE_NUMBERS)
                .clicked()
            {
                self.save_preferences(preferences);
            }
            if ui
                .checkbox(&mut preferences.editor.wrap, WRAP_LINES)
                .clicked()
            {
                self.save_preferences(preferences);
            }
            if choices(
                ui,
                &mut preferences.editor.tab_width,
                &TabWidth::ALL,
                TabWidth::entry,
            ) {
                self.save_preferences(preferences);
                ui.close();
            }
        });
    }
    /// The `Start` submenu: whether the app opens the connections it had open when it last closed.
    /// The choice is saved for the next start; the connections of this run are left as they are.
    fn show_start_preferences(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(START, |ui| {
            let mut preferences = self.preferences;
            if ui
                .checkbox(&mut preferences.reconnect_at_start, RECONNECT_AT_START)
                .clicked()
            {
                self.save_preferences(preferences);
            }
        });
    }
    /// Draws every object tree in the app in `view` and saves the choice: it is one setting for the
    /// app, shared by the `View options` of a tree row and the `Tree` submenu of the Preferences
    /// menu, so the trees of every connection switch with it. A store that refuses the write is said
    /// in the status line; the trees switch anyway. A view already drawn saves nothing.
    pub(super) fn set_tree_view(&mut self, view: TreeView) {
        if self.preferences.tree_view == view {
            return;
        }
        self.preferences.tree_view = view;
        if let Some(store) = self.store.as_ref()
            && let Err(error) = store.set_tree_view(view)
        {
            self.settings_error = Some(format!("the preference is not saved: {error}"));
        }
    }
    /// Puts the size in `preferences` on the style of the dark theme, so the frames after it draw
    /// with it. Every change of `text_size` calls this: the menu, and the start that reads the size
    /// back from the store.
    pub(super) fn apply_text_size(&mut self, ctx: &egui::Context) {
        let size = self.preferences.text_size;
        ctx.style_mut_of(egui::Theme::Dark, |style| theme::apply_size(style, size));
    }
    /// Draws the app as `preferences` from now on and keeps it for the next start; a store that
    /// refuses the write says so in the status line, the choice still stands this session. A choice
    /// that is already the one drawn saves nothing.
    pub(super) fn save_preferences(&mut self, preferences: Preferences) {
        if preferences == self.preferences {
            return;
        }
        self.preferences = preferences;
        if let Some(store) = self.store.as_ref()
            && let Err(error) = store.set_preferences(&preferences)
        {
            self.settings_error = Some(format!("the preference is not saved: {error}"));
        }
    }
    /// The bar of an open connection: where it is — the environment as a pill in the profile's
    /// colour, the profile, the database its queries run in — whether it may write, what the server
    /// says it is, and the way to close it or reach the settings. Only a production connection
    /// colours the bar, and then only with a line under it. A tab whose own connection is closed
    /// shows no bar: its results stay, its queries do not run.
    pub(super) fn show_connection(&mut self, ui: &mut egui::Ui) {
        let connected = self
            .sync_active_tab()
            .and_then(|profile_id| self.link(profile_id))
            .filter(|link| link.session.server.is_some());
        let Some(link) = connected else {
            ui.horizontal(|ui| {
                ui.label("Not connected");
                if theme::icon_button(ui, SETTINGS, SETTINGS_NAME).clicked() {
                    self.settings_open = true;
                }
            });
            return;
        };

        let profile = &link.profile;
        let server = link
            .session
            .server
            .as_deref()
            .unwrap_or_default()
            .to_owned();
        let color = profile_color(profile);
        let database = link
            .session
            .context
            .as_ref()
            .map(|context| context.database.clone());
        let profile_id = link_id(link);
        let writes_confirmed = self.confirm_writes_on(profile_id);
        let has_databases = link.kind().caps().databases;
        let databases = link.tree.databases();
        let read_only = profile.cfg.read_only;
        let production = profile.environment == Environment::Production;
        let name = profile_label(profile);
        let environment = profile.environment.label();

        let show_pill = self.settings.server_health;
        let pill = (!link.health_poll.failed)
            .then_some(link.health.as_ref())
            .flatten();
        let redis = link.kind() == Kind::Redis;
        let mut analyse = false;
        let mut disconnect = false;
        let mut toggle_writes = false;
        let mut settings = false;
        let mut switched: Option<String> = None;

        let bar = egui::Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(BAR_MARGIN)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    theme::pill(ui, environment, color);
                    ui.label(RichText::new(name).strong());
                    if read_only {
                        read_only_chip(ui, color);
                    }
                    if let Some(current) = database.as_deref() {
                        if has_databases {
                            switched = database_picker(ui, current, &databases);
                        } else if !current.is_empty() {
                            ui.label(RichText::new(current).weak());
                        }
                        if ui
                            .selectable_label(
                                writes_confirmed,
                                confirm_writes_label(writes_confirmed),
                            )
                            .clicked()
                        {
                            toggle_writes = true;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if show_pill {
                            show_health(ui, pill);
                        }
                        settings = theme::icon_button(ui, SETTINGS, SETTINGS_NAME).clicked();
                        disconnect = ui.button("Disconnect").clicked();
                        analyse = redis && ui.button(ANALYSE).clicked();
                        ui.label(RichText::new(server).weak());
                    });
                });
            });

        if production {
            let rect = bar.response.rect;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - PRODUCTION_LINE),
                    rect.right_bottom(),
                ),
                0.0,
                color,
            );
        }

        if let Some(database) = switched {
            self.send_to(profile_id, Command::UseDatabase(database));
        }
        if toggle_writes {
            self.toggle_confirm_writes();
        }
        if settings {
            self.settings_open = true;
        }
        if analyse {
            self.analyse();
        }
        if disconnect {
            self.disconnect();
        }
    }
    /// The bar above the editor: the write override of a read-only connection, and the way to stop
    /// a query that runs, by button or by Esc.
    pub(super) fn show_editor_bar(&mut self, ui: &mut egui::Ui) {
        let Some(link) = self.active_link() else {
            return;
        };
        let read_only = link.profile.cfg.read_only;
        let running = link.session.is_running();
        let elastic = link.kind() == Kind::Elastic;
        let mssql = link.kind() == Kind::Mssql;
        let pulsar = link.kind() == Kind::Pulsar;
        let several = self.links.len() > 1;
        if !read_only && !running && !elastic && !mssql && !several {
            return;
        }
        ui.horizontal(|ui| {
            if several && ui.button(RUN_ON).clicked() {
                self.open_run_on();
            }
            if mssql {
                ui.checkbox(&mut self.io_time, IO_TIME);
            }
            if elastic {
                ui.checkbox(&mut self.profile_search, PROFILE);
            }
            // A Pulsar connection has no write override: its thread refuses every write, always.
            if read_only
                && !pulsar
                && let Some(link) = self.active_link_mut()
            {
                ui.checkbox(&mut link.override_on, OVERRIDE);
            }
            if running && (ui.button(CANCEL).clicked() || escape_pressed(ui)) {
                self.request_cancel();
            }
        });
    }
    /// The dialog of the request the gate wants asked about: its answer sends that request to the
    /// connection it was asked for and runs it in the tab that asked, whichever tab is on screen
    /// when it is answered, or drops it without a command and without a line in the log.
    pub(super) fn show_confirm(&mut self, ui: &mut egui::Ui) {
        let Some(mut question) = self.confirm.take() else {
            return;
        };
        match question.dialog.show(ui.ctx()) {
            // Only the override lets a write through a gate: a write question confirms a write the
            // connection itself already allows.
            Some(true) => {
                // The script was agreed to in its own tab: a run that started in the tab now on
                // screen would put its rows in another connection's buffer.
                if !self.show_tab(question.tab) {
                    self.run_error = Some(TAB_GONE.to_owned());
                    self.continue_run_on();
                    return;
                }
                match question.asked {
                    Asked::Run => {
                        let allow_write = question.dialog.kind() == ConfirmKind::Override;
                        self.send_run(
                            question.profile_id,
                            question.dialog.sql().to_owned(),
                            allow_write,
                        );
                    }
                    Asked::Kill => {
                        let allow_write = question.dialog.kind() == ConfirmKind::Override;
                        self.send_kill(
                            question.profile_id,
                            question.dialog.sql().to_owned(),
                            allow_write,
                        );
                    }
                    Asked::ActualPlan => {
                        self.send_explain(
                            question.profile_id,
                            question.dialog.sql().to_owned(),
                            true,
                        );
                    }
                }
            }
            Some(false) => self.declined_in_run_on(question.tab),
            None => self.confirm = Some(question),
        }
        self.continue_run_on();
    }
    /// Shows the tab `id` again and says whether a tab of that id is still there. The strip keeps no
    /// lookup by id, so the app walks it the way a click on the strip does; showing a tab past the
    /// last one leaves the tab on screen, so the walk stops where the tab it shows stops changing.
    pub(super) fn show_tab(&mut self, id: u64) -> bool {
        let mut index = 0;
        let mut previous: Option<u64> = None;
        loop {
            self.tabs.select(index);
            let active = self.tabs.active().id;
            if active == id {
                self.sync_active_tab();
                return true;
            }
            if previous == Some(active) {
                return false;
            }
            previous = Some(active);
            index += 1;
        }
    }
    /// The connections tree on the left and the side panel on the right: the tree holds every saved
    /// connection and the object tree of the ones that are open, the panel the query log and the AI
    /// of the connection the tab on screen runs on. What the tree asked for is carried out before the
    /// next panel is laid out.
    pub(super) fn show_panels(&mut self, ui: &mut egui::Ui) {
        self.sync_active_tab();
        self.sync_shown_link();
        // The tree draws the object trees of its open links, so it holds them mutably; the database
        // each one runs in comes to it as a list read beforehand.
        let current: HashMap<i64, String> = self
            .links
            .iter()
            .filter_map(|link| {
                link.session
                    .context
                    .as_ref()
                    .map(|context| (link_id(link), context.database.clone()))
            })
            .collect();
        self.toggle_panels_on_shortcut(ui);
        if self.connections_folded {
            if show_strip(
                ui,
                egui::Panel::left("connections strip"),
                icons::PLUGS,
                icons::CARET_RIGHT,
                SHOW_CONNECTIONS,
            ) {
                self.set_folded(CONNECTIONS_PANEL, false);
            }
        } else {
            let left = fit_panel(ui, CONNECTIONS_PANEL, CONNECTIONS_WIDTH);
            let shown = egui::Panel::left(CONNECTIONS_PANEL)
                .resizable(true)
                .default_size(left.fraction * left.window)
                .show(ui, |ui| {
                    let fold = ui
                        .with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            theme::icon_button(ui, icons::CARET_LEFT, HIDE_CONNECTIONS).clicked()
                        })
                        .inner;
                    let Self {
                        links,
                        profiles,
                        tree_filter,
                        connect_error,
                        preferences,
                        tree_kinds,
                        connections,
                        profiles_revision,
                        ..
                    } = self;
                    let preferences = *preferences;
                    let mut look = TreeLook {
                        view: preferences.tree_view,
                        sticky_path: preferences.sticky_path,
                        row_counts: preferences.row_counts,
                        recent: preferences.recent,
                        kinds: tree_kinds,
                        now_ms: now_ms(),
                    };
                    let current_db = |profile_id| current.get(&profile_id).cloned();
                    let actions = connections.show(
                        ui,
                        conn_tree::Ctx {
                            profiles,
                            revision: *profiles_revision,
                            links,
                            filter: tree_filter,
                            failed: connect_error,
                            current_db: &current_db,
                        },
                        &mut look,
                    );
                    (fold, actions)
                });
            remember_panel(ui, CONNECTIONS_PANEL, left, shown.response.rect.width());
            let (fold, actions) = shown.inner;
            if fold {
                self.set_folded(CONNECTIONS_PANEL, true);
            }
            for action in actions {
                self.apply_tree_action(action);
            }
        }

        if self.side_folded {
            if show_strip(
                ui,
                egui::Panel::right("side strip"),
                icons::CLOCK_COUNTER_CLOCKWISE,
                icons::CARET_LEFT,
                SHOW_SIDE,
            ) {
                self.set_folded(SIDE_PANEL, false);
            }
        } else {
            let right = fit_panel(ui, SIDE_PANEL, SIDE_WIDTH);
            let shown = egui::Panel::right(SIDE_PANEL)
                .resizable(true)
                .default_size(right.fraction * right.window)
                .show(ui, |ui| self.show_side_panel(ui));
            remember_panel(ui, SIDE_PANEL, right, shown.response.rect.width());
            if shown.inner {
                self.set_folded(SIDE_PANEL, true);
            }
        }
    }
    /// Cmd/Ctrl+B folds or unfolds the connections panel, Cmd/Ctrl+Alt+B the side panel.
    fn toggle_panels_on_shortcut(&mut self, ui: &egui::Ui) {
        let (side, connections) = ui.input_mut(|input| {
            // most specific first: `consume_shortcut` ignores an Alt it was not told about.
            (
                input.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND | egui::Modifiers::ALT,
                    egui::Key::B,
                )),
                input.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND,
                    egui::Key::B,
                )),
            )
        });
        if connections {
            self.set_folded(CONNECTIONS_PANEL, !self.connections_folded);
        }
        if side {
            self.set_folded(SIDE_PANEL, !self.side_folded);
        }
    }
    /// Folds or unfolds the panel `name` and keeps the choice for the next start.
    fn set_folded(&mut self, name: &str, folded: bool) {
        match name {
            CONNECTIONS_PANEL => self.connections_folded = folded,
            VALUE_PANEL => self.value_folded = folded,
            _ => self.side_folded = folded,
        }
        if let Some(Err(error)) = self
            .store
            .as_ref()
            .map(|store| store.set_panel_collapsed(name, folded))
        {
            self.settings_error = Some(format!("panel state is not saved: {error}"));
        }
    }
    /// Brings the query log to the connection of the tab on screen: another connection means its own
    /// log, and a tab whose connection is closed has none to show.
    pub(super) fn sync_shown_link(&mut self) {
        let shown = self.active_link().map(link_id);
        if self.shown == shown {
            return;
        }
        self.shown = shown;
        let loaded = shown
            .and_then(|profile_id| self.link(profile_id))
            .and_then(|link| link.session.context.clone())
            .and_then(|key| self.read_history(&key));
        self.set_history(loaded);
    }
    /// The side panel: its two tabs and, under the one on screen, the query log or the AI panel;
    /// says whether the button that folds the panel away was clicked.
    pub(super) fn show_side_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let fold = ui
            .horizontal(|ui| {
                for (tab, label) in [(Side::History, HISTORY_TAB), (Side::Ai, AI_TAB)] {
                    if ui.selectable_label(self.side == tab, label).clicked() {
                        self.side = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    theme::icon_button(ui, icons::CARET_RIGHT, HIDE_SIDE).clicked()
                })
                .inner
            })
            .inner;
        match self.side {
            Side::History => {
                if let Some(action) = self.history.show(ui, now_ms()) {
                    self.apply_history_action(action);
                }
            }
            Side::Ai => self.show_ai_panel(ui),
        }
        fold
    }
    /// What the tab on screen gave: a tab per result set, a tab per set it pinned, and, when its
    /// query planned, a `Plan` tab; the export and copy menus, a pin for the set on screen, and
    /// below them the grid or the plans that are selected.
    pub(super) fn show_results(&mut self, ui: &mut egui::Ui) {
        self.show_key_header(ui);
        self.show_tab_results();
        self.sync_table_tab();
        if self.tabs.active().topic_tab().is_some() {
            self.show_topic_page(ui);
            return;
        }
        // the bar scrolls on its own: a chip row wider than the results area would widen it, and the
        // grid below would count its right-hand columns as shown, out of reach of its scroll bar.
        egui::ScrollArea::horizontal()
            .id_salt("filter bar")
            .show(ui, |ui| self.show_table_filter_bar(ui));
        self.show_paused_bar(ui);
        let slots = self.result_slots();
        if slots.is_empty() {
            return;
        }

        let selected = self.tab;
        let mut chosen = None;
        let mut unpinned = None;
        let mut pin = None;
        ui.horizontal_wrapped(|ui| {
            for (slot, label) in &slots {
                if ui.selectable_label(*slot == selected, label).clicked() {
                    chosen = Some(*slot);
                }
                if let ResultsTab::Pinned(index) = *slot
                    && theme::icon_button(ui, icons::X, CLOSE_RESULT).clicked()
                {
                    unpinned = Some(index);
                }
            }
            if let ResultsTab::Set(index) = selected
                && theme::icon_button(ui, icons::PUSH_PIN, PIN_RESULT).clicked()
            {
                pin = Some(index);
            }
            self.show_result_menus(ui);
            self.show_refresh_menu(ui);
            self.show_index_view_menu(ui);
        });

        if let Some(slot) = chosen {
            self.tab = slot;
            let tab = self.tabs.active();
            if slot == ResultsTab::Details && matches!(tab.details, Some(Details::Failed(_))) {
                tab.details = None;
            }
            if slot == ResultsTab::Details
                && let (Some(profile_id), Some(query)) = (tab.profile_id, tab.index())
            {
                let index = query.index.clone();
                self.index_details.retry_failed(profile_id, &index);
            }
        }
        let tab = self.tabs.active();
        if self.tab == ResultsTab::Details && tab.table().is_none() && tab.index().is_none() {
            self.tab = ResultsTab::Set(0);
        }
        if self.tab == ResultsTab::Details {
            self.load_details();
            self.load_index_details();
        }
        if let Some(index) = unpinned {
            self.tabs.active().pinned.remove(index);
            // Every pinned set after the one gone shifts its slot, and with it its widths and its
            // open cell: the results area starts over at the tab's own first set.
            self.tab = ResultsTab::Set(0);
            let sets = self.tabs.active().sets.len();
            self.widths.truncate(sets);
            self.forms.clear();
            self.cell.truncate(sets);
            self.extent.truncate(sets);
        }
        if let Some(index) = pin {
            self.tabs.pin(index);
        }
        ui.separator();

        self.open_filter_on_shortcut(ui);
        self.show_filter_box(ui);
        self.sync_filter(ui.ctx());
        match self.tab {
            ResultsTab::Plan if self.plan_compare.is_some() => self.show_compare(ui),
            ResultsTab::Plan => {
                let mut explain = None;
                for (index, plan) in self.tabs.active().plans.iter().enumerate() {
                    show_plan(ui, plan);
                    if ui.button(EXPLAIN_WITH_AI).clicked() {
                        explain = Some(index);
                    }
                }
                if let Some(plan) =
                    explain.and_then(|index| self.tabs.active().plans.get(index).cloned())
                {
                    self.explain_plan_with_ai(&plan);
                }
            }
            ResultsTab::Messages => {
                let tab = self.tabs.active();
                show_messages(ui, &tab.messages, tab.statistics.as_ref())
            }
            ResultsTab::Details if self.tabs.active().index().is_some() => {
                self.show_index_details(ui)
            }
            ResultsTab::Details => match &self.tabs.active().details {
                Some(Details::Ready(details)) => show_details(ui, details),
                Some(Details::Failed(message)) => {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
                Some(Details::Loading(_)) | None => {
                    ui.spinner();
                }
            },
            ResultsTab::Set(_) | ResultsTab::Pinned(_) => {
                self.show_slot(ui, self.tab);
                if matches!(self.tab, ResultsTab::Set(_)) {
                    self.show_key_paging(ui);
                }
            }
        }
    }
    /// `Load more` under the grid of a key tab whose value is not read to its end yet; it is gone
    /// when the last page came in, and while a page is on its way.
    fn show_key_paging(&mut self, ui: &mut egui::Ui) {
        let Some(profile_id) = self.tabs.active().profile_id else {
            return;
        };
        let more = self
            .tabs
            .active()
            .key_tab()
            .is_some_and(|key| key.next.is_some());
        let running = matches!(self.tabs.active().status, Status::Running { .. });
        if !more || running {
            return;
        }
        if ui.button(LOAD_MORE).clicked() {
            self.read_key(profile_id, true);
        }
    }
    /// The row above the value of a key tab: the key and what the server said about it, drawn from
    /// the read that opened the key. Nothing here asks the server anything, so the row costs one
    /// pipeline per open or refresh and nothing per frame.
    fn show_key_header(&mut self, ui: &mut egui::Ui) {
        let Some(header) = self
            .tabs
            .active()
            .key_tab()
            .and_then(|key| key.header.as_ref())
        else {
            return;
        };
        key_header::show(ui, header);
    }
    /// The page of the topic on screen: its header, its sub-tabs and the body of the one chosen.
    /// Its figures come from the read that opened the topic, so the page asks nothing per frame;
    /// what its Messages tab asks for goes to the broker as the read the page asked for.
    fn show_topic_page(&mut self, ui: &mut egui::Ui) {
        let profile_id = self.tabs.active().profile_id;
        let reading = matches!(self.tabs.active().status, Status::Running { .. });
        let asked = match self.tabs.active().topic_tab_mut() {
            Some(topic) => topic_view::show(ui, topic, reading),
            None => return,
        };
        for action in asked {
            match action {
                topic_view::TopicAction::Read(ask) => {
                    if let Some(profile_id) = profile_id {
                        self.read_topic_messages(profile_id, ask);
                    }
                }
                topic_view::TopicAction::Stop => self.request_cancel(),
            }
        }
    }
    /// The chips above the grid of a table or index tab (an index tab with its search box first),
    /// and Apply and Clear beside them: what the bar asks for changes the tab's filters and runs
    /// its query again. A tab whose text is typed by hand has no filters to show.
    fn show_table_filter_bar(&mut self, ui: &mut egui::Ui) {
        let focus = self.filter_focus.take();
        let tab = self.tabs.active();
        let asked = if let Some(table) = tab.table_mut() {
            show_filter_bar(ui, &mut table.filters, focus, None)
        } else if let Some(query) = tab.index_mut() {
            show_filter_bar(ui, &mut query.filters, focus, Some(&mut query.search))
        } else {
            return;
        };
        match asked {
            None => {}
            Some(FilterBarAction::Apply) => self.run_tab_query(),
            Some(FilterBarAction::Remove(index)) => {
                let tab = self.tabs.active();
                if let Some(filters) = match &mut tab.source {
                    TabSource::Table(table) => Some(&mut table.filters),
                    TabSource::Index(query) => Some(&mut query.filters),
                    TabSource::Free
                    | TabSource::Key(_)
                    | TabSource::Folder(_)
                    | TabSource::Topic(_) => None,
                } && index < filters.len()
                {
                    filters.remove(index);
                }
                self.run_tab_query();
            }
            Some(FilterBarAction::Clear) => {
                let tab = self.tabs.active();
                match &mut tab.source {
                    TabSource::Table(table) => table.filters.clear(),
                    TabSource::Index(query) => {
                        query.filters.clear();
                        query.search.clear();
                    }
                    TabSource::Free
                    | TabSource::Key(_)
                    | TabSource::Folder(_)
                    | TabSource::Topic(_) => {}
                }
                self.run_tab_query();
            }
        }
    }
    /// The grid of the set the results area draws: its widths sampled once, and the cell the
    /// viewer shows. A key tab draws its value in the shape of its type: a string is the value
    /// view, a sorted set is a ranking, everything else is the grid of the rows the read gave.
    fn show_slot(&mut self, ui: &mut egui::Ui, slot: ResultsTab) {
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let char_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font_id, '0'));
        self.ensure_widths(slot, char_width);
        if self.tabs.active().table().is_some() {
            self.load_details();
        }
        let index = slot_index(self.tabs.active(), slot);
        let slots = slot_count(self.tabs.active());
        self.cell.resize(slots, None);
        self.extent.resize(slots, None);
        self.forms.resize(slots, Forms::default());
        let body = self.key_body(slot);
        // a string is one value: the value view fills the body, and the pane beside the grid has
        // no picked cell left to show.
        if body == key_view::Body::Value {
            let tab: &Tab = self.tabs.active();
            if let Some(set) = set_of(tab, slot) {
                key_view::show_value(ui, set, index);
            }
            return;
        }
        // the pane takes its width off the results area before the grid is laid out, so the grid
        // gets what is left of it and the two never fight over the same points
        self.show_results_pane(ui, slot, index);
        if self.show_set_filter(ui, slot) {
            let Some(profile_id) = self.tabs.active().profile_id else {
                return;
            };
            self.read_key(profile_id, false);
        }
        let tab: &Tab = self.tabs.active();
        let Some(set) = set_of(tab, slot) else {
            return;
        };
        // a grid cell is clicked to be looked at, not selected as text: a selectable label would
        // take the click the grid reads, and copy has its own menu and its own Ctrl+C.
        ui.style_mut().interaction.selectable_labels = false;
        let mut flat;
        // Widths are only handed to the grid while they count as many columns as the set on hand:
        // a slot holding the sample of another set would put every cell in the wrong column.
        let widths = if self.widths[index].len() != set.columns().len() {
            flat = vec![MIN_SAMPLED_WIDTH; set.columns().len()];
            &mut flat
        } else {
            &mut self.widths[index]
        };
        // the arrow in a header marks the order these rows are drawn in: a table or index tab's
        // comes from its query, a free query tab's from the order this set was sorted into.
        let order = order_of(tab, self.sorted_slot, self.filtered.as_ref(), slot);
        // a ranking comes in its own order already: its rows are drawn by rank, each with a bar of
        // its score against the highest score the page holds.
        if body == key_view::Body::Ranking {
            let picked = key_view::show_ranking(ui, set, order, self.cell[index]);
            self.cell[index] = picked;
            return;
        }
        let local = local_sort(tab, self.sorted_slot, slot)
            .map(|&(column, descending, _)| (column, descending));
        let sorted = local.or_else(|| {
            tab.table()
                .and_then(|table| table.order.as_ref())
                .or_else(|| tab.index().and_then(|query| query.order.as_ref()))
                .and_then(|(column, descending)| {
                    set.columns()
                        .iter()
                        .position(|held| held.name.eq_ignore_ascii_case(column))
                        .map(|column| (column, *descending))
                })
        });
        let links = grid_links(tab, slot, set);
        let (cell, asked) = show_grid(
            ui,
            set,
            widths,
            self.cell[index],
            &GridView {
                order,
                sorted,
                filterable: tab.table().is_some() || tab.index().is_some(),
                extent: self.extent[index],
                links: &links,
                changed: if slot == ResultsTab::Set(0) {
                    self.refreshes.get(&tab.id).map_or(&[], Refresh::changed)
                } else {
                    &[]
                },
                formats: self.preferences.cell_format(),
                // the key of a folder table names the key its own tab shows: its column is the one
                // a click leads somewhere else.
                open: if slot == ResultsTab::Set(0) && tab.folder_tab().is_some() {
                    set.columns()
                        .iter()
                        .position(|column| column.name == KEY_COLUMN)
                } else {
                    None
                },
                // the place an element has in a list is not the element it counts: only a key read
                // names such a column, and it reads as the row numbers beside the grid do. The id of
                // a hit names a document the same way.
                weak: weak_column(tab, set),
                // the columns of a hit are the fields of a JSON document: an array or object among
                // them shows what it holds, and stays raw in the set for copy and export.
                documents: tab.index().is_some(),
                // an index tab draws the fields the user left it in: the ones they hid are not in
                // the list, and the rest come in the order they put them.
                columns: self.index_views.drawn(tab.id, set).as_deref(),
                hidable: tab.index().is_some(),
            },
            &mut self.forms[index],
        );
        self.cell[index] = cell;
        if let Some(asked) = asked {
            self.apply_grid_action(ui.ctx(), slot, asked);
        }
        self.track_aggregate(ui.ctx(), slot);
        self.show_stream_groups(ui, slot);
    }
    /// The groups that read the stream on screen, under its timeline: whether their readers keep up
    /// is read against the entries above them. A click asks the server who reads that group.
    fn show_stream_groups(&mut self, ui: &mut egui::Ui, slot: ResultsTab) {
        if slot != ResultsTab::Set(0) {
            return;
        }
        let Some(profile_id) = self.tabs.active().profile_id else {
            return;
        };
        let Some(key) = self.tabs.active().key_tab() else {
            return;
        };
        let Some(header) = key.header.as_ref() else {
            return;
        };
        if header.groups.is_empty() {
            return;
        }
        let picked = key.readers.as_ref().map(|readers| readers.group());
        let clicked = key_view::show_groups(ui, &header.groups, picked);
        if let Some(index) = clicked {
            self.read_group_readers(profile_id, index);
        }
    }
    /// The body the key tab on screen draws for `slot`: the grid for every tab that shows no key,
    /// and for a key whose read did not come in the shape a body draws.
    fn key_body(&mut self, slot: ResultsTab) -> key_view::Body {
        let tab = self.tabs.active();
        let Some(key) = tab.key_tab() else {
            return key_view::Body::Grid;
        };
        set_of(tab, slot).map_or(key_view::Body::Grid, |set| key_view::body(&key.kind, set))
    }
    /// The box above the members of a set, which narrows them where they are; says whether the read
    /// has to start over for the glob that was just applied. Only the set the tab reads now gets a
    /// box: a pinned set is a snapshot of the members as they were. The glob the read carries is set
    /// here, on the frame that applies it, so a page asked for while the box is still being typed
    /// continues the members that are on screen.
    fn show_set_filter(&mut self, ui: &mut egui::Ui, slot: ResultsTab) -> bool {
        if slot != ResultsTab::Set(0) {
            return false;
        }
        let Some(key) = self.tabs.active().key_tab_mut() else {
            return false;
        };
        if !key.kind.eq_ignore_ascii_case("set") {
            return false;
        }
        if !key_view::show_filter(ui, &mut key.narrowing) {
            return false;
        }
        key.filter = key.narrowing.clone();
        true
    }
    /// The pane right of the grid: the document of the hit an index tab holds picked, or the cell a
    /// key tab holds picked, in the shape the value view reads it. It folds away to a strip and
    /// keeps the width the user dragged it to.
    fn show_results_pane(&mut self, ui: &mut egui::Ui, slot: ResultsTab, index: usize) {
        let document = self.tabs.active().index().is_some();
        if !document && self.tabs.active().key_tab().is_none() {
            return;
        }
        if self.value_folded {
            if show_strip(
                ui,
                egui::Panel::right(VALUE_STRIP),
                icons::EYE,
                icons::CARET_LEFT,
                SHOW_VALUE,
            ) {
                self.set_folded(VALUE_PANEL, false);
            }
            return;
        }
        let shown = egui::Panel::right(VALUE_PANEL)
            .resizable(true)
            .default_size(self.value_width)
            .show(ui, |ui| {
                if document {
                    self.show_document_body(ui, slot, index)
                } else {
                    self.show_value_body(ui, slot, index)
                }
            });
        if shown.inner {
            self.set_folded(VALUE_PANEL, true);
        }
        self.remember_value_width(ui, shown.response.rect.width());
    }
    /// What the document pane draws: the `_id` of the picked hit as its title, a button that puts
    /// its `_source` on the clipboard, and the document itself; says whether the button that folds
    /// the pane away was clicked.
    fn show_document_body(&mut self, ui: &mut egui::Ui, slot: ResultsTab, index: usize) -> bool {
        let set = set_of(self.tabs.active(), slot).cloned();
        let picked = self.cell.get(index).copied().flatten();
        // the grid picks a row of the order it draws in: the pane reads the row of the set behind it
        let order = order_of(
            self.tabs.active(),
            self.sorted_slot,
            self.filtered.as_ref(),
            slot,
        );
        let held = picked
            .and_then(|cell| source_row(order, cell.row))
            .zip(set.as_ref())
            .and_then(|(row, set)| doc_view::cached(ui, set, row));
        let mut fold = false;
        ui.horizontal(|ui| {
            match &held {
                Some(document) => {
                    ui.label(RichText::new(document.id()).strong());
                    if ui
                        .button(format!("{} {COPY_AS_JSON}", icons::COPY))
                        .clicked()
                    {
                        ui.ctx().copy_text(document.json());
                    }
                }
                None => {
                    ui.weak(NO_HIT);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                fold = theme::icon_button(ui, icons::CARET_RIGHT, HIDE_VALUE).clicked();
            });
        });
        if let Some(document) = &held {
            doc_view::show(ui, document);
        }
        fold
    }
    /// What the value pane draws: what the picked cell is and how large it is, a button that copies
    /// it, and the value itself; says whether the button that folds the pane away was clicked.
    fn show_value_body(&mut self, ui: &mut egui::Ui, slot: ResultsTab, index: usize) -> bool {
        // the set is held by an `Arc` of its own: the cell text outlives the look at the tabs, so
        // the pane can draw it while the rest of the app moves on
        let set = set_of(self.tabs.active(), slot).cloned();
        let picked = self.cell.get(index).copied().flatten();
        // the grid picks a row of the order it draws in: the pane reads the row of the set behind it,
        // the same row the cell viewer under it reads
        let order = order_of(
            self.tabs.active(),
            self.sorted_slot,
            self.filtered.as_ref(),
            slot,
        );
        let shown = picked.zip(set.as_ref()).and_then(|(cell, set)| {
            source_row(order, cell.row)
                .and_then(|row| set.cell(row, cell.col))
                .map(|text| {
                    // the value is read once for the cell, and every frame that shows that cell
                    // draws the same one
                    (
                        text,
                        value_view::cached(ui, (index, cell.row, cell.col), text.as_bytes()),
                    )
                })
        });
        let mut fold = false;
        ui.horizontal(|ui| {
            match &shown {
                Some((text, value)) => {
                    ui.label(RichText::new(value.label()).strong());
                    if ui.button(format!("{} {COPY}", icons::COPY)).clicked() {
                        ui.ctx().copy_text((*text).to_owned());
                    }
                }
                None => {
                    ui.weak(NO_CELL);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                fold = theme::icon_button(ui, icons::CARET_RIGHT, HIDE_VALUE).clicked();
            });
        });
        // the readers of the group the user clicked stand above the cell the grid holds picked:
        // the group is what the pane was asked for
        if let Some(readers) = self
            .tabs
            .active()
            .key_tab()
            .and_then(|key| key.readers.as_ref())
        {
            key_view::show_readers(ui, readers);
        }
        if let Some((_, value)) = &shown {
            value_view::show(ui, value);
        }
        fold
    }
    /// Keeps the width the user dragged the value pane to and saves it for the next start. While a
    /// drag is going the store is left alone: the width is written once, when the pointer is up.
    fn remember_value_width(&mut self, ui: &egui::Ui, shown: f32) {
        if ui.input(|input| input.pointer.primary_down())
            || (shown - self.value_width).abs() <= PANEL_TOLERANCE
        {
            return;
        }
        self.value_width = shown;
        if let Some(store) = self.store.as_ref()
            && let Err(error) = store.set_value_pane_width(shown)
        {
            self.settings_error = Some(format!("the value pane width is not saved: {error}"));
        }
    }
    /// What a click in the grid asks for: on a table or index tab a header cycles its query's order
    /// and runs it again, on a tab whose text is typed by hand a header sorts the rows the tab
    /// holds, and the menus of a table or index tab add a filter chip.
    fn apply_grid_action(&mut self, ctx: &egui::Context, slot: ResultsTab, action: GridAction) {
        let tab = self.tabs.active();
        let (table, index) = (tab.table().is_some(), tab.index().is_some());
        match action {
            GridAction::Sort(col) if table || index => {
                if let Some((column, _)) = self.column_of(slot, col) {
                    if index {
                        self.sort_index_tab(&column);
                    } else {
                        self.sort_table_tab(&column);
                    }
                }
            }
            GridAction::Sort(col) => self.sort_local(ctx, slot, col),
            GridAction::FilterColumn(col) => {
                if let Some((column, type_name)) = self.column_of(slot, col) {
                    if index {
                        self.add_index_column_filter(&column);
                    } else {
                        self.add_column_filter(&column, &type_name);
                    }
                }
            }
            GridAction::CopyAs { kind, col } => self.copy_set_as(ctx, kind, col),
            GridAction::HideColumn(col) if index => {
                if let Some((column, _)) = self.column_of(slot, col) {
                    self.hide_index_column(&column);
                }
            }
            // only an index tab offers leaving a column out, so no other tab asks for this
            GridAction::HideColumn(_) => {}
            GridAction::Extend(corner) => {
                let index = slot_index(self.tabs.active(), slot);
                if self.extent.len() <= index {
                    self.extent.resize(index + 1, None);
                }
                self.extent[index] = corner;
            }
            GridAction::Follow { link, row } if self.is_kill_entry(slot, link) => {
                self.kill_session(slot, row)
            }
            GridAction::Follow { link, row } => self.follow_link(slot, link, row),
            GridAction::Open { row } => self.open_row_key(slot, row),
            GridAction::FilterValue { col, row, exclude } => {
                if let Some((column, type_name, value)) = self.cell_of(slot, row, col) {
                    if index {
                        self.add_index_value_filter(&column, value.as_deref(), exclude);
                    } else {
                        self.add_value_filter(&column, &type_name, value.as_deref(), exclude);
                    }
                }
            }
        }
    }
    /// The name in the `key` column of the clicked folder-table row: its key gets a tab of its own,
    /// the way a click in the key tree opens one.
    fn open_row_key(&mut self, slot: ResultsTab, row: usize) {
        let Some(profile_id) = self.tabs.active().profile_id else {
            return;
        };
        let Some(key) = set_of(self.tabs.active(), slot)
            .and_then(|set| {
                set.columns()
                    .iter()
                    .position(|column| column.name == KEY_COLUMN)
                    .and_then(|column| set.cell(row, column))
            })
            .map(str::to_owned)
        else {
            return;
        };
        self.open_key_tab(profile_id, &key);
    }
    /// The name and server type of column `col` of the set the results area draws.
    fn column_of(&mut self, slot: ResultsTab, col: usize) -> Option<(String, String)> {
        let column = set_of(self.tabs.active(), slot)?
            .columns()
            .get(col)
            .cloned()?;
        Some((column.name, column.type_name))
    }
    /// The column name, server type and value of one cell of the set the results area draws; a
    /// NULL cell has no value.
    fn cell_of(
        &mut self,
        slot: ResultsTab,
        row: usize,
        col: usize,
    ) -> Option<(String, String, Option<String>)> {
        let (name, type_name) = self.column_of(slot, col)?;
        let value = set_of(self.tabs.active(), slot)?
            .cell(row, col)
            .map(str::to_owned);
        Some((name, type_name, value))
    }
    /// What the query on screen is doing: the tab that runs it says, whichever tab the user is
    /// looking at; once none runs, the session of its connection says what its last query did.
    /// What the query on screen is doing: the tab that runs it says, whichever tab the user is
    /// looking at; once none runs, the session of its connection says what its last query did, and a
    /// tab whose connection has closed says what its own last query did.
    fn query_status(&mut self) -> Status {
        let active = self.tabs.active().status.clone();
        let Some(profile_id) = self.sync_active_tab() else {
            return active;
        };
        let Some(query_id) = self.link(profile_id).map(|link| link.session.query_id) else {
            return active;
        };
        match self
            .tabs
            .running(profile_id, query_id)
            .map(|tab| tab.status.clone())
        {
            Some(status) => status,
            None => self
                .link(profile_id)
                .map_or(active, |link| link.session.status.clone()),
        }
    }
    /// The status line: why nothing is saved, what a panel could not read or write, why the last
    /// database switch failed, why a plan could not be read, why a run was refused, what the last
    /// export and copy did, and what the last query did — the failures in red.
    pub(super) fn show_status(&mut self, ui: &mut egui::Ui) {
        let color = ui.visuals().error_fg_color;
        for error in self
            .store_error
            .iter()
            .chain(self.profile_error.iter())
            .chain(self.history_error.iter())
            .chain(self.favorites_error.iter())
            .chain(self.recents_error.iter())
            .chain(self.index_view_error.iter())
            .chain(self.use_error.iter())
            .chain(self.settings_error.iter())
            .chain(self.tabs_error.iter())
            .chain(self.definition_error.iter())
            .chain(self.plan_error.iter())
            .chain(self.run_error.iter())
            .chain(self.ai_error.iter())
        {
            ui.colored_label(color, error);
        }
        self.show_export_status(ui);
        if let Some(notice) = &self.transfer.notice {
            ui.label(notice);
        }
        if let Some(text) = self.aggregate_text() {
            ui.label(text);
        }
        if let Some(chip) = self.active_link().and_then(|link| link.session_set.chip()) {
            ui.colored_label(ui.visuals().warn_fg_color, chip);
        }

        let status = self.query_status();
        let failed = matches!(status, Status::Failed(_));
        let cancelling = self
            .active_link()
            .is_some_and(|link| link.cancelling && link.session.is_running());
        let text = if cancelling {
            Some(CANCELLING.to_owned())
        } else {
            topic_status(self.tabs.active())
                .or_else(|| key_status(self.tabs.active()))
                .or_else(|| folder_status(self.tabs.active()))
                .or_else(|| status_text(&status))
        };
        match text {
            Some(text) if failed => {
                ui.colored_label(color, text);
            }
            Some(text) => {
                ui.label(text);
            }
            None => {}
        }
    }
}

/// The database a connection runs its queries in, as a choice of every database it has listed:
/// what the user picks is the database the next query of that connection runs in.
fn database_picker(ui: &mut egui::Ui, current: &str, databases: &[String]) -> Option<String> {
    let mut chosen = None;
    egui::ComboBox::from_id_salt("connection-database")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for database in databases {
                if database == current {
                    continue;
                }
                if ui.selectable_label(false, database).clicked() {
                    chosen = Some(database.clone());
                }
            }
        });
    chosen
}

/// The bar's badge that this connection cannot write: the lock and the words in a chip outlined
/// in the profile's colour.
fn read_only_chip(ui: &mut egui::Ui, color: egui::Color32) {
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(egui::Stroke::new(1.0, color))
        .corner_radius(CHIP_RADIUS)
        .inner_margin(egui::Margin::symmetric(CHIP_MARGIN_X, CHIP_MARGIN_Y))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::icon_label(ui, icons::LOCK, "Read only");
                ui.label(RichText::new(READ_ONLY).strong());
            });
        });
}

/// How the bar names the connected profile: its folder when it has one, then its name. The
/// environment is not part of the name: the pill beside it says that.
fn profile_label(profile: &Profile) -> String {
    if profile.folder.is_empty() {
        profile.name.clone()
    } else {
        format!("{} / {}", profile.folder, profile.name)
    }
}

/// What the status line says about the key tab on screen: how much of the key is on screen. None
/// when the tab shows no key, or the server would not say how large it is.
fn key_status(tab: &Tab) -> Option<String> {
    let key = tab.key_tab()?;
    let total = key.total?;
    if key.kind == "string" {
        return (total > MAX_VALUE_BYTES).then(|| format!("first {MAX_VALUE_LABEL} of {total}"));
    }
    if key.filter.is_empty() {
        return Some(format!("{} of {total}", key.shown));
    }
    // the total is the count of the whole key: without the word about the filter, `12 of 5000`
    // reads as if the rest of the members were still to load
    Some(format!("{} of {total} matching {}", key.shown, key.filter))
}

/// What the status line says about the folder table on screen: how many of the folder's keys its
/// rows come from. None when the tab shows no folder.
fn folder_status(tab: &Tab) -> Option<String> {
    let folder = tab.folder_tab()?;
    Some(format!("{} of {} keys", folder.keys.len(), folder.total))
}

/// What the status line says about the topic page on screen: the clock time the broker answered the
/// figures it shows. None while the page has no figures to date.
fn topic_status(tab: &Tab) -> Option<String> {
    let stats = tab.topic_tab()?.stats.as_ref()?;
    Some(topic_view::stats_time(stats))
}

/// What the status line says about `status`: nothing while no query has run yet.
pub(super) fn status_text(status: &Status) -> Option<String> {
    match status {
        Status::Idle => None,
        Status::Running { rows } => Some(format!("{rows} rows…")),
        Status::Done { rows, elapsed } => {
            let secs = elapsed.as_secs_f64();
            Some(format!("{rows} rows in {secs:.2} s"))
        }
        Status::Failed(message) => Some(message.clone()),
    }
}

/// How the bar names the confirm-before-write setting of the database queries run in.
fn confirm_writes_label(on: bool) -> String {
    format!("Confirm writes: {}", if on { "on" } else { "off" })
}

/// The radio entries of one submenu, the choice drawn now marked; whether one of them was clicked.
/// Every entry is drawn even after a click: a menu that stops halfway is not a menu.
fn choices<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    all: &[T],
    entry: impl Fn(T) -> &'static str,
) -> bool {
    let mut clicked = false;
    for option in all {
        clicked |= ui.radio_value(value, *option, entry(*option)).clicked();
    }
    clicked
}

/// Whether Esc was pressed this frame, taken out of the input so nothing else answers to it.
fn escape_pressed(ui: &egui::Ui) -> bool {
    ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

/// The column drawn as the row numbers beside the grid: the place an element has in a Redis list, or
/// the id of an Elasticsearch hit, which names a document rather than holding a value.
fn weak_column(tab: &Tab, set: &ResultSet) -> Option<usize> {
    let named = |name: &str| set.columns().iter().position(|column| column.name == name);
    match &tab.source {
        TabSource::Key(_) => key_view::weak_column(set),
        TabSource::Index(_) => named(ID_COLUMN),
        _ => None,
    }
}
