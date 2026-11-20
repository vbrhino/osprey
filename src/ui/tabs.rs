//! Editor tabs, each keeping its own results and plans.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::es::index_query::IndexQuery;
use crate::kv::protocol::{KeyCursor, KeyHeader, StreamConsumer};
use crate::model::plan::Plan;
use crate::model::result::ResultSet;
use crate::pulsar::messages::{Ask, DEFAULT_MESSAGES, Filter, Message};
use crate::pulsar::schema::Schema;
use crate::pulsar::tree::{TopicStats, page_request};
use crate::sql::slow::TableFacts;
use crate::sql::table_query::TableQuery;
use crate::store::profiles::{Environment, Kind, Profile};
use crate::store::tabs::SavedTab;
use crate::ui::details_view::Details;
use crate::ui::editor::Editor;
use crate::ui::icons;
use crate::ui::profiles::{NO_FOLDER, environment_color, environment_name, profile_color};
use crate::ui::session::Status;
use crate::ui::theme;
use crate::ui::topic_view::{Decoded, MOMENT, TopicPage};

/// Start of the name of a tab the user has not renamed.
const QUERY: &str = "Query";

/// Button that opens a tab.
const ADD: &str = "+";

/// What the mark that closes a tab is called.
const CLOSE_TAB: &str = "Close tab";

/// What the button that opens a tab is called.
const NEW_TAB: &str = "New tab";

/// What the row of tabs bound to no connection at all is called.
const NO_CONNECTION: &str = "No connection";

/// Air between the edge of the environment band and its label, above and below.
const BAND_PADDING: f32 = 3.0;

/// Air between the edge of the environment band and its label, at the left.
const BAND_INSET: f32 = 8.0;

/// Characters a tab title may hold.
const TITLE_LIMIT: usize = 40;

/// Width of the box a tab is renamed in.
const RENAME_WIDTH: f32 = 140.0;

/// Radius of the dot a tab carries its profile's colour in.
const DOT_RADIUS: f32 = 3.0;

/// What the tab of a running query says when the connection under it went down.
const DISCONNECTED: &str = "disconnected";

/// One editor tab: its buffer, and the results of the query that ran in it.
pub struct Tab {
    /// What makes this tab this tab: no tab of the `Tabs` that hold it ever had this id before.
    pub id: u64,
    /// Name shown in the tab strip.
    pub title: String,
    /// The connection this tab belongs to: the profile it was opened on, None for a tab with no
    /// connection.
    pub profile_id: Option<i64>,
    /// The SQL typed in this tab.
    pub editor: Editor,
    /// Result sets of the query this tab ran, by set index.
    pub sets: Vec<Arc<ResultSet>>,
    /// What the query of this tab is doing.
    pub status: Status,
    /// Execution plans of the query this tab ran.
    pub plans: Vec<Plan>,
    /// The statistics summary the messages read as, when they are English statistics.
    pub statistics: Option<crate::sql::statistics::StatsSummary>,
    /// Shares of result sets the user pinned: title and set, kept across runs.
    pub pinned: Vec<(String, Arc<ResultSet>)>,
    /// What this tab shows: a table, a key, an index search, a topic, or nothing but the typed SQL.
    pub source: TabSource,
    /// How this tab shows its rows: the column it sorts on, whether that descends, and the order
    /// the rows of its sets are drawn and copied and exported in.
    pub order: Option<(usize, bool, Vec<u32>)>,
    /// What the details view of this table tab holds; None until the view is opened for the first
    /// time.
    pub details: Option<Details>,
    /// What the slow query guard knows of the table this tab browses; None until the tab opened.
    pub slow: Option<SlowFacts>,
    /// What the server said while the query of this tab ran, in the order it said it.
    pub messages: Vec<TabMessage>,
    /// Whether this tab's console is folded to its one-line strip; only a generated tab has one, and
    /// a tab that stops being generated loses it.
    console_folded: bool,
}

/// One thing the server said besides rows.
#[derive(Debug, Clone, PartialEq)]
pub enum TabMessage {
    /// A PRINT, a low-severity RAISERROR or a statistics line.
    Info(String),
    /// The rows a statement touched.
    RowsAffected(u64),
    /// An error of a batch.
    Error(String),
}

/// What a tab shows; a tab is one kind at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum TabSource {
    /// A tab whose SQL is typed by hand.
    Free,
    /// A browse of one table.
    Table(TableQuery),
    /// One key of a key-value store, and how far its value has been read.
    Key(KeyTab),
    /// One folder of a key-value store as one table: a row per key, the fields of its hashes as
    /// columns.
    Folder(FolderTab),
    /// A search on an index whose console text has not been typed over.
    Index(IndexQuery),
    /// One topic of a Pulsar broker and the page it opens as.
    Topic(TopicTab),
}

/// What the slow query guard knows of a table tab, from the one reading taken when it opened.
#[derive(Clone, Debug, PartialEq)]
pub enum SlowFacts {
    /// Asked for under this request id; the answer has not come back.
    Loading(u64),
    /// What the server said of the table.
    Ready(TableFacts),
    /// The facts could not be read: the guard asks nothing of this table.
    Unknown,
}

/// One key of a key-value store as its tab shows it: the name, the type the server reported, and
/// the paging state of the read that filled the grid.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyTab {
    /// The key as the key tree shows it: bytes written by `escape_bytes`.
    pub key: String,
    /// The type the server reported for the key.
    pub kind: String,
    /// The glob the members on screen were read with, as Redis reads a `MATCH`; empty reads every
    /// entry.
    pub filter: String,
    /// The text in the box that narrows the members: what is typed, until Enter makes it the glob
    /// the key is read with.
    pub narrowing: String,
    /// Entries of the key on screen; for a string, the bytes of its value.
    pub shown: u64,
    /// Entries the key holds; None when the server would not say.
    pub total: Option<u64>,
    /// Where the next page starts; None when the value is read to its end.
    pub next: Option<KeyCursor>,
    /// What the server says about the key, from the read that opened it; None until that read
    /// answers, and while a read of the key is on its way.
    pub header: Option<KeyHeader>,
    /// The consumer group of a stream whose readers the value pane shows; None until one is clicked.
    /// Boxed: a key tab is one variant of a tab's source, and the readers are drawn once per click.
    pub readers: Option<Box<GroupReaders>>,
}

/// What the value pane of a stream key tab shows for the consumer group that was clicked.
#[derive(Debug, Clone, PartialEq)]
pub enum GroupReaders {
    /// Its readers were asked for under `request_id` and have not come back.
    Loading { group: String, request_id: u64 },
    /// The readers of `group`, as the server named them.
    Ready {
        group: String,
        consumers: Vec<StreamConsumer>,
    },
    /// Asking for the readers of `group` failed.
    Failed { group: String, message: String },
}

impl GroupReaders {
    /// The group these readers belong to.
    pub fn group(&self) -> &str {
        match self {
            GroupReaders::Loading { group, .. }
            | GroupReaders::Ready { group, .. }
            | GroupReaders::Failed { group, .. } => group,
        }
    }

    /// The request these readers were asked under, while they are still on their way.
    fn request(&self) -> Option<u64> {
        match self {
            GroupReaders::Loading { request_id, .. } => Some(*request_id),
            _ => None,
        }
    }
}

/// One folder of a key-value store as its tab shows it: the folder the key tree named, the keys its
/// rows come from, and how many keys the folder holds.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderTab {
    /// The folder as the key tree names it: its prefix, ending in ':'.
    pub prefix: String,
    /// The keys the table reads, in key order; the Redis thread reads at most [`FOLDER_KEYS`] of
    /// them.
    pub keys: Vec<String>,
    /// Keys the folder holds, as the key tree listed them.
    pub total: usize,
}

/// One topic of a Pulsar broker as its page shows it: the name the broker answers it by, whether it
/// is split over partitions, the sub-tab on screen, the figures of the read that opened it, and the
/// messages of the read the Messages tab asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct TopicTab {
    /// The topic as the admin API names it in a path: `tenant/namespace/name`.
    pub topic: String,
    /// Whether the topic is split over partitions, which is what picks the stats read.
    pub partitioned: bool,
    /// The sub-tab of the page that is on screen.
    pub page: TopicPage,
    /// What the broker says of the topic, from the read that opened it; None until that read
    /// answers, and while a read of the topic is on its way.
    pub stats: Option<TopicStats>,
    /// What the Messages tab asks for when a read starts: how many messages, and from where.
    pub ask: Ask,
    /// How many messages the page's control asks for, held to 1..=1 000.
    pub count: u32,
    /// The time a `From` read starts at, as the page's field holds it: `YYYY-MM-DD HH:MM:SS`.
    pub from: String,
    /// The text the Messages tab greps the payloads it lists for.
    pub grep: String,
    /// What the last message read brought, in the order the read that brought them lists them.
    pub messages: Vec<Message>,
    /// The message whose payload the pane beside the list shows: its index in `messages`.
    pub selected: Option<usize>,
    /// Which rows the grep leaves, kept between the frames: the payloads are searched once when the
    /// grep or the list changes, not on every paint of the list.
    pub filter: Filter,
    /// What the broker says of the topic's schema: read once per topic per connection, and the
    /// Messages tab reads its payloads with it.
    pub schema: Schema,
    /// The payload the pane beside the list shows, read by the schema once for the message it was
    /// read from rather than on every frame the pane is drawn.
    pub decoded: Decoded,
}

impl TopicTab {
    /// The console line the page runs: the one stats request its figures come from.
    pub fn request_line(&self) -> String {
        format!("GET {}", page_request(&self.topic, self.partitioned).path)
    }
}

/// The time one hour ago, as the Messages tab words the `From` field it starts with: a read from a
/// time has a time in it the moment the page opens.
fn an_hour_ago() -> String {
    (chrono::Local::now() - chrono::Duration::hours(1))
        .format(MOMENT)
        .to_string()
}

impl Tab {
    /// The table this tab browses; None for any other kind of tab.
    pub fn table(&self) -> Option<&TableQuery> {
        match &self.source {
            TabSource::Table(table) => Some(table),
            _ => None,
        }
    }

    /// The table this tab browses, for change; None for any other kind of tab.
    pub fn table_mut(&mut self) -> Option<&mut TableQuery> {
        match &mut self.source {
            TabSource::Table(table) => Some(table),
            _ => None,
        }
    }

    /// The key this tab shows; None for any other kind of tab.
    pub fn key(&self) -> Option<&str> {
        match &self.source {
            TabSource::Key(key) => Some(&key.key),
            _ => None,
        }
    }

    /// The key this tab shows and how far it is read; None for any other kind of tab.
    pub fn key_tab(&self) -> Option<&KeyTab> {
        match &self.source {
            TabSource::Key(key) => Some(key),
            _ => None,
        }
    }

    /// The paging state of the key this tab shows, for change; None for any other kind of tab.
    pub fn key_tab_mut(&mut self) -> Option<&mut KeyTab> {
        match &mut self.source {
            TabSource::Key(key) => Some(key),
            _ => None,
        }
    }

    /// The folder this tab shows as one table; None for any other kind of tab.
    pub fn folder_tab(&self) -> Option<&FolderTab> {
        match &self.source {
            TabSource::Folder(folder) => Some(folder),
            _ => None,
        }
    }

    /// The folder this tab shows as one table, to be put over with new keys; None for any other kind
    /// of tab.
    pub fn folder_tab_mut(&mut self) -> Option<&mut FolderTab> {
        match &mut self.source {
            TabSource::Folder(folder) => Some(folder),
            _ => None,
        }
    }

    /// The index search this tab runs; None for any other kind of tab.
    pub fn index(&self) -> Option<&IndexQuery> {
        match &self.source {
            TabSource::Index(query) => Some(query),
            _ => None,
        }
    }

    /// The index search this tab runs, for change; None for any other kind of tab.
    pub fn index_mut(&mut self) -> Option<&mut IndexQuery> {
        match &mut self.source {
            TabSource::Index(query) => Some(query),
            _ => None,
        }
    }

    /// The topic this tab shows and its page; None for any other kind of tab.
    pub fn topic_tab(&self) -> Option<&TopicTab> {
        match &self.source {
            TabSource::Topic(topic) => Some(topic),
            _ => None,
        }
    }

    /// The topic this tab shows and its page, for change; None for any other kind of tab.
    pub fn topic_tab_mut(&mut self) -> Option<&mut TopicTab> {
        match &mut self.source {
            TabSource::Topic(topic) => Some(topic),
            _ => None,
        }
    }

    /// Whether this tab draws its console as one line rather than the editor: a generated tab the
    /// user has not unfolded.
    pub fn folds_console(&self) -> bool {
        self.console_folded
    }

    /// Opens this tab's console buffer on the screen; the fold is gone for the rest of the tab's life.
    pub fn unfold_console(&mut self) {
        self.console_folded = false;
    }

    /// Stops this tab being a generated one: its buffer is the user's own, so it has no request to
    /// fold back to.
    fn free_console(&mut self) {
        self.source = TabSource::Free;
        self.console_folded = false;
    }

    /// Turns the tab into a free query tab when its editor no longer holds exactly the SQL of the
    /// table it browses, or the console request of the index search it holds. A key tab holds the
    /// command the app wrote when the key was opened, which is nothing the tab can build again, so
    /// any hand edit of its buffer is the user writing their own console.
    pub fn sync_table(&mut self) {
        if let Some(query) = self.index()
            && query
                .console(&BTreeMap::new())
                .is_ok_and(|text| self.editor.text != text)
        {
            self.free_console();
        }
        if matches!(self.source, TabSource::Key(_) | TabSource::Folder(_)) {
            self.free_console();
        }
        let topic_edited = self
            .topic_tab()
            .is_some_and(|topic| self.editor.text != topic.request_line());
        if topic_edited {
            self.free_console();
        }
        // A query with a filter that is not finished typing has no SQL to compare against: the tab
        // keeps its table, because the editor cannot have been edited into that SQL.
        let Some(sql) = self.table().and_then(|table| table.sql().ok()) else {
            return;
        };
        if self.editor.text != sql {
            self.free_console();
        }
    }
}

/// What the tab bar needs to know of the profile a tab is bound to, borrowed from that profile.
pub struct TabOwner<'a> {
    /// Folder the profile lives in, "" for no folder, shown as `(no folder)`.
    pub folder: &'a str,
    /// Environment the profile points at.
    pub environment: Environment,
    /// The colour the tab carries its profile in.
    pub color: egui::Color32,
    /// Which kind of datasource the profile points at.
    pub kind: Kind,
    /// Name of the profile, which the band under the bar names.
    pub name: &'a str,
}

/// What the tab bar looks its owners up in: the saved connections the tabs are bound to.
pub struct Owners<'a> {
    /// The saved connections, as the app holds them.
    pub profiles: &'a [Profile],
    /// How often the saved connections were read back: the bar looks them up again when this changes.
    pub revision: u64,
}

/// What the bar keeps between frames: where every saved connection sits, and which folders its rows
/// name.
#[derive(Default)]
struct Bar {
    /// How many saved connections, and which revision of them, the rest was built from.
    count: usize,
    revision: u64,
    /// Where each saved connection sits in the list it was built from, by its store id.
    by_id: HashMap<i64, usize>,
    /// The profile id of every tab, in tab order, the folders were built from: a tab opened,
    /// closed or bound to another profile changes them.
    bound: Vec<Option<i64>>,
    /// The folders holding a tab, in the order the bar draws them, each named by one of its tabs'
    /// profiles.
    folders: Vec<usize>,
    /// Whether a tab bound to no saved connection is open.
    unbound: bool,
    /// How often the lookups were built: the frames that changed nothing did not build them.
    builds: u64,
}

impl Bar {
    /// The lookups the bar draws from: the ones already here while the tabs and the saved
    /// connections are what they were built from, built again the frame after any of them changes.
    fn refresh(&mut self, tabs: &[Tab], profiles: &[Profile], revision: u64) {
        let profiles_are_new = self.count != profiles.len() || self.revision != revision;
        let tabs_are_new = self.bound.len() != tabs.len()
            || !self
                .bound
                .iter()
                .zip(tabs)
                .all(|(bound, tab)| *bound == tab.profile_id);
        if !profiles_are_new && !tabs_are_new {
            return;
        }
        self.builds += 1;
        if profiles_are_new {
            self.by_id = profiles
                .iter()
                .enumerate()
                .filter_map(|(at, profile)| Some((profile.id?, at)))
                .collect();
            self.count = profiles.len();
            self.revision = revision;
        }
        self.bound = tabs.iter().map(|tab| tab.profile_id).collect();
        let mut folders: Vec<usize> = self
            .bound
            .iter()
            .copied()
            .filter_map(|bound| bound.and_then(|id| self.by_id.get(&id).copied()))
            .collect();
        folders.sort_by_key(|at| profiles[*at].folder.as_str());
        folders.dedup_by(|a, b| profiles[*a].folder == profiles[*b].folder);
        self.folders = folders;
        self.unbound = self
            .bound
            .iter()
            .any(|bound| bound.is_none_or(|id| !self.by_id.contains_key(&id)));
    }

    /// The saved connection `profile_id` names, borrowed from the list the bar was built from.
    fn profile<'a>(&self, profile_id: Option<i64>, profiles: &'a [Profile]) -> Option<&'a Profile> {
        self.by_id.get(&profile_id?).map(|at| &profiles[*at])
    }
}

/// What a folder tab's console says the read is: a comment, because no single Redis command reads a
/// folder as one table.
fn folder_line(name: &str, read: usize, total: usize) -> String {
    format!("# {read} of {total} hashes of {name}")
}

/// The group the bar's rows choose tabs by: the folder of a tab's profile and the environment it
/// points at, or `No connection` for a tab bound to no profile the app knows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group<'a> {
    /// Tabs bound to a profile in `folder`, "" for no folder, on `environment`.
    Profile {
        folder: &'a str,
        environment: Environment,
    },
    /// Tabs bound to no profile the app knows.
    Unbound,
}

impl Group<'_> {
    /// The folder the group lists, None for the tabs bound to no profile.
    fn folder(&self) -> Option<&str> {
        match self {
            Group::Profile { folder, .. } => Some(folder),
            Group::Unbound => None,
        }
    }
}

/// The group a click on row 1 or row 2 asks the bar to show.
#[derive(Clone, Copy)]
enum Picked<'a> {
    /// Every tab of `folder`, whichever environment it runs on.
    Folder(&'a str),
    /// The tabs of `folder` on `environment`.
    Environment(&'a str, Environment),
    /// The tabs bound to no profile the app knows.
    Unbound,
}

/// The editor tabs: which one is shown, and which one the running query belongs to.
pub struct Tabs {
    tabs: Vec<Tab>,
    active: usize,
    /// What every connection runs: its profile id, the tab its query runs in, and that query's id.
    /// One entry per connection, because a connection runs one command at a time, and two
    /// connections run side by side.
    running: Vec<(i64, usize, u64)>,
    /// Tab being renamed in the strip, and the title being typed for it.
    renaming: Option<usize>,
    draft: String,
    /// The rename box already had its one chance at the keyboard.
    draft_focused: bool,
    /// The id the next tab of these `Tabs` gets: raised for every tab, restored ones included, so
    /// an id never comes back with a new tab.
    next_id: u64,
    /// The tab last shown in each folder, kept by tab id because indices shift when a tab closes:
    /// under the environment it was shown on, and under no environment the tab the folder itself
    /// comes back to.
    shown_in: HashMap<String, HashMap<Option<Environment>, u64>>,
    /// The tab last shown among the tabs bound to no profile the app knows.
    unbound: Option<u64>,
    /// The bar's lookups, kept between frames: the saved connections and the folders of its rows.
    bar: Bar,
}

impl Tabs {
    /// The tabs as the store saved them, or one empty `Query 1` when nothing was saved. Every tab
    /// gets an id of its own, also when the store's tabs come back under the same titles.
    pub fn new(saved: Vec<SavedTab>) -> Self {
        let mut tabs = Self {
            tabs: Vec::new(),
            active: 0,
            running: Vec::new(),
            renaming: None,
            draft: String::new(),
            draft_focused: false,
            next_id: 1,
            shown_in: HashMap::new(),
            unbound: None,
            bar: Bar::default(),
        };
        let restored: Vec<Tab> = saved
            .into_iter()
            .map(|saved| tabs.fresh_tab(saved.title, saved.sql, saved.profile_id))
            .collect();
        tabs.tabs = restored;
        if tabs.tabs.is_empty() {
            let tab = tabs.fresh_tab(default_title(&[]), String::new(), None);
            tabs.tabs.push(tab);
        }
        tabs
    }

    /// The ids of the open tabs.
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.tabs.iter().map(|tab| tab.id)
    }

    /// The tab whose editor and results the app shows.
    pub fn active(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    /// Appends a tab on the connection of the tab now shown, named `Query N` for the lowest free
    /// N, and shows it; returns its index.
    pub fn add(&mut self) -> usize {
        let profile_id = self.tabs[self.active].profile_id;
        self.add_for(profile_id)
    }

    /// Appends a tab bound to `profile_id`, named `Query N` for the lowest free N, and shows it;
    /// returns its index. The tab is a new one under a new id, never the one that was closed at
    /// this place.
    pub fn add_for(&mut self, profile_id: Option<i64>) -> usize {
        let title = default_title(&self.tabs);
        let index = self.tabs.len();
        let tab = self.fresh_tab(title, String::new(), profile_id);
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
            let tab = self.fresh_tab(default_title(&[]), String::new(), None);
            self.tabs[0] = tab;
            self.active = 0;
            self.running.clear();
            self.forget_closed();
            return;
        }
        self.tabs.remove(index);
        if index < self.active {
            self.active -= 1;
        }
        self.active = self.active.min(self.tabs.len() - 1);
        self.running.retain(|(_, running, _)| *running != index);
        for (_, running, _) in &mut self.running {
            if *running > index {
                *running -= 1;
            }
        }
        self.forget_closed();
    }

    /// Forgets every remembered tab that is no longer open, so a clicked folder or environment
    /// never reaches for a closed tab.
    fn forget_closed(&mut self) {
        let live: Vec<u64> = self.tabs.iter().map(|tab| tab.id).collect();
        for by_environment in self.shown_in.values_mut() {
            by_environment.retain(|_, id| live.contains(id));
        }
        self.shown_in
            .retain(|_, by_environment| !by_environment.is_empty());
        if self.unbound.is_some_and(|id| !live.contains(&id)) {
            self.unbound = None;
        }
    }

    /// Closes the tab now shown, as [`Tabs::close`] does.
    pub fn close_active(&mut self) {
        self.close(self.active);
    }

    /// Shows tab `index`; an index of no tab changes nothing.
    pub fn select(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
        }
    }

    /// A tab titled `title`, bound to `profile_id`, with `sql` in its editor and nothing it has run
    /// yet, under the next id these `Tabs` hand out.
    fn fresh_tab(&mut self, title: String, sql: String, profile_id: Option<i64>) -> Tab {
        let id = self.next_id;
        self.next_id += 1;
        let mut editor = Editor::new();
        editor.set_text(sql);
        Tab {
            id,
            title,
            profile_id,
            editor,
            sets: Vec::new(),
            status: Status::Idle,
            plans: Vec::new(),
            messages: Vec::new(),
            statistics: None,
            pinned: Vec::new(),
            source: TabSource::Free,
            order: None,
            details: None,
            slow: None,
            console_folded: false,
        }
    }

    /// Shows the tab of `profile_id` browsing `query`'s table, adding one titled `schema.table`
    /// with that query's SQL in its editor when no tab of that connection browses it yet; returns
    /// the index of the tab shown. A tab already browsing the table keeps its filters, its order
    /// and its results, and the same table on another connection gets a tab of its own.
    pub fn open_table(&mut self, profile_id: i64, query: TableQuery) -> usize {
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| tab.profile_id == Some(profile_id) && same_table(tab.table(), &query))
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
            Some(profile_id),
        );
        tab.source = TabSource::Table(query);
        self.tabs.push(tab);
        self.active = index;
        index
    }

    /// Shows the tab of `profile_id` for `key`, adding one titled with the key when no tab of that
    /// connection shows it yet; returns the index of the tab shown. A tab that already shows the key
    /// keeps the pages it read.
    pub fn open_key(&mut self, profile_id: i64, key: &str, kind: &str) -> usize {
        if let Some(index) = self
            .tabs
            .iter()
            .position(|tab| tab.profile_id == Some(profile_id) && tab.key() == Some(key))
        {
            self.select(index);
            return index;
        }
        let index = self.tabs.len();
        let mut tab = self.fresh_tab(key.to_owned(), String::new(), Some(profile_id));
        tab.source = TabSource::Key(KeyTab {
            key: key.to_owned(),
            kind: kind.to_owned(),
            filter: String::new(),
            narrowing: String::new(),
            shown: 0,
            total: None,
            next: None,
            header: None,
            readers: None,
        });
        tab.console_folded = true;
        self.tabs.push(tab);
        self.active = index;
        index
    }

    /// Shows the tab of `profile_id` for the folder `prefix` as one table, adding one titled with
    /// the folder when no tab of that connection shows it yet; returns the index of the tab shown. A
    /// tab that already shows the folder is put over with the keys and the count it is given: the
    /// tree may have listed more keys, or fewer, since it was opened.
    pub fn open_folder(
        &mut self,
        profile_id: i64,
        prefix: &str,
        keys: Vec<String>,
        total: usize,
    ) -> usize {
        let name = prefix.strip_suffix(':').unwrap_or(prefix);
        if let Some(index) = self.tabs.iter().position(|tab| {
            tab.profile_id == Some(profile_id)
                && tab
                    .folder_tab()
                    .is_some_and(|folder| folder.prefix == prefix)
        }) {
            self.select(index);
            let line = folder_line(name, keys.len(), total);
            let tab = &mut self.tabs[index];
            tab.editor.text = line;
            if let Some(folder) = tab.folder_tab_mut() {
                folder.keys = keys;
                folder.total = total;
            }
            return index;
        }
        let index = self.tabs.len();
        let mut tab = self.fresh_tab(
            name.to_owned(),
            folder_line(name, keys.len(), total),
            Some(profile_id),
        );
        tab.source = TabSource::Folder(FolderTab {
            prefix: prefix.to_owned(),
            keys,
            total,
        });
        tab.console_folded = true;
        self.tabs.push(tab);
        self.active = index;
        index
    }

    /// Whether a tab of `profile_id` already searches `index`.
    pub fn has_index(&self, profile_id: i64, index: &str) -> bool {
        self.tabs.iter().any(|tab| {
            tab.profile_id == Some(profile_id)
                && tab.index().is_some_and(|query| query.index == index)
        })
    }

    /// Shows the tab of `profile_id` for `index`, adding one titled with the index and holding a
    /// search of its first 1000 documents when no tab of that connection shows it yet; returns the
    /// index of the tab shown. A tab already searching the index keeps its search, filters and
    /// order.
    pub fn open_index(&mut self, profile_id: i64, index: &str) -> usize {
        if let Some(position) = self.tabs.iter().position(|tab| {
            tab.profile_id == Some(profile_id)
                && tab.index().is_some_and(|query| query.index == index)
        }) {
            self.select(position);
            return position;
        }
        let position = self.tabs.len();
        let query = IndexQuery::new(index);
        let script = query.console(&BTreeMap::new()).unwrap_or_default();
        let mut tab = self.fresh_tab(index.to_owned(), script, Some(profile_id));
        tab.source = TabSource::Index(query);
        tab.console_folded = true;
        self.tabs.push(tab);
        self.active = position;
        position
    }

    /// Shows the tab of `profile_id` for `topic`, adding one titled with the topic and reading its
    /// figures when no tab of that connection shows it yet; returns the index of the tab shown. A
    /// tab already showing the topic keeps its sub-tab and its figures, and the same topic on
    /// another connection gets a tab of its own.
    pub fn open_topic(&mut self, profile_id: i64, topic: &str, partitioned: bool) -> usize {
        if let Some(index) = self.tabs.iter().position(|tab| {
            tab.profile_id == Some(profile_id)
                && tab.topic_tab().is_some_and(|held| held.topic == topic)
        }) {
            self.select(index);
            return index;
        }
        let index = self.tabs.len();
        let line = page_request(topic, partitioned).path;
        let mut tab = self.fresh_tab(
            topic.rsplit('/').next().unwrap_or(topic).to_owned(),
            format!("GET {line}"),
            Some(profile_id),
        );
        tab.source = TabSource::Topic(TopicTab {
            topic: topic.to_owned(),
            partitioned,
            page: TopicPage::default(),
            stats: None,
            ask: Ask::default(),
            count: DEFAULT_MESSAGES,
            from: an_hour_ago(),
            grep: String::new(),
            messages: Vec::new(),
            selected: None,
            filter: Filter::default(),
            schema: Schema::default(),
            decoded: Decoded::default(),
        });
        tab.console_folded = true;
        self.tabs.push(tab);
        self.active = index;
        index
    }

    /// Marks the active tab as running `query_id` for `profile_id`: its sets, plans and local sort
    /// are cleared, its pinned sets and its editor are left alone. A tab bound to another
    /// connection is refused: false, and nothing about these tabs changes.
    pub fn start(&mut self, profile_id: i64, query_id: u64) -> bool {
        let index = self.active;
        if self.tabs[index]
            .profile_id
            .is_some_and(|owner| owner != profile_id)
        {
            return false;
        }
        let tab = &mut self.tabs[index];
        tab.sets.clear();
        tab.plans.clear();
        tab.messages.clear();
        tab.statistics = None;
        tab.order = None;
        // A key tab starts its value over: a cursor kept from the query before would append the
        // second page of the old read to the first page of the new one.
        if let Some(key) = tab.key_tab_mut() {
            key.shown = 0;
            key.total = None;
            key.next = None;
            key.header = None;
        }
        // A topic page starts its figures over: kept from the read before, the page would show the
        // backlog of a topic as it was before this run. Its messages start over too: a walk that is
        // on its way streams into the list the read before filled would double every message.
        if let Some(topic) = tab.topic_tab_mut() {
            topic.stats = None;
            topic.messages.clear();
            topic.selected = None;
            topic.filter = Filter::default();
        }
        tab.status = Status::Running { rows: 0 };
        self.running.retain(|(owner, _, _)| *owner != profile_id);
        self.running.push((profile_id, index, query_id));
        true
    }

    /// Marks the active tab as running `query_id` on top of what it already shows: its sets and its
    /// paging stay, only its row count starts over. False for a tab bound to another connection.
    pub fn continue_run(&mut self, profile_id: i64, query_id: u64) -> bool {
        let index = self.active;
        if self.tabs[index]
            .profile_id
            .is_some_and(|owner| owner != profile_id)
        {
            return false;
        }
        let tab = &mut self.tabs[index];
        // A local order permutes the rows it was computed over; kept over a longer set it hides the
        // rows that come with the next page.
        tab.order = None;
        tab.status = Status::Running { rows: 0 };
        self.running.retain(|(owner, _, _)| *owner != profile_id);
        self.running.push((profile_id, index, query_id));
        true
    }

    /// The tab of `profile_id` running `query_id`, while that connection runs that query: its
    /// results go there whichever tab is shown, and another connection runs its own query there
    /// at the same time.
    pub fn running(&mut self, profile_id: i64, query_id: u64) -> Option<&mut Tab> {
        let index = self
            .running
            .iter()
            .find(|(owner, _, running)| *owner == profile_id && *running == query_id)?
            .1;
        self.tabs.get_mut(index)
    }

    /// The page of `topic` on `profile_id`, whichever tab holds it: what a broker says of a topic's
    /// schema belongs to that topic's page, whether or not it is the tab on screen.
    pub fn topic_page(&mut self, profile_id: i64, topic: &str) -> Option<&mut TopicTab> {
        self.tabs
            .iter_mut()
            .find(|tab| {
                tab.profile_id == Some(profile_id)
                    && tab.topic_tab().is_some_and(|held| held.topic == topic)
            })
            .and_then(Tab::topic_tab_mut)
    }

    /// The tab waiting for the details it asked for under `request_id`.
    pub fn awaiting_details(&mut self, request_id: u64) -> Option<&mut Tab> {
        self.tabs
            .iter_mut()
            .find(|tab| tab.details == Some(Details::Loading(request_id)))
    }

    /// The tab waiting for the facts its guard asked for under `request_id`.
    pub fn awaiting_slow_facts(&mut self, request_id: u64) -> Option<&mut Tab> {
        self.tabs
            .iter_mut()
            .find(|tab| tab.slow == Some(SlowFacts::Loading(request_id)))
    }

    /// The key tab waiting for the readers of a consumer group it asked for under `request_id`.
    pub fn awaiting_readers(&mut self, request_id: u64) -> Option<&mut KeyTab> {
        self.tabs.iter_mut().find_map(|tab| {
            let key = tab.key_tab_mut()?;
            (key.readers
                .as_ref()
                .is_some_and(|readers| readers.request() == Some(request_id)))
            .then_some(key)
        })
    }

    /// The query `profile_id` runs is over: no tab of that connection runs.
    pub fn finish(&mut self, profile_id: i64) {
        self.running.retain(|(owner, _, _)| *owner != profile_id);
    }

    /// Ends the query `profile_id` runs with "disconnected" when it was still running, keeping the
    /// rows it had already: a tab that found a failure of its own keeps that reason.
    pub fn disconnected(&mut self, profile_id: i64) {
        let index = self
            .running
            .iter()
            .find(|(owner, _, _)| *owner == profile_id)
            .map(|(_, index, _)| *index);
        if let Some(tab) = index.and_then(|index| self.tabs.get_mut(index))
            && matches!(tab.status, Status::Running { .. })
        {
            tab.status = Status::Failed(DISCONNECTED.to_owned());
        }
        self.finish(profile_id);
    }

    /// Shares set `set_index` of the active tab into its pinned list, titled
    /// `Result {set_index} — HH:MM`; a set the tab does not have pins nothing.
    pub fn pin(&mut self, set_index: usize) {
        let index = self.active;
        let Some(set) = self.tabs[index].sets.get(set_index).map(Arc::clone) else {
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
                profile_id: tab.profile_id,
            })
            .collect()
    }

    /// Draws the tab bar in three rows: the folders holding open tabs, `No connection` last; the
    /// environments of the shown tab's folder as pills, the shown one filled stronger; and the tabs of
    /// that folder and environment, each starting with the kind glyph of its profile and carrying a
    /// dot in its colour, weak for a tab bound to no profile the app knows. A click on a folder or an
    /// environment shows the tab last shown there, else its first; a click shows a tab, `×` closes it,
    /// `+` opens one on the connection of the tab shown, a double click renames it in place, and the
    /// tab a query runs in shows a spinner. Under the rows a band names the environment of the shown
    /// tab in its colour. `owners` is the saved connections the tabs are bound to.
    pub fn show_bar(&mut self, ui: &mut egui::Ui, owners: Owners<'_>) {
        let Owners { profiles, revision } = owners;
        self.bar.refresh(&self.tabs, profiles, revision);
        let owners: Vec<Option<TabOwner<'_>>> = self
            .tabs
            .iter()
            .map(|tab| {
                self.bar
                    .profile(tab.profile_id, profiles)
                    .map(|profile| TabOwner {
                        folder: profile.folder.as_str(),
                        environment: profile.environment,
                        color: profile_color(profile),
                        kind: profile.kind,
                        name: profile.name.as_str(),
                    })
            })
            .collect();
        let shown_owner = owners.get(self.active).and_then(Option::as_ref);
        let chosen = group_of(shown_owner);
        if let Some(tab) = self.tabs.get(self.active) {
            self.remember(chosen, tab.id);
        }

        let active = self.active;
        let renaming = self.renaming;
        let mut shown = None;
        let mut closed = None;
        let mut titled: Option<String> = None;
        let mut opened = false;
        let mut picked: Option<Picked<'_>> = None;

        // Row 1: the folders holding open tabs, in the order the connection tree lists them, and
        // `No connection` last, only when a tab bound to no profile is open.
        row(ui, "folders", |ui| {
            for at in self.bar.folders.iter().copied() {
                let folder = profiles[at].folder.as_str();
                if ui
                    .selectable_label(chosen.folder() == Some(folder), folder_label(folder))
                    .clicked()
                {
                    picked = Some(Picked::Folder(folder));
                }
            }
            if self.bar.unbound
                && ui
                    .selectable_label(chosen == Group::Unbound, NO_CONNECTION)
                    .clicked()
            {
                picked = Some(Picked::Unbound);
            }
        });

        // Row 2: the environments the shown folder holds a tab for, in the order the profile form
        // lists them; a tab of no connection has no environment to choose from.
        if let Group::Profile {
            folder,
            environment: chosen_environment,
        } = chosen
        {
            row(ui, "environments", |ui| {
                for environment in Environment::ALL {
                    if !owners
                        .iter()
                        .flatten()
                        .any(|other| other.folder == folder && other.environment == environment)
                    {
                        continue;
                    }
                    let label = environment.label();
                    let color = environment_color(environment);
                    let pill = if environment == chosen_environment {
                        theme::pill_selected(ui, label, color)
                    } else {
                        theme::pill(ui, label, color)
                    };
                    if theme::clickable(pill.interact(egui::Sense::click())).clicked() {
                        picked = Some(Picked::Environment(folder, environment));
                    }
                }
            });
        }

        // Row 3: the tabs of the chosen folder and environment, in the order they were opened.
        row(ui, "tabs", |ui| {
            for (index, tab) in self.tabs.iter_mut().enumerate() {
                let owner = owners.get(index).and_then(Option::as_ref);
                if group_of(owner) != chosen {
                    continue;
                }
                if renaming == Some(index) {
                    // Only the frame the box appears in asks for the keyboard: asking every frame
                    // takes it back from the editor whenever the user clicks away.
                    if rename(ui, &mut self.draft, !self.draft_focused) {
                        titled = Some(std::mem::take(&mut self.draft));
                    }
                    self.draft_focused = true;
                } else {
                    if let Some(owner) = owner {
                        theme::glyph(ui, icons::kind_icon(owner.kind), owner.kind.display());
                    }
                    let weak = ui.visuals().weak_text_color();
                    colour_dot(ui, owner.map_or(weak, |owner| owner.color));
                    let title = ui
                        .selectable_label(index == active, &tab.title)
                        .on_hover_text(&tab.title);
                    if self.running.iter().any(|(_, run, _)| *run == index) {
                        ui.add(egui::Spinner::new());
                    }
                    if title.clicked() {
                        shown = Some(index);
                    }
                    if title.double_clicked() {
                        self.draft = tab.title.clone();
                        self.draft_focused = false;
                        self.renaming = Some(index);
                    } else if theme::icon_button(ui, icons::X, CLOSE_TAB).clicked() {
                        closed = Some(index);
                    }
                }
            }
            if theme::icon_button(ui, ADD, NEW_TAB).clicked() {
                opened = true;
            }
        });

        if let Some(owner) = shown_owner {
            band(ui, owner.environment, owner.name);
        }

        if let Some(picked) = picked
            && let Some(index) = self.tab_in(&owners, picked)
        {
            self.select(index);
        }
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

    /// Keeps `id` as the tab last shown in `group`, and in its folder: a folder or environment
    /// clicked back comes to that tab, not to whichever one sits in its place now.
    fn remember(&mut self, group: Group<'_>, id: u64) {
        let Group::Profile {
            folder,
            environment,
        } = group
        else {
            if self.unbound != Some(id) {
                self.unbound = Some(id);
            }
            return;
        };
        for environment in [Some(environment), None] {
            let known = self
                .shown_in
                .get(folder)
                .and_then(|by_environment| by_environment.get(&environment));
            if known == Some(&id) {
                continue;
            }
            self.shown_in
                .entry(folder.to_owned())
                .or_default()
                .insert(environment, id);
        }
    }

    /// The tab a click on `picked` shows: the one last shown there while it is still open, else the
    /// first tab of that group.
    fn tab_in(&self, owners: &[Option<TabOwner<'_>>], picked: Picked<'_>) -> Option<usize> {
        let remembered = match picked {
            Picked::Folder(folder) => self
                .shown_in
                .get(folder)
                .and_then(|by_environment| by_environment.get(&None)),
            Picked::Environment(folder, environment) => self
                .shown_in
                .get(folder)
                .and_then(|by_environment| by_environment.get(&Some(environment))),
            Picked::Unbound => self.unbound.as_ref(),
        }
        .copied();
        let mut first = None;
        for (index, tab) in self.tabs.iter().enumerate() {
            if !of_group(owners.get(index).and_then(Option::as_ref), picked) {
                continue;
            }
            first.get_or_insert(index);
            if remembered == Some(tab.id) {
                return Some(index);
            }
        }
        first
    }
}

/// The group a tab bound to `owner` is shown in; a tab bound to no profile the app knows is in
/// `No connection`.
fn group_of<'a>(owner: Option<&TabOwner<'a>>) -> Group<'a> {
    match owner {
        Some(owner) => Group::Profile {
            folder: owner.folder,
            environment: owner.environment,
        },
        None => Group::Unbound,
    }
}

/// Whether a tab bound to `owner` is one of the tabs `picked` names.
fn of_group(owner: Option<&TabOwner<'_>>, picked: Picked<'_>) -> bool {
    match (group_of(owner), picked) {
        (Group::Unbound, Picked::Unbound) => true,
        (Group::Profile { folder, .. }, Picked::Folder(wanted)) => folder == wanted,
        (
            Group::Profile {
                folder,
                environment,
            },
            Picked::Environment(wanted, wanted_environment),
        ) => folder == wanted && environment == wanted_environment,
        _ => false,
    }
}

/// The name a folder is listed under, which for a profile with no folder is the name the connection
/// tree gives it.
fn folder_label(folder: &str) -> &str {
    if folder.is_empty() { NO_FOLDER } else { folder }
}

/// One row of the bar: one line high, scrolling sideways when it is wider than the panel. `name`
/// tells the rows apart, so each scrolls on its own.
fn row(ui: &mut egui::Ui, name: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::horizontal().id_salt(name).show(ui, |ui| {
        ui.horizontal(add);
    });
}

/// The band under the bar: filled with the colour of the shown tab's environment over the whole
/// panel, and naming that environment and the profile the tab runs on.
fn band(ui: &mut egui::Ui, environment: Environment, profile: &str) {
    let color = environment_color(environment);
    let line = ui.text_style_height(&egui::TextStyle::Small);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), line + 2.0 * BAND_PADDING),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(rect, 0.0, color);
    let label = egui::RichText::new(format!(
        "{} · {profile}",
        environment_name(environment).to_uppercase()
    ))
    .small()
    .strong()
    .color(theme::fill_text_color(color));
    let text = egui::Rect::from_min_size(
        rect.left_center() + egui::vec2(BAND_INSET, -0.5 * line),
        egui::vec2((rect.width() - 2.0 * BAND_INSET).max(0.0), line),
    );
    ui.put(text, egui::Label::new(label).selectable(false));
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

/// The dot a tab carries its profile's colour in, in front of its title.
fn colour_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(2.0 * DOT_RADIUS, 2.0 * DOT_RADIUS),
        egui::Sense::hover(),
    );
    ui.painter().circle_filled(rect.center(), DOT_RADIUS, color);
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
    use crate::conn::config::ConnConfig;
    use crate::model::result::ColumnMeta;
    use crate::sql::table_query::Filter;
    use std::time::Duration;

    /// A connection the tabs of these tests belong to.
    const PROFILE: i64 = 1;

    /// Another connection, never the one a tab of these tests is bound to.
    const OTHER: i64 = 2;

    /// A connection in folder `B`, so a second folder is always in play.
    const THIRD: i64 = 3;

    /// A connection in no folder at all.
    const FOLDERLESS: i64 = 4;

    /// A connection of another kind, Redis.
    const REDIS: i64 = 5;

    /// A connection on an environment no tab of folder `A` runs on.
    const DEV_B: i64 = 6;

    /// A connection the app no longer has, which a tab can still be bound to.
    const GONE: i64 = 99;

    /// A saved tab, as the store hands it over.
    fn saved(title: &str, sql: &str) -> SavedTab {
        SavedTab {
            title: title.into(),
            sql: sql.into(),
            profile_id: None,
        }
    }

    /// A saved tab bound to `profile`, with an empty buffer.
    fn saved_on(title: &str, profile: i64) -> SavedTab {
        SavedTab {
            title: title.into(),
            sql: String::new(),
            profile_id: Some(profile),
        }
    }

    /// A result set of one column and one row holding `value`.
    fn result_set(value: &str) -> Arc<ResultSet> {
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
        Arc::new(set)
    }

    /// An execution plan of one statement without operations.
    fn plan() -> Plan {
        Plan {
            statement: "SELECT 1".into(),
            total_cost: 1.0,
            roots: Vec::new(),
            missing_indexes: Vec::new(),
            properties: Default::default(),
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

    // A tab opened on a connection that reopens without one, or a save that drops the profile, puts
    // the tab's next run on whichever connection happens to be open.
    #[test]
    fn add_for_binds_a_tab_and_the_saved_tabs_keep_that_profile() {
        let mut tabs = Tabs::new(Vec::new());

        let index = tabs.add_for(Some(PROFILE));

        assert_eq!(index, 1);
        assert_eq!(tabs.active().profile_id, Some(PROFILE));
        assert_eq!(tabs.saved()[index].profile_id, Some(PROFILE));
        let reopened = Tabs::new(tabs.saved());
        let bound: Vec<Option<i64>> = reopened.tabs.iter().map(|tab| tab.profile_id).collect();
        assert_eq!(bound, [None, Some(PROFILE)]);
    }

    // A tab the `+` button opens without the connection of the tab it was opened next to runs its
    // query on whichever connection the user happens to have open.
    #[test]
    fn add_binds_the_new_tab_to_the_connection_of_the_tab_shown() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.add_for(Some(PROFILE));

        tabs.add();

        assert_eq!(tabs.active().profile_id, Some(PROFILE));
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
        tabs.start(PROFILE, 7);

        tabs.close(0);

        assert!(tabs.running(PROFILE, 7).is_none());
    }

    // The empty tab left behind by closing the only tab is a fresh one, so a query still running
    // there would hand its rows to a tab the user closed with it.
    #[test]
    fn closing_the_only_tab_while_it_runs_leaves_no_query_running() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.start(PROFILE, 7);

        tabs.close(0);

        assert!(tabs.running(PROFILE, 7).is_none());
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
        tabs.start(PROFILE, 5);

        tabs.close(1);

        assert_eq!(
            tabs.running(PROFILE, 5).map(|tab| tab.title.clone()),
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
        tabs.start(PROFILE, 9);
        tabs.select(2);

        tabs.close(0);

        assert_eq!(tabs.active().title, "Query 3");
        assert_eq!(
            tabs.running(PROFILE, 9).map(|tab| tab.title.clone()),
            Some("Query 2".to_owned())
        );
    }

    // Shifting or dropping only the first running entry when a tab closes moves the rows of a
    // streaming query into the tab beside it, and a closed tab that keeps its run hands its rows to
    // a tab the user closed.
    #[test]
    fn closing_a_tab_shifts_every_running_tab_around_it() {
        const THIRD: i64 = 3;
        /// The title of the tab `profile` runs `query` in, None when it runs no tab.
        fn titled(tabs: &mut Tabs, profile: i64, query: u64) -> Option<String> {
            tabs.running(profile, query).map(|tab| tab.title.clone())
        }
        let mut tabs = Tabs::new(vec![
            saved("a", ""),
            saved("b", ""),
            saved("c", ""),
            saved("d", ""),
        ]);
        tabs.select(0);
        tabs.start(PROFILE, 10);
        tabs.select(2);
        tabs.start(OTHER, 20);
        tabs.select(3);
        tabs.start(THIRD, 30);

        tabs.close(1);

        assert_eq!(titled(&mut tabs, PROFILE, 10), Some("a".to_owned()));
        assert_eq!(titled(&mut tabs, OTHER, 20), Some("c".to_owned()));
        assert_eq!(titled(&mut tabs, THIRD, 30), Some("d".to_owned()));

        tabs.close(2);

        assert_eq!(titled(&mut tabs, PROFILE, 10), Some("a".to_owned()));
        assert_eq!(titled(&mut tabs, OTHER, 20), Some("c".to_owned()));
        assert!(titled(&mut tabs, THIRD, 30).is_none(), "its tab is closed");
    }

    // Clearing the whole tab for a new run also throws away the set the user pinned to compare
    // the new result with.
    #[test]
    fn start_clears_sets_and_plans_and_keeps_pinned_sets() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.active().sets.push(result_set("1"));
        tabs.active().plans.push(plan());
        tabs.active()
            .messages
            .push(TabMessage::Info("old".to_owned()));
        tabs.pin(0);

        tabs.start(PROFILE, 3);

        assert!(tabs.active().sets.is_empty());
        assert!(tabs.active().plans.is_empty());
        assert!(tabs.active().messages.is_empty());
        assert_eq!(tabs.active().pinned.len(), 1);
        assert_eq!(tabs.active().status, Status::Running { rows: 0 });
    }

    // Rows of a query the user replaced, or of one that already finished, still finding a tab to
    // write them into.
    #[test]
    fn running_answers_only_for_the_query_still_running() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.start(PROFILE, 7);

        assert!(tabs.running(PROFILE, 6).is_none());
        assert!(tabs.running(PROFILE, 7).is_some());
        tabs.finish(PROFILE);
        assert!(tabs.running(PROFILE, 7).is_none());
    }

    // Handing the running query to the tab that is shown now puts the rows of a query into
    // another tab the moment the user clicks elsewhere.
    #[test]
    fn running_finds_the_tab_that_started_the_query() {
        let mut tabs = Tabs::new(vec![saved("Query 1", ""), saved("Query 2", "")]);
        tabs.start(PROFILE, 4);
        tabs.select(1);

        tabs.running(PROFILE, 4)
            .expect("running tab")
            .sets
            .push(result_set("1"));

        assert!(tabs.active().sets.is_empty());
        tabs.select(0);
        assert_eq!(tabs.active().sets.len(), 1);
    }

    // One running slot for every tab together, or a run on the second connection ending the run of
    // the first, throws away the rows of a query still streaming on another server.
    #[test]
    fn two_connections_run_a_tab_each_and_finish_ends_only_theirs() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.add_for(Some(PROFILE));
        let second = tabs.add_for(Some(OTHER));
        let (first_id, second_id) = (tabs.tabs[first].id, tabs.tabs[second].id);
        tabs.select(first);
        assert!(tabs.start(PROFILE, 7));
        tabs.select(second);
        assert!(tabs.start(OTHER, 8));

        assert_eq!(tabs.running(PROFILE, 7).map(|tab| tab.id), Some(first_id));
        assert_eq!(tabs.running(OTHER, 8).map(|tab| tab.id), Some(second_id));
        assert!(tabs.running(PROFILE, 8).is_none());
        assert!(tabs.running(OTHER, 7).is_none());

        tabs.finish(PROFILE);

        assert!(tabs.running(PROFILE, 7).is_none());
        assert_eq!(tabs.running(OTHER, 8).map(|tab| tab.id), Some(second_id));
    }

    // Sending a run to the tab on screen without asking which connection it belongs to runs the
    // query of one server against another, and shows its rows in the wrong tab.
    #[test]
    fn start_refuses_a_tab_bound_to_another_connection() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.add_for(Some(PROFILE));

        let started = tabs.start(OTHER, 7);

        assert!(!started, "the tab belongs to profile {PROFILE}");
        assert!(tabs.running(OTHER, 7).is_none());
        assert!(tabs.running(PROFILE, 7).is_none());
        assert_eq!(tabs.active().status, Status::Idle, "the tab is left alone");
    }

    // A tab with no connection — a fresh one, or one restored from a save that predates profiles —
    // is the ordinary tab to run in: refusing it leaves the user no tab that runs.
    #[test]
    fn a_tab_with_no_connection_takes_the_run_of_the_open_connection() {
        let mut tabs = Tabs::new(Vec::new());
        let id = tabs.active().id;

        assert!(tabs.start(PROFILE, 7));

        assert_eq!(tabs.running(PROFILE, 7).map(|tab| tab.id), Some(id));
        assert_eq!(tabs.active().profile_id, None, "the tab stays unbound");
    }

    // A second run on a connection that keeps the tab it ran before in its running list hands the
    // old query's rows to a tab the user replaced, and leaves two tabs to answer one connection.
    #[test]
    fn a_new_run_on_a_connection_replaces_the_tab_it_ran() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.add_for(Some(PROFILE));
        let second = tabs.add_for(Some(PROFILE));
        let second_id = tabs.tabs[second].id;
        tabs.select(first);
        tabs.start(PROFILE, 1);
        tabs.select(second);
        tabs.start(PROFILE, 2);

        assert!(tabs.running(PROFILE, 1).is_none(), "the old run is over");
        assert_eq!(
            tabs.running(PROFILE, 2).map(|tab| tab.id),
            Some(second_id),
            "the new run holds the slot"
        );
    }

    // A connection going down ending every run fails the query of a tab on another server, and one
    // ending no run leaves a spinner turning forever.
    #[test]
    fn disconnected_ends_the_run_of_its_connection_and_keeps_its_rows() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.add_for(Some(PROFILE));
        let second = tabs.add_for(Some(OTHER));
        tabs.select(first);
        tabs.start(PROFILE, 7);
        tabs.select(second);
        tabs.start(OTHER, 8);
        tabs.tabs[first].sets.push(result_set("1"));

        tabs.disconnected(PROFILE);

        assert_eq!(
            tabs.tabs[first].status,
            Status::Failed("disconnected".to_owned())
        );
        assert_eq!(tabs.tabs[first].sets.len(), 1, "its rows stay");
        assert!(tabs.running(PROFILE, 7).is_none());
        assert!(matches!(tabs.tabs[second].status, Status::Running { .. }));
        assert!(tabs.running(OTHER, 8).is_some());
    }

    // A connection that drops after the query already failed overwrites the reason the user needs
    // to fix it with the word "disconnected".
    #[test]
    fn disconnected_keeps_the_failure_a_tab_found_itself() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.add_for(Some(PROFILE));
        tabs.start(PROFILE, 7);
        tabs.active().status = Status::Failed("result too large".to_owned());

        tabs.disconnected(PROFILE);

        assert_eq!(
            tabs.active().status,
            Status::Failed("result too large".to_owned())
        );
        assert!(tabs.running(PROFILE, 7).is_none());
    }

    // A connection that goes down while it runs nothing ending another connection's run, or the
    // finished result of one of its own tabs, fails work that has nothing to do with it.
    #[test]
    fn disconnected_of_a_connection_running_nothing_changes_nothing() {
        let mut tabs = Tabs::new(Vec::new());
        let idle = tabs.add_for(Some(PROFILE));
        let running = tabs.add_for(Some(OTHER));
        tabs.select(running);
        tabs.start(OTHER, 8);
        tabs.tabs[idle].sets.push(result_set("1"));
        tabs.tabs[idle].status = Status::Done {
            rows: 1,
            elapsed: Duration::ZERO,
        };

        tabs.disconnected(PROFILE);

        assert_eq!(
            tabs.tabs[idle].status,
            Status::Done {
                rows: 1,
                elapsed: Duration::ZERO,
            },
            "its finished result stands"
        );
        assert_eq!(tabs.tabs[idle].sets.len(), 1, "and keeps its rows");
        assert!(matches!(tabs.tabs[running].status, Status::Running { .. }));
        assert!(tabs.running(OTHER, 8).is_some());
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
        let tab = tabs.active();
        assert!(
            Arc::ptr_eq(&tab.sets[1], &tab.pinned[0].1),
            "the pinned set is the live set, shared"
        );
        tabs.start(PROFILE, 5);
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

        let index = tabs.open_table(PROFILE, table("sales", "orders"));

        assert_eq!(index, 1);
        assert_eq!(tabs.active().title, "sales.orders");
        assert_eq!(
            tabs.active().editor.text,
            "SELECT TOP (1000) * FROM [shop].[sales].[orders];"
        );
        assert_eq!(
            tabs.active().table().cloned(),
            Some(table("sales", "orders"))
        );
    }

    // Opening a table again adding a second tab, or rebuilding its tab, throws away the filters
    // and the order the user had set on it.
    #[test]
    fn opening_a_browsed_table_again_focuses_its_tab_and_keeps_its_state() {
        let mut tabs = Tabs::new(Vec::new());
        let index = tabs.open_table(PROFILE, table("sales", "orders"));
        tabs.active().table_mut().expect("a table tab").filters =
            vec![Filter::on_value("naam", "nvarchar", Some("ada"), false)];
        tabs.active().order = Some((3, true, vec![1, 0]));
        tabs.add();

        let again = tabs.open_table(PROFILE, table("sales", "orders"));

        assert_eq!(again, index);
        assert_eq!(tabs.tabs.len(), 3, "no second tab for one table");
        let tab = tabs.active();
        assert_eq!(
            tab.table().expect("still a table tab").filters,
            [Filter::on_value("naam", "nvarchar", Some("ada"), false)]
        );
        assert_eq!(tab.order, Some((3, true, vec![1, 0])));
    }

    // Taking the tab the user was typing a query in for a table, or one tab per click on the same
    // table, either loses their work or fills the strip.
    #[test]
    fn a_table_opens_a_tab_of_its_own_and_never_takes_a_free_query_tab() {
        let mut tabs = Tabs::new(vec![saved("notes", "SELECT 1")]);

        let orders = tabs.open_table(PROFILE, table("sales", "orders"));
        let customers = tabs.open_table(PROFILE, table("sales", "customers"));

        assert_eq!((orders, customers), (1, 2));
        assert_eq!(tabs.tabs.len(), 3);
        assert_eq!(tabs.tabs[0].title, "notes");
        assert_eq!(tabs.tabs[0].table(), None);
        assert_eq!(tabs.tabs[0].editor.text, "SELECT 1");
        assert_eq!(tabs.tabs[2].title, "sales.customers");
    }

    // Reading a table by its name alone reuses the tab of another schema's or another database's
    // table of the same name, showing the user rows they did not click on.
    #[test]
    fn a_table_of_another_schema_or_database_opens_its_own_tab() {
        let mut tabs = Tabs::new(Vec::new());
        let orders = tabs.open_table(PROFILE, table("sales", "orders"));

        let hr = tabs.open_table(PROFILE, table("hr", "orders"));
        let other = tabs.open_table(PROFILE, TableQuery::new("other", "sales", "orders"));
        let again = tabs.open_table(PROFILE, table("sales", "orders"));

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

        let index = tabs.open_table(PROFILE, query);

        assert_eq!(index, 1);
        assert_eq!(tabs.tabs.len(), 2, "the free tab is left alone");
        assert_eq!(tabs.tabs[0].table(), None);
        assert_eq!(tabs.tabs[1].table(), Some(&table("sales", "orders")));
    }

    // One table tab for the whole app, or reuse by table name alone, shows one server's rows in the
    // tab of another server's table of the same name.
    #[test]
    fn the_same_table_on_two_connections_opens_two_tabs() {
        let mut tabs = Tabs::new(Vec::new());
        let on_first = tabs.open_table(PROFILE, table("sales", "orders"));

        let on_second = tabs.open_table(OTHER, table("sales", "orders"));
        let again = tabs.open_table(PROFILE, table("sales", "orders"));

        assert_ne!(on_first, on_second, "one tab per connection");
        assert_eq!(again, on_first, "the tab of this connection is reused");
        assert_eq!(tabs.tabs.len(), 3);
        assert_eq!(tabs.tabs[on_second].profile_id, Some(OTHER));
    }

    // An index tab is found again per connection, and its search is the first thousand documents:
    // sharing it across connections would show another cluster's index.
    #[test]
    fn open_index_reuses_the_index_tab_of_its_connection_only() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.open_index(PROFILE, "orders");
        let other_index = tabs.open_index(PROFILE, "customers");
        let again = tabs.open_index(PROFILE, "orders");
        let other_connection = tabs.open_index(OTHER, "orders");

        assert_eq!(first, again);
        assert_ne!(first, other_index);
        assert_ne!(first, other_connection);
        assert_eq!(tabs.tabs.len(), 4);
        assert_eq!(tabs.tabs[first].title, "orders");
        assert_eq!(tabs.tabs[first].profile_id, Some(PROFILE));
        let fresh = IndexQuery::new("orders");
        assert_eq!(tabs.tabs[first].index(), Some(&fresh));
        assert_eq!(
            tabs.tabs[first].editor.text,
            fresh
                .console(&BTreeMap::new())
                .expect("a plain search builds")
        );
        let selected = tabs.open_index(PROFILE, "customers");
        assert_eq!(tabs.open_index(PROFILE, "orders"), first);
        assert_ne!(selected, first);
        assert_eq!(tabs.active, first, "reuse selects the tab it found");
    }

    // Rebuilding the tab on reopen throws away the search the user refined.
    #[test]
    fn reopening_an_index_tab_keeps_its_search_filters_and_order() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.open_index(PROFILE, "orders");
        let query = tabs.active().index_mut().expect("an index tab");
        query.search = "paid".to_owned();
        query.order = Some(("total".to_owned(), true));
        let refined = query.clone();

        assert_eq!(tabs.open_index(PROFILE, "orders"), first);
        assert_eq!(tabs.tabs[first].index(), Some(&refined));
    }

    // An edited console text left bound to the query would be overwritten by the generated request
    // on the next apply.
    #[test]
    fn editing_the_console_text_of_an_index_tab_makes_it_a_free_console_tab() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_index(PROFILE, "orders");
        tabs.active().sync_table();
        assert!(
            tabs.active().index().is_some(),
            "untouched text stays bound"
        );

        tabs.active().editor.text.push_str("\n ");
        tabs.active().sync_table();
        assert_eq!(tabs.active().index(), None);
    }

    // A key tab reused across connections, or a new tab for every click on the same key, either
    // mixes two servers' keys into one tab or fills the strip.
    #[test]
    fn open_key_reuses_the_key_tab_of_its_connection_only() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.open_key(PROFILE, "cache:user:1", "hash");

        let again = tabs.open_key(PROFILE, "cache:user:1", "hash");
        let other_key = tabs.open_key(PROFILE, "cache:user:2", "hash");
        let other_connection = tabs.open_key(OTHER, "cache:user:1", "hash");

        assert_eq!(again, first);
        assert_ne!(other_key, first);
        assert_ne!(other_connection, first);
        assert_eq!(tabs.tabs.len(), 4);
        assert_eq!(tabs.tabs[again].profile_id, Some(PROFILE));
        assert_eq!(tabs.active().title, "cache:user:1");
        assert_eq!(tabs.active().key(), Some("cache:user:1"));
        assert_eq!(tabs.active().profile_id, Some(OTHER));
    }

    // a folder tab is its folder's tab: one per connection, and a second open puts it over with the
    // keys the tree lists now. Left on the first click's keys, the table keeps rows for keys the
    // folder no longer holds and misses the ones it gained.
    #[test]
    fn open_folder_reuses_its_tab_and_puts_it_over_with_the_keys_it_is_given() {
        let mut tabs = Tabs::new(Vec::new());
        let first = tabs.open_folder(
            PROFILE,
            "shop:customer:",
            vec!["shop:customer:1".to_owned()],
            1,
        );
        let other = tabs.open_folder(OTHER, "shop:customer:", Vec::new(), 0);

        let again = tabs.open_folder(
            PROFILE,
            "shop:customer:",
            vec!["shop:customer:1".to_owned(), "shop:customer:2".to_owned()],
            2,
        );

        assert_eq!(again, first, "the folder keeps its one tab");
        assert_ne!(other, first, "of its connection only");
        assert_eq!(
            tabs.tabs.len(),
            3,
            "one tab for each connection, and the tab it started with"
        );
        let folder = tabs.active().folder_tab().unwrap();
        assert_eq!(folder.keys.len(), 2, "the keys of the second open");
        assert_eq!(folder.total, 2, "and the count of it");
        assert_eq!(
            tabs.active().editor.text,
            "# 2 of 2 hashes of shop:customer",
            "and the line that says what was read"
        );
    }

    // `Load more` runs on top of the rows the tab shows; a run that starts the query over throws
    // away the page already read, and a run that clears the paging state leaves a cursor behind
    // that appends the old second page to the new first one.
    #[test]
    fn a_key_page_run_keeps_its_rows_and_its_cursor_and_a_fresh_run_neither() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_key(PROFILE, "cache:user:1", "hash");
        let index = tabs.active;
        let set = ResultSet::new(Vec::new());
        tabs.tabs[index].sets.push(Arc::new(set));
        let key = tabs.tabs[index].key_tab_mut().unwrap();
        key.shown = 1_000;
        key.total = Some(2_500);
        key.next = Some(KeyCursor::Scan(42));
        tabs.tabs[index].order = Some((0, false, vec![0]));

        assert!(tabs.continue_run(PROFILE, 2));
        assert_eq!(tabs.tabs[index].sets.len(), 1, "the page on screen stays");
        assert_eq!(
            tabs.tabs[index].key_tab().unwrap().next,
            Some(KeyCursor::Scan(42))
        );
        assert!(
            tabs.tabs[index].order.is_none(),
            "a page run drops an order over the rows it no longer covers"
        );

        assert!(tabs.start(PROFILE, 3));
        assert!(
            tabs.tabs[index].sets.is_empty(),
            "a fresh run starts a new result"
        );
        let key = tabs.tabs[index].key_tab().unwrap();
        assert_eq!(key.next, None);
        assert_eq!(key.shown, 0, "a fresh read counts its entries from none");
        assert_eq!(key.total, None, "a fresh read knows nothing of the key yet");
    }

    // A table tab that survived its SQL being edited by hand re-runs the generated query over what
    // the user typed, and its filters overwrite their edit on the next Apply.
    #[test]
    fn editing_the_sql_of_a_table_tab_makes_it_a_free_query_tab() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_table(PROFILE, table("sales", "orders"));
        let sql = tabs.active().editor.text.clone();

        tabs.active().sync_table();
        assert!(
            tabs.active().table().is_some(),
            "untouched SQL stays a table tab"
        );

        tabs.active().editor.set_text("SELECT 1".into());
        tabs.active().editor.set_text(sql.clone());
        tabs.active().sync_table();
        assert!(
            tabs.active().table().is_some(),
            "SQL back as generated stays a table tab"
        );

        // one character off the generated SQL, a space at the end, is still a hand edit
        tabs.active().editor.set_text(format!("{sql} "));
        tabs.active().sync_table();
        assert_eq!(tabs.active().table(), None);
    }

    // A filter chip the user has not finished typing makes the query unbuildable: comparing the
    // editor against a SQL that does not exist drops the table the tab is still about.
    #[test]
    fn a_table_whose_sql_cannot_be_built_keeps_its_tab() {
        let mut tabs = Tabs::new(Vec::new());
        tabs.open_table(PROFILE, table("sales", "orders"));
        tabs.active().table_mut().expect("a table tab").filters =
            vec![Filter::on_value("qty", "int", Some("veel"), false)];
        tabs.active().editor.set_text("SELECT 1".into());

        tabs.active().sync_table();

        assert!(tabs.active().table().is_some());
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

        tabs.start(PROFILE, 4);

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

    /// One frame of the strip in `ctx` with `events` as its input, over the saved connections of
    /// these tests: the text it drew.
    fn strip(tabs: &mut Tabs, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
        let saved = profiles();
        strip_on(tabs, ctx, events, &saved, 0)
    }

    /// One frame of the strip in `ctx` with `events` as its input, over `saved` connections at
    /// `revision`: the text it drew.
    fn strip_on(
        tabs: &mut Tabs,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        saved: &[Profile],
        revision: u64,
    ) -> Vec<String> {
        let output = run_on(tabs, ctx, events, saved, revision);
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

    /// One frame of the strip in a 800 × 100 window, over the saved connections of these tests.
    fn run(tabs: &mut Tabs, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
        let saved = profiles();
        run_on(tabs, ctx, events, &saved, 0)
    }

    /// One frame of the strip in a 800 × 100 window over `saved` connections, read back `revision`
    /// times.
    fn run_on(
        tabs: &mut Tabs,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        saved: &[Profile],
        revision: u64,
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 100.0),
            )),
            focused: true,
            events,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            tabs.show_bar(
                ui,
                Owners {
                    profiles: saved,
                    revision,
                },
            )
        })
    }

    /// The saved connections the bar of these tests draws its rows from: `PROFILE` sits in folder
    /// `A` on Production, `OTHER` in `A` on Test, `THIRD` in `B` on Test, `DEV_B` in `B` on
    /// Development, `FOLDERLESS` on no folder and Test, `REDIS` in `A` on Test as a Redis server.
    /// Every one carries the same pill colour, so a dot shows what a profile carries rather than
    /// what its environment colours.
    fn profiles() -> Vec<Profile> {
        [
            (PROFILE, "A", Environment::Production, Kind::Mssql),
            (OTHER, "A", Environment::Test, Kind::Mssql),
            (THIRD, "B", Environment::Test, Kind::Mssql),
            (FOLDERLESS, "", Environment::Test, Kind::Mssql),
            (REDIS, "A", Environment::Test, Kind::Redis),
            (DEV_B, "B", Environment::Dev, Kind::Mssql),
        ]
        .into_iter()
        .map(|(id, folder, environment, kind)| Profile {
            id: Some(id),
            folder: folder.to_owned(),
            name: "shop".to_owned(),
            environment,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "example.test".to_owned(),
                ..ConnConfig::default()
            },
            kind,
            color: Some([0xe3, 0xb3, 0x41]),
        })
        .collect()
    }

    /// The text an idle strip draws over `saved` connections at `revision`, from the second frame.
    fn drawn_from(tabs: &mut Tabs, saved: &[Profile], revision: u64) -> Vec<String> {
        let ctx = egui::Context::default();
        strip_on(tabs, &ctx, Vec::new(), saved, revision);
        strip_on(tabs, &ctx, Vec::new(), saved, revision)
    }

    /// The text an idle strip draws, from the second frame: egui lays a widget out in the frame
    /// after the one that added it.
    fn drawn(tabs: &mut Tabs) -> Vec<String> {
        let ctx = egui::Context::default();
        drawn_in(tabs, &ctx)
    }

    /// The text an idle strip draws in `ctx`, from the second frame.
    fn drawn_in(tabs: &mut Tabs, ctx: &egui::Context) -> Vec<String> {
        strip(tabs, ctx, Vec::new());
        strip(tabs, ctx, Vec::new())
    }

    /// The colour of every dot the strip draws, from the second frame: egui lays a widget out in the
    /// frame after the one that added it.
    fn dots(tabs: &mut Tabs, ctx: &egui::Context) -> Vec<egui::Color32> {
        strip(tabs, ctx, Vec::new());
        let output = run(tabs, ctx, Vec::new());
        let dots = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Circle(dot) => Some(dot.fill),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        dots
    }

    /// The centre of the drawn `wanted`, to click on it.
    fn center_of(tabs: &mut Tabs, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
        let output = run(tabs, ctx, Vec::new());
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

    /// A press and a release at `pos`.
    fn click(pos: egui::Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::default(),
        };
        vec![button(true), button(false)]
    }

    /// A press and a release at `pos`, twice over: egui counts a double click on two clicks in a
    /// row at one place.
    fn double_click(pos: egui::Pos2) -> Vec<egui::Event> {
        let mut events = click(pos);
        events.append(&mut click(pos));
        events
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

    /// Whether `text` holds `wanted` on its own.
    fn has(text: &[String], wanted: &str) -> bool {
        text.iter().any(|drawn| drawn == wanted)
    }

    /// Where `text` holds `wanted` on its own, failing the test when it does not.
    fn at(text: &[String], wanted: &str) -> usize {
        text.iter()
            .position(|drawn| drawn == wanted)
            .unwrap_or_else(|| panic!("{wanted} is drawn: {text:?}"))
    }

    /// Clicks the drawn `wanted` and draws the frame that follows it.
    fn click_text(tabs: &mut Tabs, ctx: &egui::Context, wanted: &str) {
        let at = center_of(tabs, ctx, wanted);
        strip(tabs, ctx, click(at));
        strip(tabs, ctx, Vec::new());
    }

    /// The rect the bar draws filled with the whole colour of `environment`: the band under the
    /// rows. Pills carry the same colour, but only as a tint.
    fn band_rect(
        tabs: &mut Tabs,
        ctx: &egui::Context,
        environment: Environment,
    ) -> Option<egui::Rect> {
        let color = environment_color(environment);
        strip(tabs, ctx, Vec::new());
        let output = run(tabs, ctx, Vec::new());
        let band = output
            .shapes
            .iter()
            .find(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => rect.fill == color,
                _ => false,
            })
            .map(|clipped| clipped.shape.visual_bounding_rect());
        output.drop_without_applying_deltas();
        band
    }

    /// The rects the bar draws as environment pills: `theme::pill` strokes them in the whole colour
    /// of the environment it names.
    fn pills(tabs: &mut Tabs, ctx: &egui::Context) -> usize {
        strip(tabs, ctx, Vec::new());
        let output = run(tabs, ctx, Vec::new());
        let pills = output
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => Environment::ALL
                    .iter()
                    .any(|environment| rect.stroke.color == environment_color(*environment)),
                _ => false,
            })
            .count();
        output.drop_without_applying_deltas();
        pills
    }

    /// Whether the drawn `wanted` sits on the background of a chosen label.
    fn chosen(tabs: &mut Tabs, ctx: &egui::Context, wanted: &str) -> bool {
        strip(tabs, ctx, Vec::new());
        let output = run(tabs, ctx, Vec::new());
        let mark = egui::Style::default().visuals.selection.bg_fill;
        let answer = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(galley) if galley.galley.text() == wanted => {
                    Some(clipped.shape.visual_bounding_rect().center())
                }
                _ => None,
            })
            .any(|text| {
                output.shapes.iter().any(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) => rect.fill == mark && rect.rect.contains(text),
                    _ => false,
                })
            });
        output.drop_without_applying_deltas();
        answer
    }

    // A flat strip of every open tab, or rows offering a folder or environment no tab sits in,
    // hides the tab the user is after and promises groups with nothing behind them.
    #[test]
    fn the_rows_list_the_folders_and_environments_of_the_shown_tab_and_only_its_tabs() {
        let mut tabs = Tabs::new(vec![
            saved_on("prod-orders", PROFILE),
            saved_on("tst-orders", OTHER),
            saved_on("b-orders", THIRD),
            saved_on("b-dev", DEV_B),
            saved("loose", ""),
        ]);

        let text = drawn(&mut tabs);

        assert_eq!(tabs.active().title, "prod-orders");
        for wanted in ["A", "B", "No connection", "tst", "prod", "prod-orders"] {
            assert!(has(&text, wanted), "{wanted} is a row: {text:?}");
        }
        for unwanted in ["tst-orders", "b-orders", "b-dev", "loose", "dev"] {
            assert!(
                !has(&text, unwanted),
                "only the shown group's tabs and the shown folder's environments: {text:?}"
            );
        }
        assert!(
            at(&text, "A") < at(&text, "B"),
            "folders as the tree lists them: {text:?}"
        );
        assert!(
            at(&text, "B") < at(&text, "No connection"),
            "a tab of no connection comes last: {text:?}"
        );
        assert!(
            at(&text, "tst") < at(&text, "prod"),
            "environments as the profile form lists them: {text:?}"
        );

        let ctx = egui::Context::default();
        click_text(&mut tabs, &ctx, "B");
        let text = drawn_in(&mut tabs, &ctx);
        assert!(
            has(&text, "dev"),
            "folder B has a Development tab: {text:?}"
        );
        assert!(
            !has(&text, "prod"),
            "folder B has no Production tab: {text:?}"
        );
    }

    // A folder clicked back landing on its first tab again, or on a tab of another folder, throws
    // the user out of the work they left there.
    #[test]
    fn clicking_a_folder_shows_the_tab_last_shown_there_and_else_its_first() {
        let mut tabs = Tabs::new(vec![
            saved_on("a-prod", PROFILE),
            saved_on("a-tst", OTHER),
            saved_on("b-one", THIRD),
            saved_on("b-two", THIRD),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "B");
        assert_eq!(tabs.active().title, "b-one", "never shown: its first tab");

        click_text(&mut tabs, &ctx, "b-two");
        click_text(&mut tabs, &ctx, "A");
        assert_eq!(tabs.active().title, "a-prod");

        click_text(&mut tabs, &ctx, "B");
        assert_eq!(tabs.active().title, "b-two", "the tab left in folder B");

        // the tab left in A sits on another environment than the one A was opened on
        click_text(&mut tabs, &ctx, "A");
        click_text(&mut tabs, &ctx, "tst");
        assert_eq!(tabs.active().title, "a-tst");
        click_text(&mut tabs, &ctx, "B");
        click_text(&mut tabs, &ctx, "A");
        assert_eq!(
            tabs.active().title,
            "a-tst",
            "the tab left in A, whichever environment it runs on"
        );
    }

    // A group whose remembered tab was closed must come back to a tab that is still open: a stale
    // id leaves the click doing nothing, or reaches for a tab the user closed.
    #[test]
    fn clicking_a_group_after_its_remembered_tab_closed_shows_its_first_open_tab() {
        let mut tabs = Tabs::new(vec![
            saved_on("a-one", OTHER),
            saved_on("a-two", OTHER),
            saved_on("b-one", THIRD),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "a-two");
        tabs.close(1);
        assert_eq!(tabs.active().title, "b-one");

        click_text(&mut tabs, &ctx, "A");
        assert_eq!(
            tabs.active().title,
            "a-one",
            "the closed tab is not remembered"
        );

        click_text(&mut tabs, &ctx, "B");
        click_text(&mut tabs, &ctx, "A");
        assert_eq!(tabs.active().title, "a-one", "still its first tab");
    }

    // An environment pill that shows no tab, or shows the first tab of that environment again,
    // costs the user the tab they were working in every time they look at another environment.
    #[test]
    fn clicking_an_environment_pill_shows_the_tab_last_shown_there() {
        let mut tabs = Tabs::new(vec![
            saved_on("prod-orders", PROFILE),
            saved_on("tst-one", OTHER),
            saved_on("tst-two", OTHER),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "tst");
        assert_eq!(tabs.active().title, "tst-one", "never shown: its first tab");

        click_text(&mut tabs, &ctx, "tst-two");
        click_text(&mut tabs, &ctx, "prod");
        assert_eq!(tabs.active().title, "prod-orders");

        click_text(&mut tabs, &ctx, "tst");
        assert_eq!(tabs.active().title, "tst-two", "the tab left on Test");
    }

    // A strip without the kind glyph, or one glyph for every kind, leaves a Redis tab and a SQL
    // Server tab to tell apart by their titles alone.
    #[test]
    fn every_tab_starts_with_the_glyph_of_its_profiles_kind() {
        let mut tabs = Tabs::new(vec![saved_on("cache", REDIS), saved_on("orders", OTHER)]);

        let text = drawn(&mut tabs);

        assert!(
            at(&text, icons::STACK) < at(&text, "cache"),
            "the glyph leads its tab: {text:?}"
        );
        assert!(
            at(&text, "cache") < at(&text, icons::FILE_SQL),
            "the next tab carries its own glyph: {text:?}"
        );
        assert!(
            at(&text, icons::FILE_SQL) < at(&text, "orders"),
            "the glyph leads its tab: {text:?}"
        );
    }

    // A profile with no folder grouped under an empty name, or left out of the rows, leaves its
    // tabs no row to reach them from.
    #[test]
    fn a_tab_of_a_profile_without_a_folder_groups_under_no_folder() {
        let mut tabs = Tabs::new(vec![saved_on("orders", FOLDERLESS), saved("loose", "")]);

        let text = drawn(&mut tabs);

        assert!(has(&text, NO_FOLDER), "{text:?}");
        assert!(has(&text, "orders"), "{text:?}");
        assert!(
            !has(&text, "loose"),
            "a tab of no connection is another group: {text:?}"
        );
    }

    // A pill that stays for an environment whose last tab was closed offers a group with no tab
    // behind it, and a bar that keeps showing the closed tab's group shows a tab that is gone.
    #[test]
    fn closing_the_last_tab_of_an_environment_drops_its_pill() {
        let mut tabs = Tabs::new(vec![
            saved_on("prod-orders", PROFILE),
            saved_on("tst-orders", OTHER),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "tst");
        assert_eq!(tabs.active().title, "tst-orders");

        click_text(&mut tabs, &ctx, icons::X);

        assert_eq!(
            tabs.active().title,
            "prod-orders",
            "close shows the tab beside it"
        );
        let text = drawn(&mut tabs);
        assert!(!has(&text, "tst"), "Test has no tab left: {text:?}");
        assert!(has(&text, "prod"), "Production stays: {text:?}");
    }

    // A folder label left when its last tab closes offers a group with no tab behind it, and a bar
    // that stays on the closed tab's group shows a tab that is gone.
    #[test]
    fn closing_the_last_tab_of_a_folder_drops_its_label() {
        let mut tabs = Tabs::new(vec![
            saved_on("prod-orders", PROFILE),
            saved_on("b-orders", THIRD),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "B");
        assert_eq!(tabs.active().title, "b-orders");
        assert!(has(&drawn_in(&mut tabs, &ctx), "B"), "B is listed");

        click_text(&mut tabs, &ctx, icons::X);

        assert_eq!(
            tabs.active().title,
            "prod-orders",
            "close shows the tab beside it"
        );
        let text = drawn_in(&mut tabs, &ctx);
        assert!(!has(&text, "B"), "B has no tab left: {text:?}");
        assert!(has(&text, "A"), "A stays: {text:?}");
        assert!(has(&text, "prod-orders"), "its tab is shown: {text:?}");
    }

    // Tabs bound to no connection are a group of their own: without their own row they mix into the
    // folder of the tab they were opened next to, and the folders of the other tabs have to stay
    // listed to get back to them.
    #[test]
    fn tabs_of_no_connection_are_a_group_of_their_own() {
        let mut tabs = Tabs::new(vec![
            saved_on("orders", PROFILE),
            saved_on("cache", REDIS),
            saved("loose", ""),
        ]);
        let ctx = egui::Context::default();

        click_text(&mut tabs, &ctx, "tst");
        assert_eq!(tabs.active().title, "cache", "the tab left on A/Test");
        assert_eq!(pills(&mut tabs, &ctx), 2, "A has Test and Production");

        click_text(&mut tabs, &ctx, "No connection");

        assert_eq!(tabs.active().title, "loose");
        let text = drawn_in(&mut tabs, &ctx);
        assert!(has(&text, "loose"), "its own tab: {text:?}");
        for unwanted in ["orders", "cache"] {
            assert!(!has(&text, unwanted), "not the tabs of A: {text:?}");
        }
        assert!(has(&text, "A"), "A stays reachable: {text:?}");
        assert!(chosen(&mut tabs, &ctx, "No connection"), "the shown group");
        assert!(
            !chosen(&mut tabs, &ctx, "A"),
            "a folder with no tab shown is not chosen"
        );
        assert_eq!(pills(&mut tabs, &ctx), 0, "no environment to choose from");

        click_text(&mut tabs, &ctx, "A");
        assert_eq!(tabs.active().title, "cache", "back to the tab left in A");
    }

    // A connection deleted under an open tab leaves that tab bound to an id the app has no saved
    // connection for: without a row of its own the tab is unreachable, and it must not land in the
    // folder of the tab it was opened next to.
    #[test]
    fn a_tab_bound_to_a_connection_the_app_no_longer_has_is_a_tab_of_no_connection() {
        let mut tabs = Tabs::new(vec![saved_on("orders", PROFILE), saved_on("gone", GONE)]);
        let ctx = egui::Context::default();

        let text = drawn(&mut tabs);
        assert!(
            has(&text, "No connection"),
            "a tab of a connection that is gone is still a group: {text:?}"
        );

        click_text(&mut tabs, &ctx, "No connection");

        assert_eq!(tabs.active().title, "gone", "its tab is reachable");
    }

    // A bar that keeps the rows it already drew lists the folder a connection left, and not the one
    // it moved to, for as long as the open tabs stay as they are.
    #[test]
    fn the_bar_lists_the_folders_of_the_connections_it_is_shown() {
        let mut tabs = Tabs::new(vec![saved_on("orders", PROFILE)]);
        assert!(has(&drawn(&mut tabs), "A"), "A as the store lists it");

        let mut moved = profiles();
        moved[0].folder = "C".to_owned();
        let text = drawn_from(&mut tabs, &moved, 1);

        assert!(has(&text, "C"), "the folder it is in now: {text:?}");
        assert!(!has(&text, "A"), "not the folder it left: {text:?}");
    }

    // A tab bound to another connection, or a tab opened onto another group, changes which folders
    // hold a tab: rows kept from the frame before leave the new folder, or `No connection`, with no
    // way to reach the tab behind them.
    #[test]
    fn the_bar_lists_the_folders_of_the_tabs_it_holds() {
        let mut tabs = Tabs::new(vec![saved_on("orders", PROFILE)]);
        let ctx = egui::Context::default();
        assert!(!has(&drawn_in(&mut tabs, &ctx), "B"), "no tab sits in B");

        tabs.active().profile_id = Some(THIRD);
        let text = drawn_in(&mut tabs, &ctx);
        assert!(has(&text, "B"), "the folder its tab is in now: {text:?}");
        assert!(!has(&text, "A"), "not the folder its tab left: {text:?}");

        tabs.add_for(None);
        let text = drawn_in(&mut tabs, &ctx);
        assert!(
            has(&text, "No connection"),
            "a tab of no connection: {text:?}"
        );
    }

    // A saved connection the app picked up without a revision of its own: a bar that only watches
    // the revision keeps the rows of the shorter list and leaves the tab of that connection under
    // `No connection`.
    #[test]
    fn the_bar_notices_the_connections_the_saved_list_gained() {
        let mut tabs = Tabs::new(vec![saved_on("b-orders", THIRD)]);
        let fewer: Vec<Profile> = profiles()
            .into_iter()
            .filter(|profile| profile.id != Some(THIRD))
            .collect();

        let text = drawn_from(&mut tabs, &fewer, 0);
        assert!(
            has(&text, "No connection"),
            "the app has no connection {THIRD}: {text:?}"
        );

        let text = drawn_from(&mut tabs, &profiles(), 0);
        assert!(has(&text, "B"), "the connection it has now: {text:?}");
        assert!(
            !has(&text, "No connection"),
            "no tab of no connection left: {text:?}"
        );
    }

    // Several tabs in one folder are one row, and the rows come in the order the connection tree
    // lists the folders: a row per tab, or rows in tab order, buries the folders the user is after.
    #[test]
    fn one_folder_is_one_row_in_the_order_the_tree_lists_them() {
        let mut tabs = Tabs::new(vec![
            saved_on("b-orders", THIRD),
            saved_on("a-tst", OTHER),
            saved_on("no-folder", FOLDERLESS),
            saved_on("a-prod", PROFILE),
        ]);

        let text = drawn(&mut tabs);

        for folder in ["A", "B"] {
            assert_eq!(
                text.iter().filter(|drawn| *drawn == folder).count(),
                1,
                "one row for {folder}: {text:?}"
            );
        }
        assert!(
            at(&text, NO_FOLDER) < at(&text, "A") && at(&text, "A") < at(&text, "B"),
            "folders as the tree lists them: {text:?}"
        );
    }

    // A frame that changes nothing may not build the lookups again: built per frame, the bar is back
    // to walking the saved connections for every tab, which is what this card set out to stop.
    #[test]
    fn an_idle_frame_builds_the_bars_lookups_once() {
        let mut tabs = Tabs::new(vec![saved_on("orders", PROFILE), saved_on("cache", REDIS)]);
        let ctx = egui::Context::default();
        strip(&mut tabs, &ctx, Vec::new());
        assert_eq!(
            tabs.bar.builds, 1,
            "the frame that starts the bar builds them"
        );

        strip(&mut tabs, &ctx, Vec::new());
        strip(&mut tabs, &ctx, Vec::new());

        assert_eq!(tabs.bar.builds, 1, "two idle frames build them again");

        tabs.add_for(None);
        strip(&mut tabs, &ctx, Vec::new());

        assert_eq!(tabs.bar.builds, 2, "a tab opened builds them once more");
    }

    // A bar that colours nothing, or a band naming the environment of another tab, lets the user
    // run a query on a live server believing it is a test one.
    #[test]
    fn the_band_under_the_bar_names_the_environment_of_the_shown_tab() {
        let mut tabs = Tabs::new(vec![saved_on("orders", PROFILE), saved("loose", "")]);
        let ctx = egui::Context::default();

        let text = drawn_in(&mut tabs, &ctx);
        assert!(
            has(&text, "PRODUCTION · shop"),
            "the band names the environment and the profile: {text:?}"
        );
        assert!(
            band_rect(&mut tabs, &ctx, Environment::Production).is_some(),
            "a band in the production colour"
        );

        tabs.select(1);
        let text = drawn_in(&mut tabs, &ctx);
        assert!(
            !text.iter().any(|drawn| drawn.contains('·')),
            "a tab of no connection has no band: {text:?}"
        );
        assert!(band_rect(&mut tabs, &ctx, Environment::Production).is_none());
    }

    // A strip without the dot gives no way to see which connection a tab runs on, and a tab bound
    // to no connection painted in a profile's colour claims a connection it does not have.
    #[test]
    fn a_tab_carries_its_profiles_colour_and_a_tab_without_one_stays_weak() {
        let mut tabs = Tabs::new(vec![
            SavedTab {
                title: "orders".into(),
                sql: String::new(),
                profile_id: Some(PROFILE),
            },
            SavedTab {
                title: "loose".into(),
                sql: String::new(),
                profile_id: None,
            },
        ]);
        let ctx = egui::Context::default();

        let bound = dots(&mut tabs, &ctx);
        tabs.select(1);
        let loose = dots(&mut tabs, &ctx);

        assert_eq!(
            bound,
            [egui::Color32::from_rgb(0xe3, 0xb3, 0x41)],
            "{bound:?}"
        );
        assert_eq!(
            loose,
            [egui::Style::default().visuals.weak_text_color()],
            "{loose:?}"
        );
    }
}
