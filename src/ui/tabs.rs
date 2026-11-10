//! Editor tabs, each keeping its own results and plans.

use crate::model::plan::Plan;
use crate::model::result::ResultSet;
use crate::sql::table_query::TableQuery;
use crate::store::tabs::SavedTab;
use crate::ui::editor::Editor;
use crate::ui::icons;
use crate::ui::session::Status;

/// Start of the name of a tab the user has not renamed.
const QUERY: &str = "Query";

/// Button that opens a tab.
const ADD: &str = "+";

/// Characters a tab title may hold.
const TITLE_LIMIT: usize = 40;

/// Width of the box a tab is renamed in.
const RENAME_WIDTH: f32 = 140.0;

/// One editor tab: its buffer, and the results of the query that ran in it.
pub struct Tab {
    /// What makes this tab this tab: no tab of the `Tabs` that hold it ever had this id before.
    pub id: u64,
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
    /// The table this tab browses; None for a tab whose SQL is typed by hand.
    pub table: Option<TableQuery>,
    /// How this tab shows its rows: the column it sorts on, whether that descends, and the order
    /// the rows of its sets are drawn and copied and exported in.
    pub order: Option<(usize, bool, Vec<u32>)>,
}

impl Tab {
    /// Turns the tab into a free query tab when its editor no longer holds exactly the SQL of the
    /// table it browses.
    pub fn sync_table(&mut self) {
        // A query with a filter that is not finished typing has no SQL to compare against: the tab
        // keeps its table, because the editor cannot have been edited into that SQL.
        let Some(sql) = self.table.as_ref().and_then(|table| table.sql().ok()) else {
            return;
        };
        if self.editor.text != sql {
            self.table = None;
        }
    }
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
    /// The rename box already had its one chance at the keyboard.
    draft_focused: bool,
    /// The id the next tab of these `Tabs` gets: raised for every tab, restored ones included, so
    /// an id never comes back with a new tab.
    next_id: u64,
}

impl Tabs {
    /// The tabs as the store saved them, or one empty `Query 1` when nothing was saved. Every tab
    /// gets an id of its own, also when the store's tabs come back under the same titles.
    pub fn new(saved: Vec<SavedTab>) -> Self {
        let mut tabs = Self {
            tabs: Vec::new(),
            active: 0,
            running: None,
            renaming: None,
            draft: String::new(),
            draft_focused: false,
            next_id: 1,
        };
        let restored: Vec<Tab> = saved
            .into_iter()
            .map(|saved| tabs.fresh_tab(saved.title, saved.sql))
            .collect();
        tabs.tabs = restored;
        if tabs.tabs.is_empty() {
            let tab = tabs.fresh_tab(default_title(&[]), String::new());
            tabs.tabs.push(tab);
        }
        tabs
    }

    /// The tab whose editor and results the app shows.
    pub fn active(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    /// Appends a tab named `Query N` for the lowest free N and shows it; returns its index. The tab
    /// is a new one under a new id, never the one that was closed at this place.
    pub fn add(&mut self) -> usize {
        let title = default_title(&self.tabs);
        let index = self.tabs.len();
        let tab = self.fresh_tab(title, String::new());
        self.tabs.push(tab);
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
            let tab = self.fresh_tab(default_title(&[]), String::new());
            self.tabs[0] = tab;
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

    /// A tab titled `title` with `sql` in its editor and nothing it has run yet, under the next id
    /// these `Tabs` hand out.
    fn fresh_tab(&mut self, title: String, sql: String) -> Tab {
        let id = self.next_id;
        self.next_id += 1;
        let mut editor = Editor::new();
        editor.set_text(sql);
        Tab {
            id,
            title,
            editor,
            sets: Vec::new(),
            status: Status::Idle,
            plans: Vec::new(),
            pinned: Vec::new(),
            table: None,
            order: None,
        }
    }

    /// Shows the tab browsing `query`'s table, adding one titled `schema.table` with that query's
    /// SQL in its editor when no tab browses it yet; returns the index of the tab shown. A tab
    /// already browsing the table keeps its filters, its order and its results.
    pub fn open_table(&mut self, query: TableQuery) -> usize {
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| same_table(tab.table.as_ref(), &query))
        {
            self.select(index);
            return index;
        }
        let index = self.tabs.len();
        // The query reaching here comes from the tree, unfiltered, so its SQL builds; one with a
        // filter that is not finished typing opens an empty editor and keeps its filters on the tab.
        let mut tab = self.fresh_tab(
            format!("{}.{}", query.schema, query.table),
            query.sql().unwrap_or_default(),
        );
        tab.table = Some(query);
        self.tabs.push(tab);
        self.active = index;
        index
    }

    /// Marks the active tab as running `query_id`: its sets, plans and local sort are cleared, its
    /// pinned sets and its editor are left alone.
    pub fn start(&mut self, query_id: u64) {
        let index = self.active;
        let tab = &mut self.tabs[index];
        tab.sets.clear();
        tab.plans.clear();
        tab.order = None;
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
                profile_id: None,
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
        let mut titled: Option<String> = None;
        let mut opened = false;

        ui.horizontal(|ui| {
            for (index, tab) in self.tabs.iter_mut().enumerate() {
                if renaming == Some(index) {
                    // Only the frame the box appears in asks for the keyboard: asking every frame
                    // takes it back from the editor whenever the user clicks away.
                    if rename(ui, &mut self.draft, !self.draft_focused) {
                        titled = Some(std::mem::take(&mut self.draft));
                    }
                    self.draft_focused = true;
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
                        self.draft = tab.title.clone();
                        self.draft_focused = false;
                        self.renaming = Some(index);
                    } else if ui
                        .add(egui::Button::new(icons::X).small())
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

/// Whether the table a tab browses is `query`'s table: same database, schema and name, however
/// different its filters are.
fn same_table(table: Option<&TableQuery>, query: &TableQuery) -> bool {
    table.is_some_and(|table| {
        table.database == query.database
            && table.schema == query.schema
            && table.table == query.table
    })
}

/// Draws the box a tab title is retyped in; `focus` hands it the keyboard this frame. True when
/// the user left the box, by Enter or by clicking away.
fn rename(ui: &mut egui::Ui, draft: &mut String, focus: bool) -> bool {
    let typing = ui.add(
        egui::TextEdit::singleline(draft)
            .char_limit(TITLE_LIMIT)
            .desired_width(RENAME_WIDTH),
    );
    if focus {
        typing.request_focus();
    }
    typing.lost_focus()
}

/// `Query N` for the lowest N no tab in `tabs` is called that.
fn default_title(tabs: &[Tab]) -> String {
    let mut number = 1;
    loop {
        let title = format!("{QUERY} {number}");
        if !tabs.iter().any(|tab| tab.title == title) {
            return title;
        }
        number += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;
    use crate::sql::table_query::Filter;

    /// A saved tab, as the store hands it over.
    fn saved(title: &str, sql: &str) -> SavedTab {
        SavedTab {
            title: title.into(),
            sql: sql.into(),
            profile_id: None,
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
        let tabs = Tabs::new(Vec::new());

        assert_eq!(tabs.saved(), [saved("Query 1", "")]);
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

    // A tab closed and a new one opened in its place, or the store's tabs coming back under the
    // same titles, must not read as the tab that was there: an id handed out twice hands one tab's
    // results area to another.
    #[test]
    fn every_tab_keeps_an_id_no_other_tab_of_its_tabs_ever_had() {
        let mut tabs = Tabs::new(vec![saved("orders", ""), saved("orders", "")]);
        let restored = tabs.tabs[1].id;
        assert_ne!(
            tabs.tabs[0].id, restored,
            "two tabs of one title are still two tabs"
        );

        let closed = tabs.tabs[0].id;
        tabs.close(0);
        tabs.add();
        tabs.close(0);
        tabs.close(0);

        let ids: Vec<u64> = tabs.tabs.iter().map(|tab| tab.id).collect();
        for gone in [closed, restored] {
            assert!(!ids.contains(&gone), "the id {gone} comes back: {ids:?}");
        }
        for (index, id) in ids.iter().enumerate() {
            assert!(
                !ids[index + 1..].contains(id),
                "two tabs share an id: {ids:?}"
            );
        }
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

    // The empty tab left behind by closing the only tab is a fresh one, so a query still running
    // there would hand its rows to a tab the user closed with it.
    #[test]
    fn closing_the_only_tab_while_it_runs_leaves_no_query_running() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.start(7);

        tabs.close(0);

        assert!(tabs.running(7).is_none());
    }

    // Closing the shown tab without moving `active` leaves it past the end of the list, or on a
    // tab the user did not mean to keep open.
    #[test]
    fn closing_the_shown_tab_shows_the_one_beside_it() {
        let mut tabs = Tabs::new(vec![
            saved("Query 1", ""),
            saved("Query 2", ""),
            saved("Query 3", ""),
        ]);
        tabs.select(2);

        tabs.close(2);

        assert_eq!(tabs.active().title, "Query 2");

        let mut tabs = Tabs::new(vec![
            saved("Query 1", ""),
            saved("Query 2", ""),
            saved("Query 3", ""),
        ]);
        tabs.select(1);

        tabs.close(1);

        assert_eq!(tabs.active().title, "Query 3");
    }

    // Decrementing the running index for every closed tab but the running one moves the rows of
    // a query to the tab on its left as soon as a tab on its right is closed.
    #[test]
    fn closing_a_tab_on_the_right_keeps_the_running_tab_running() {
        let mut tabs = Tabs::new(vec![
            saved("Query 1", ""),
            saved("Query 2", ""),
            saved("Query 3", ""),
        ]);
        tabs.start(5);

        tabs.close(1);

        assert_eq!(
            tabs.running(5).map(|tab| tab.title.clone()),
            Some("Query 1".to_owned())
        );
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

    // Pinning `sets.first()` whatever the caller asked for, or titling every pinned copy
    // `Result 0`, gives the user result tabs they cannot tell apart; the copy has to survive the
    // run that replaced its source.
    #[test]
    fn pin_copies_the_numbered_set_titled_by_number_and_minute() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.active().sets.push(result_set("7"));
        tabs.active().sets.push(result_set("9"));
        let started = chrono::Local::now().format("%H:%M").to_string();

        tabs.pin(1);
        tabs.start(5);
        let ended = chrono::Local::now().format("%H:%M").to_string();

        let (title, set) = &tabs.active().pinned[0];
        let Some((label, clock)) = title.split_once(" — ") else {
            panic!("title of {title}");
        };
        assert_eq!(label, "Result 1");
        assert!(
            clock == started || clock == ended,
            "clock of {title}, not {started} or {ended}"
        );
        assert_eq!(set.cell(0, 0), Some("9"));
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

    // A table click that opens an empty tab, or one whose editor holds no SQL, leaves the user
    // with nothing to run and no rows to look at.
    #[test]
    fn open_table_adds_a_tab_titled_schema_table_holding_its_sql() {
        let mut tabs = Tabs::new(Vec::new());

        let index = tabs.open_table(table("sales", "orders"));

        assert_eq!(index, 1);
        assert_eq!(tabs.active().title, "sales.orders");
        assert_eq!(
            tabs.active().editor.text,
            "SELECT TOP (1000) * FROM [shop].[sales].[orders];"
        );
        assert_eq!(tabs.active().table, Some(table("sales", "orders")));
    }

    // Opening a table again adding a second tab, or rebuilding its tab, throws away the filters
    // and the order the user had set on it.
    #[test]
    fn opening_a_browsed_table_again_focuses_its_tab_and_keeps_its_state() {
        let mut tabs = Tabs::new(Vec::new());
        let index = tabs.open_table(table("sales", "orders"));
        tabs.active().table.as_mut().expect("a table tab").filters =
            vec![Filter::on_value("naam", "nvarchar", Some("ada"), false)];
        tabs.active().order = Some((3, true, vec![1, 0]));
        tabs.add();

        let again = tabs.open_table(table("sales", "orders"));

        assert_eq!(again, index);
        assert_eq!(tabs.tabs.len(), 3, "no second tab for one table");
        let tab = tabs.active();
        assert_eq!(
            tab.table.as_ref().expect("still a table tab").filters,
            [Filter::on_value("naam", "nvarchar", Some("ada"), false)]
        );
        assert_eq!(tab.order, Some((3, true, vec![1, 0])));
    }

    // Taking the tab the user was typing a query in for a table, or one tab per click on the same
    // table, either loses their work or fills the strip.
    #[test]
    fn a_table_opens_a_tab_of_its_own_and_never_takes_a_free_query_tab() {
        let mut tabs = Tabs::new(vec![saved("notes", "SELECT 1")]);

        let orders = tabs.open_table(table("sales", "orders"));
        let customers = tabs.open_table(table("sales", "customers"));

        assert_eq!((orders, customers), (1, 2));
        assert_eq!(tabs.tabs.len(), 3);
        assert_eq!(tabs.tabs[0].title, "notes");
        assert_eq!(tabs.tabs[0].table, None);
        assert_eq!(tabs.tabs[0].editor.text, "SELECT 1");
        assert_eq!(tabs.tabs[2].title, "sales.customers");
    }

    // Reading a table by its name alone reuses the tab of another schema's or another database's
    // table of the same name, showing the user rows they did not click on.
    #[test]
    fn a_table_of_another_schema_or_database_opens_its_own_tab() {
        let mut tabs = Tabs::new(Vec::new());
        let orders = tabs.open_table(table("sales", "orders"));

        let hr = tabs.open_table(table("hr", "orders"));
        let other = tabs.open_table(TableQuery::new("other", "sales", "orders"));
        let again = tabs.open_table(table("sales", "orders"));

        assert_eq!((hr, other, again), (orders + 1, orders + 2, orders));
        assert_eq!(tabs.tabs.len(), 4);
        let titles: Vec<&str> = tabs.tabs.iter().map(|tab| tab.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Query 1", "sales.orders", "hr.orders", "sales.orders"]
        );
    }

    // Reusing a free tab that happens to be titled like the table, or already holds exactly that
    // table's SQL, hands the user's own query over to a table click.
    #[test]
    fn a_free_tab_titled_and_filled_like_a_table_is_not_reused_for_it() {
        let query = table("sales", "orders");
        let sql = query.sql().expect("an unfiltered query builds");
        let mut tabs = Tabs::new(vec![saved("sales.orders", &sql)]);

        let index = tabs.open_table(query);

        assert_eq!(index, 1);
        assert_eq!(tabs.tabs.len(), 2, "the free tab is left alone");
        assert_eq!(tabs.tabs[0].table, None);
        assert_eq!(tabs.tabs[1].table, Some(table("sales", "orders")));
    }

    // A table tab that survived its SQL being edited by hand re-runs the generated query over what
    // the user typed, and its filters overwrite their edit on the next Apply.
    #[test]
    fn editing_the_sql_of_a_table_tab_makes_it_a_free_query_tab() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_table(table("sales", "orders"));
        let sql = tabs.active().editor.text.clone();

        tabs.active().sync_table();
        assert!(
            tabs.active().table.is_some(),
            "untouched SQL stays a table tab"
        );

        tabs.active().editor.set_text("SELECT 1".into());
        tabs.active().editor.set_text(sql.clone());
        tabs.active().sync_table();
        assert!(
            tabs.active().table.is_some(),
            "SQL back as generated stays a table tab"
        );

        // one character off the generated SQL, a space at the end, is still a hand edit
        tabs.active().editor.set_text(format!("{sql} "));
        tabs.active().sync_table();
        assert_eq!(tabs.active().table, None);
    }

    // A filter chip the user has not finished typing makes the query unbuildable: comparing the
    // editor against a SQL that does not exist drops the table the tab is still about.
    #[test]
    fn a_table_whose_sql_cannot_be_built_keeps_its_tab() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_table(table("sales", "orders"));
        tabs.active().table.as_mut().expect("a table tab").filters =
            vec![Filter::on_value("qty", "int", Some("veel"), false)];
        tabs.active().editor.set_text("SELECT 1".into());

        tabs.active().sync_table();

        assert!(tabs.active().table.is_some());
    }

    // Rows of a new run shown in the order the user had sorted the previous run's rows by, and a
    // run in one tab clearing the sort of the tabs it did not run in.
    #[test]
    fn start_clears_the_local_sort_of_the_tab_it_runs() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);
        tabs.active().order = Some((0, false, vec![0, 1]));
        tabs.select(1);
        tabs.active().order = Some((2, true, vec![9]));
        tabs.select(0);

        tabs.start(4);

        assert_eq!(tabs.active().order, None);
        assert_eq!(tabs.tabs[1].order, Some((2, true, vec![9])));
    }

    // A sort kept for the tab on screen alone, or cleared whenever another tab is shown, loses the
    // row order of a tab the user never touched.
    #[test]
    fn switching_tabs_keeps_every_tabs_local_sort() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);
        tabs.active().order = Some((1, true, vec![2, 0, 1]));
        tabs.add();

        tabs.select(0);

        assert_eq!(tabs.active().order, Some((1, true, vec![2, 0, 1])));
    }

    /// A query for the table `schema.name` of the database `shop`.
    fn table(schema: &str, name: &str) -> TableQuery {
        TableQuery::new("shop", schema, name)
    }

    /// One frame of the strip in `ctx` with `events` as its input: the text it drew.
    fn strip(tabs: &mut Tabs, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 100.0),
            )),
            focused: true,
            events,
            ..Default::default()
        };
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

    /// The text an idle strip draws, from the second frame: egui lays a widget out in the frame
    /// after the one that added it.
    fn drawn(tabs: &mut Tabs) -> Vec<String> {
        let ctx = egui::Context::default();
        strip(tabs, &ctx, Vec::new());
        strip(tabs, &ctx, Vec::new())
    }

    /// The centre of the drawn `wanted`, to click on it.
    fn center_of(tabs: &mut Tabs, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 100.0),
            )),
            focused: true,
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| tabs.show_bar(ui));
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == wanted => {
                    Some(clipped.shape.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{wanted} is drawn"))
    }

    /// A press and a release at `pos`, twice over: egui counts a double click on two clicks in a
    /// row at one place.
    fn double_click(pos: egui::Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::default(),
        };
        vec![button(true), button(false), button(true), button(false)]
    }

    /// A key press, and the characters typed into whatever has the keyboard.
    fn keys(key: egui::Key, modifiers: egui::Modifiers, typed: &str) -> Vec<egui::Event> {
        let pressed = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut events = vec![pressed(key, modifiers)];
        if !typed.is_empty() {
            events.push(egui::Event::Text(typed.to_owned()));
        }
        events
    }

    // A strip that draws only the shown tab, or nothing at all, leaves the other tabs no click
    // target and no way to close them.
    #[test]
    fn show_bar_draws_every_tab_with_its_close_button() {
        let mut tabs = Tabs::new(vec![saved("orders", ""), saved("Query 2", "")]);

        let text = drawn(&mut tabs);

        assert!(text.iter().any(|drawn| drawn == "orders"), "{text:?}");
        assert!(text.iter().any(|drawn| drawn == "Query 2"), "{text:?}");
        assert_eq!(
            text.iter().filter(|drawn| *drawn == icons::X).count(),
            2,
            "one close mark per tab: {text:?}"
        );
        assert!(text.iter().any(|drawn| drawn == ADD), "{text:?}");
    }

    // A rename that never ends, or one whose box takes the keyboard back every frame so the typed
    // characters never reach it, both come from asking for focus while the box stays open.
    #[test]
    fn double_clicking_a_tab_title_renames_it_in_place() {
        let mut tabs = Tabs::new(vec![saved("Query 1", "")]);
        let ctx = egui::Context::default();
        strip(&mut tabs, &ctx, Vec::new());
        let title = center_of(&mut tabs, &ctx, "Query 1");

        strip(&mut tabs, &ctx, double_click(title));
        strip(&mut tabs, &ctx, Vec::new());
        strip(
            &mut tabs,
            &ctx,
            keys(egui::Key::A, egui::Modifiers::COMMAND, "orders"),
        );
        strip(
            &mut tabs,
            &ctx,
            keys(egui::Key::Enter, egui::Modifiers::NONE, ""),
        );
        strip(&mut tabs, &ctx, Vec::new());

        assert_eq!(tabs.saved(), [saved("orders", "")]);
    }

    // A title typed as only spaces, or one left empty, puts a tab in the strip with no name to
    // click.
    #[test]
    fn renaming_a_tab_to_spaces_keeps_the_title_it_had() {
        let mut tabs = Tabs::new(vec![saved("orders", "")]);
        let ctx = egui::Context::default();
        strip(&mut tabs, &ctx, Vec::new());
        let title = center_of(&mut tabs, &ctx, "orders");

        strip(&mut tabs, &ctx, double_click(title));
        strip(&mut tabs, &ctx, Vec::new());
        strip(
            &mut tabs,
            &ctx,
            keys(egui::Key::A, egui::Modifiers::COMMAND, "  "),
        );
        strip(
            &mut tabs,
            &ctx,
            keys(egui::Key::Enter, egui::Modifiers::NONE, ""),
        );
        strip(&mut tabs, &ctx, Vec::new());

        assert_eq!(tabs.saved(), [saved("orders", "")]);
    }
}
