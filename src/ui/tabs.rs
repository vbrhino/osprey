//! Editor tabs, each keeping its own results and plans.

use crate::model::plan::Plan;
use crate::model::result::ResultSet;
use crate::store::tabs::SavedTab;
use crate::ui::editor::Editor;
use crate::ui::session::Status;

/// Start of the name of a tab the user has not renamed.
const QUERY: &str = "Query";

/// Button that closes a tab.
const CLOSE: &str = "×";

/// Button that opens a tab.
const ADD: &str = "+";

/// Characters a tab title may hold.
const TITLE_LIMIT: usize = 40;

/// Width of the box a tab is renamed in.
const RENAME_WIDTH: f32 = 140.0;

/// One editor tab: its buffer, and the results of the query that ran in it.
pub struct Tab {
    /// Name shown in the tab strip.
    pub title: String,
    /// The SQL typed in this tab.
    pub editor: Editor,
    /// Result sets of the query this tab ran, by set index.
    pub sets: Vec<ResultSet>,
    /// What the query of this tab is doing.
    pub status: Status,
    /// Execution plans of the query this tab ran.
    pub plans: Vec<Plan>,
    /// Copies of result sets the user pinned: title and set, kept across runs.
    pub pinned: Vec<(String, ResultSet)>,
}

/// The editor tabs: which one is shown, and which one the running query belongs to.
pub struct Tabs {
    tabs: Vec<Tab>,
    active: usize,
    /// Tab the running query belongs to, and its id.
    running: Option<(usize, u64)>,
    /// Tab being renamed in the strip, and the title being typed for it.
    renaming: Option<usize>,
    draft: String,
}

impl Tabs {
    /// The tabs as the store saved them, or one empty `Query 1` when nothing was saved.
    pub fn new(saved: Vec<SavedTab>) -> Self {
        let mut tabs: Vec<Tab> = saved
            .into_iter()
            .map(|saved| new_tab(saved.title, saved.sql))
            .collect();
        if tabs.is_empty() {
            tabs.push(new_tab(default_title(&[]), String::new()));
        }
        Self {
            tabs,
            active: 0,
            running: None,
            renaming: None,
            draft: String::new(),
        }
    }

    /// The tab whose editor and results the app shows.
    pub fn active(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    /// Appends a tab named `Query N` for the lowest free N and shows it; returns its index.
    pub fn add(&mut self) -> usize {
        let title = default_title(&self.tabs);
        let index = self.tabs.len();
        self.tabs.push(new_tab(title, String::new()));
        self.active = index;
        index
    }

    /// Closes tab `index`. Closing the only tab leaves one empty tab; closing the tab a query runs
    /// in drops that query, because its results have nowhere to go.
    pub fn close(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.renaming = None;
        if self.tabs.len() == 1 {
            self.tabs[0] = new_tab(default_title(&[]), String::new());
            self.active = 0;
            self.running = None;
            return;
        }
        self.tabs.remove(index);
        if index < self.active {
            self.active -= 1;
        }
        self.active = self.active.min(self.tabs.len() - 1);
        self.running = match self.running {
            Some((running, _)) if running == index => None,
            Some((running, query_id)) if running > index => Some((running - 1, query_id)),
            running => running,
        };
    }

    /// Shows tab `index`; an index of no tab changes nothing.
    pub fn select(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
        }
    }

    /// Marks the active tab as running `query_id`: its sets and plans are cleared, its pinned sets
    /// and its editor are left alone.
    pub fn start(&mut self, query_id: u64) {
        let index = self.active;
        let tab = &mut self.tabs[index];
        tab.sets.clear();
        tab.plans.clear();
        tab.status = Status::Running { rows: 0 };
        self.running = Some((index, query_id));
    }

    /// The tab running `query_id`, while that query is the one running: its results go there
    /// whichever tab is shown.
    pub fn running(&mut self, query_id: u64) -> Option<&mut Tab> {
        let (index, running_id) = self.running?;
        if running_id == query_id {
            self.tabs.get_mut(index)
        } else {
            None
        }
    }

    /// The running query is over: no tab runs.
    pub fn finish(&mut self) {
        self.running = None;
    }

    /// Copies set `set_index` of the active tab into its pinned list, titled
    /// `Result {set_index} — HH:MM`; a set the tab does not have pins nothing.
    pub fn pin(&mut self, set_index: usize) {
        let index = self.active;
        let Some(set) = self.tabs[index].sets.get(set_index).cloned() else {
            return;
        };
        let clock = chrono::Local::now().format("%H:%M");
        self.tabs[index]
            .pinned
            .push((format!("Result {set_index} — {clock}"), set));
    }

    /// Title and editor text of every tab, in tab order, for the store.
    pub fn saved(&self) -> Vec<SavedTab> {
        self.tabs
            .iter()
            .map(|tab| SavedTab {
                title: tab.title.clone(),
                sql: tab.editor.text.clone(),
            })
            .collect()
    }

    /// Draws the tab strip: a click shows a tab, `×` closes it, `+` opens one, a double click
    /// renames it in place, and the tab a query runs in shows a spinner.
    pub fn show_bar(&mut self, ui: &mut egui::Ui) {
        let active = self.active;
        let running = self.running.map(|(index, _)| index);
        let renaming = self.renaming;
        let mut shown = None;
        let mut closed = None;
        let mut renamed = None;
        let mut titled: Option<String> = None;
        let mut opened = false;

        ui.horizontal(|ui| {
            for (index, tab) in self.tabs.iter_mut().enumerate() {
                if renaming == Some(index) {
                    let typing = ui.add(
                        egui::TextEdit::singleline(&mut self.draft)
                            .char_limit(TITLE_LIMIT)
                            .desired_width(RENAME_WIDTH),
                    );
                    typing.request_focus();
                    if typing.lost_focus() {
                        titled = Some(self.draft.clone());
                    }
                } else {
                    let title = ui
                        .selectable_label(index == active, &tab.title)
                        .on_hover_text(&tab.title);
                    if running == Some(index) {
                        ui.add(egui::Spinner::new());
                    }
                    if title.clicked() {
                        shown = Some(index);
                    }
                    if title.double_clicked() {
                        renamed = Some(index);
                    }
                    if ui
                        .add(egui::Button::new(CLOSE).small())
                        .on_hover_text("close this tab")
                        .clicked()
                    {
                        closed = Some(index);
                    }
                }
            }
            if ui
                .add(egui::Button::new(ADD).small())
                .on_hover_text("new tab")
                .clicked()
            {
                opened = true;
            }
        });

        if let Some(index) = shown {
            self.select(index);
        }
        if let Some(index) = closed {
            self.close(index);
        }
        if opened {
            self.add();
        }
        if let Some(index) = renamed {
            self.draft = self.tabs[index].title.clone();
            self.renaming = Some(index);
        }
        if let Some(title) = titled {
            self.renaming = None;
            if let Some(tab) = renaming.and_then(|index| self.tabs.get_mut(index)) {
                let title = title.trim();
                if !title.is_empty() {
                    tab.title = title.to_owned();
                }
            }
        }
    }
}

/// A tab named `title` with `sql` in its editor and nothing it has run yet.
fn new_tab(title: String, sql: String) -> Tab {
    let mut editor = Editor::new();
    editor.set_text(sql);
    Tab {
        title,
        editor,
        sets: Vec::new(),
        status: Status::Idle,
        plans: Vec::new(),
        pinned: Vec::new(),
    }
}

/// `Query N` for the lowest N no tab in `tabs` is called that.
fn default_title(tabs: &[Tab]) -> String {
    let mut number = 1;
    while tabs
        .iter()
        .any(|tab| tab.title == format!("{QUERY} {number}"))
    {
        number += 1;
    }
    format!("{QUERY} {number}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;

    /// A saved tab, as the store hands it over.
    fn saved(title: &str, sql: &str) -> SavedTab {
        SavedTab {
            title: title.into(),
            sql: sql.into(),
        }
    }

    /// A result set of one column and one row holding `value`.
    fn result_set(value: &str) -> ResultSet {
        let mut set = ResultSet::new(vec![ColumnMeta {
            name: "n".into(),
            type_name: "int".into(),
        }]);
        let value = value.to_owned();
        set.push_cell(|text| {
            text.push_str(&value);
            true
        })
        .expect("one cell");
        set
    }

    /// An execution plan of one statement without operations.
    fn plan() -> Plan {
        Plan {
            statement: "SELECT 1".into(),
            total_cost: 1.0,
            roots: Vec::new(),
        }
    }

    // Tabs reopened from the store without their SQL, or in another order, throw away the work
    // the user had in them.
    #[test]
    fn new_restores_the_saved_titles_and_sql() {
        let mut tabs = Tabs::new(vec![
            saved("orders", "SELECT 1"),
            saved("Query 2", "SELECT 2"),
        ]);

        assert_eq!(
            tabs.saved(),
            [saved("orders", "SELECT 1"), saved("Query 2", "SELECT 2")]
        );
        assert_eq!(tabs.active().title, "orders");
    }

    // A first start, or a store holding no tabs, still has to leave an editor to type in.
    #[test]
    fn new_starts_with_one_empty_query_tab() {
        let mut tabs = Tabs::new(Vec::new());

        assert_eq!(tabs.saved(), [saved("Query 1", "")]);
        tabs.active().editor.set_text("SELECT 1".into());
        assert_eq!(tabs.saved(), [saved("Query 1", "SELECT 1")]);
    }

    // Naming a new tab after the number of tabs reuses a name a tab still has open, and leaves
    // the free number of a closed tab unused.
    #[test]
    fn add_takes_the_lowest_free_number_and_shows_the_new_tab() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);

        tabs.close(0);
        let index = tabs.add();

        assert_eq!(index, 1);
        assert_eq!(tabs.active().title, "Query 1");
        assert_eq!(tabs.saved(), [saved("Query 2", ""), saved("Query 1", "")]);
    }

    // Closing the last tab without leaving a fresh one empties the editor area, and closing it
    // without clearing its content leaves the results of a query the user just closed.
    #[test]
    fn closing_the_only_tab_leaves_one_empty_tab() {
        let mut tabs = Tabs::new(vec![saved("orders", "SELECT 1")]);
        tabs.active().sets.push(result_set("1"));

        tabs.close(0);

        assert_eq!(tabs.saved(), [saved("Query 1", "")]);
        assert!(tabs.active().sets.is_empty());
    }

    // A closed tab that was running keeps the query, so its rows land in a tab the user cannot
    // see, or in the tab that took its place.
    #[test]
    fn closing_the_running_tab_leaves_no_query_running() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);
        tabs.start(7);

        tabs.close(0);

        assert!(tabs.running(7).is_none());
    }

    // Removing a tab on the left without moving the stored indices shows another tab and sends
    // the running query's rows to the wrong one.
    #[test]
    fn closing_a_tab_on_the_left_keeps_active_and_running_where_they_were() {
        let mut tabs = Tabs::new(vec![
            saved("Query 1", ""),
            saved("Query 2", ""),
            saved("Query 3", ""),
        ]);
        tabs.select(1);
        tabs.start(9);
        tabs.select(2);

        tabs.close(0);

        assert_eq!(tabs.active().title, "Query 3");
        assert_eq!(
            tabs.running(9).map(|tab| tab.title.clone()),
            Some("Query 2".to_owned())
        );
    }

    // Clearing the whole tab for a new run also throws away the set the user pinned to compare
    // the new result with.
    #[test]
    fn start_clears_sets_and_plans_and_keeps_pinned_sets() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.active().sets.push(result_set("1"));
        tabs.active().plans.push(plan());
        tabs.pin(0);

        tabs.start(3);

        assert!(tabs.active().sets.is_empty());
        assert!(tabs.active().plans.is_empty());
        assert_eq!(tabs.active().pinned.len(), 1);
        assert_eq!(tabs.active().status, Status::Running { rows: 0 });
    }

    // Rows of a query the user replaced, or of one that already finished, still finding a tab to
    // write them into.
    #[test]
    fn running_answers_only_for_the_query_still_running() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.start(7);

        assert!(tabs.running(6).is_none());
        assert!(tabs.running(7).is_some());
        tabs.finish();
        assert!(tabs.running(7).is_none());
    }

    // Handing the running query to the tab that is shown now puts the rows of a query into
    // another tab the moment the user clicks elsewhere.
    #[test]
    fn running_finds_the_tab_that_started_the_query() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);
        tabs.start(4);
        tabs.select(1);

        tabs.running(4)
            .expect("running tab")
            .sets
            .push(result_set("1"));

        assert!(tabs.active().sets.is_empty());
        tabs.select(0);
        assert_eq!(tabs.active().sets.len(), 1);
    }

    // A pinned set titled only by the clock, or without its set number, gives the user result
    // tabs they cannot tell apart; the copy has to survive the run that replaced its source.
    #[test]
    fn pin_copies_the_set_titled_by_number_and_minute() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.active().sets.push(result_set("7"));

        tabs.pin(0);
        tabs.start(5);

        let (title, set) = &tabs.active().pinned[0];
        let Some((label, clock)) = title.split_once(" — ") else {
            panic!("title of {title}");
        };
        assert_eq!(label, "Result 0");
        assert_eq!(clock.len(), 5, "{title}");
        assert_eq!(set.cell(0, 0), Some("7"));
    }

    // Pinning a set the query never returned, or one cleared by a new run, takes the index as a
    // valid one and panics.
    #[test]
    fn pin_of_a_set_the_tab_does_not_have_pins_nothing() {
        let mut tabs = Tabs::new(Vec::new());

        tabs.pin(0);

        assert!(tabs.active().pinned.is_empty());
    }

    // One buffer shared by the tabs, or a save that only writes the shown tab, loses the SQL of
    // every other tab.
    #[test]
    fn saved_returns_every_tab_in_order_with_its_own_text() {
        let mut tabs = Tabs::new(vec![saved("Query 1", "SELECT 1")]);
        tabs.add();
        tabs.active().editor.set_text("SELECT 2".into());
        tabs.select(0);

        tabs.active().editor.set_text("SELECT 11".into());

        assert_eq!(
            tabs.saved(),
            [saved("Query 1", "SELECT 11"), saved("Query 2", "SELECT 2")]
        );
    }

    /// The text the strip draws, taken from the second frame: egui lays a widget out in the
    /// frame after the one that added it.
    fn drawn(tabs: &mut Tabs) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 100.0),
            )),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        ctx.run_ui(input.clone(), |ui| tabs.show_bar(ui))
            .drop_without_applying_deltas();
        let output = ctx.run_ui(input, |ui| tabs.show_bar(ui));
        let text = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(galley) => Some(galley.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        text
    }

    // A strip that draws only the shown tab, or nothing at all, leaves the other tabs no click
    // target and no way to close them.
    #[test]
    fn show_bar_draws_every_tab_with_its_close_button() {
        let mut tabs = Tabs::new(vec![saved("orders", ""), saved("Query 2", "")]);

        let text = drawn(&mut tabs);

        assert!(text.iter().any(|drawn| drawn == "orders"), "{text:?}");
        assert!(text.iter().any(|drawn| drawn == "Query 2"), "{text:?}");
        assert!(text.iter().any(|drawn| drawn == CLOSE), "{text:?}");
        assert!(text.iter().any(|drawn| drawn == ADD), "{text:?}");
    }
}
