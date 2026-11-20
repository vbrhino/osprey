//! The object tree: databases, schemas, objects and columns, loaded on first expand.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use crate::db::catalog::{DbObject, Item, Node, ObjectKind, quote_ident};
use crate::db::protocol::{Command, Event};
use crate::sql::script_as::ScriptAs;
use crate::store::favorites::{SchemaMark, TableRef};
use crate::store::recents::RecentObject;
use crate::store::settings::TreeView;
use crate::ui::history::DAY_MS;
use crate::ui::icons;
use crate::ui::theme::{self, Tone};
use crate::ui::tree::TreeCtx;
use egui::collapsing_header::CollapsingState;

/// The kinds a schema holds, in the order the tree lists them, with the label its chip carries.
const KINDS: [(ObjectKind, &str); 4] = [
    (ObjectKind::Table, "Tables"),
    (ObjectKind::View, "Views"),
    (ObjectKind::Procedure, "Procs"),
    (ObjectKind::Function, "Fn"),
];

/// How many kinds the tree lists: the width of a chip row and of the per-kind ranges of a schema.
pub const KIND_COUNT: usize = KINDS.len();

/// Which kinds a chip row lists, one flag per kind at the position of [`kind_index`].
pub type KindChips = [bool; KIND_COUNT];

/// The kinds the grouped view lights until the user touches its chips: tables and views.
pub const GROUPED_KINDS: KindChips = [true, true, false, false];

/// The kinds a schema's own row lights until the user touches it: tables.
pub const FILTERED_KINDS: KindChips = [true, false, false, false];

/// Shown where an answer is on its way.
const LOADING: &str = "loading…";

/// Header of the branch holding the starred tables of a database.
const FAVORITES: &str = "Favorites";

/// Header of the branch holding the tables and views the user opened last in a database.
const RECENT: &str = "Recent";

/// Header of the branch holding the schemas of a database the user left unmarked.
const OTHER_SCHEMAS: &str = "Other schemas";

/// Header of the branch holding the hidden schemas of a database.
const HIDDEN_SCHEMAS: &str = "Hidden";

/// Air between the parts of a tree label: its star, its kind glyph, its name.
const MARK_GAP: f32 = 4.0;

/// How long a revealed row is lit: long enough to find it in a list of a thousand, short enough to
/// leave the tree on its own afterwards.
const LIT_MS: i64 = 2_000;

/// How often the tree is asked to draw while a row is lit: twenty steps over its light, which is
/// what makes the light a fade instead of a flash.
const LIT_STEP_MS: u64 = 100;

/// Context menu entry that opens a fresh query tab on what the row names.
const NEW_QUERY: &str = "New query";

/// Context menu entry that stars a table.
const FAVORITE: &str = "Favorite";

/// Context menu entry that marks a schema favourite.
const FAVORITE_SCHEMA: &str = "Favorite schema";

/// Context menu entry that marks a schema hidden.
const HIDE_SCHEMA: &str = "Hide schema";

/// Context menu entry that puts a hidden schema back where it was.
const UNHIDE_SCHEMA: &str = "Unhide schema";

/// Context menu entry that un-stars a table.
const UNSTAR: &str = "Remove favorite";

/// Context menu entry that asks for the source of an object.
const SCRIPT_DEFINITION: &str = "Script definition";

/// Context menu entry that holds the script templates of an object.
const SCRIPT_AS: &str = "Script as";

/// The scripts a table or view offers.
const TABLE_SCRIPTS: [ScriptAs; 5] = [
    ScriptAs::Create,
    ScriptAs::Select,
    ScriptAs::Insert,
    ScriptAs::Update,
    ScriptAs::Delete,
];

/// Context menu entry that turns confirm-before-write of a database on or off.
const CONFIRM_WRITES: &str = "Confirm writes";

/// Context menu entry that holds the two ways the app draws its object trees.
const VIEW_OPTIONS: &str = "View options";

/// What the app should do because of what the user did in the tree.
pub enum ExplorerAction {
    /// Send this command to the DB thread.
    Send(Command),
    /// Put this SQL in the editor.
    InsertSql(String),
    /// Open a fresh query tab on this connection, in `database`, prefilled for `table`.
    NewQuery {
        /// Database the tab should run in, as the tree names it.
        database: String,
        /// Schema the row names, None for a database row.
        schema: Option<String>,
        /// Table to prefill the tab for, None for a database or schema row.
        table: Option<String>,
    },
    /// Show the rows of a table or view.
    OpenTable {
        /// Database the table lives in, as the tree names it.
        database: String,
        /// Schema the table lives in.
        schema: String,
        /// The table whose rows to show.
        name: String,
    },
    /// Star or un-star `table` in `database`.
    ToggleFavorite {
        /// Database the table lives in, as the tree names it.
        database: String,
        /// The table whose star changes.
        table: TableRef,
    },
    /// Mark `schema` in `database` favourite or hidden, or remove its mark.
    SetSchemaMark {
        /// Database the schema lives in, as the tree names it.
        database: String,
        /// The schema whose mark changes.
        schema: String,
        /// The mark to put on it; None removes it.
        mark: Option<SchemaMark>,
    },
    /// Ask for the source of an object, to put in the editor.
    ScriptDefinition {
        /// Database the object lives in, as the tree names it.
        database: String,
        /// Schema the object lives in.
        schema: String,
        /// The object whose source to show.
        name: String,
    },
    /// Ask for a template of an object, to open in a new tab.
    ScriptAs {
        /// Database the object lives in, as the tree names it.
        database: String,
        /// Schema the object lives in.
        schema: String,
        /// The object to script.
        name: String,
        /// Which script to generate.
        kind: ScriptAs,
    },
    /// Confirm writes to `database` before they run, or stop confirming them.
    SetConfirmWrites {
        /// Database the setting belongs to, as the tree names it.
        database: String,
        /// Whether writes to it are confirmed first.
        on: bool,
    },
    /// Draw every object tree in the app in `view`.
    SetTreeView(TreeView),
}

/// What this explorer knows of one node.
#[derive(Debug, PartialEq)]
enum Loaded {
    /// Asked for under this request id, answer not seen yet.
    Loading(u64),
    /// Its children, as the server listed them.
    Ready(Vec<Item>),
    /// Every object of one database, from the one query that lists them, with what the tree derives
    /// from it.
    Contents(Box<Contents>),
    /// Listing them failed, and the node is open showing that; toggling its header or clicking the
    /// message asks again.
    Failed(String),
}

/// Everything one database's contents answer gives the tree: its objects, the schemas and kinds
/// derived from them, and the objects the filter keeps. All of it is computed once, when the answer
/// arrives or the filter changes, never per frame.
#[derive(Debug, PartialEq)]
struct Contents {
    /// The database this is the list of, as the server names it.
    database: String,
    /// Every object of the database, sorted by schema, then kind, then name.
    objects: Vec<DbObject>,
    /// Its schemas, in that order, with where their objects sit in `objects`.
    schemas: Vec<Schema>,
    /// The filter text `hits` was made for; empty keeps every object and caches no index.
    filter: String,
    /// The indices in `objects` that `filter` keeps, in ascending order.
    hits: Vec<u32>,
    /// How many objects the database holds of each kind, at the position of [`kind_index`].
    counts: KindCounts,
    /// How many objects of each kind `filter` keeps; the counts of `counts` while it is empty.
    hit_counts: KindCounts,
}

/// How many objects a database holds of each kind: one count per kind, at the position of
/// [`kind_index`].
type KindCounts = [u32; KIND_COUNT];

/// One schema of a database, as the contents list holds it.
#[derive(Debug, PartialEq)]
struct Schema {
    /// Schema as the server names it.
    name: String,
    /// Where its objects sit in the contents list.
    range: Range<u32>,
    /// Where the objects of each kind sit in the contents list, at the position of [`kind_index`].
    kinds: [Range<u32>; KIND_COUNT],
    /// How many of its objects the filter keeps.
    hits: u32,
}

impl Contents {
    /// The list of one contents answer as the tree keeps it: sorted by schema, kind and name, with
    /// its schemas and their kinds derived in that same pass.
    fn new(database: &str, mut objects: Vec<DbObject>) -> Self {
        objects.sort_by(|one, other| {
            (&one.schema, one.kind, &one.name).cmp(&(&other.schema, other.kind, &other.name))
        });

        let mut schemas: Vec<Schema> = Vec::new();
        for (index, object) in objects.iter().enumerate() {
            let index = index as u32;
            if schemas.last().is_none_or(|last| last.name != object.schema) {
                schemas.push(Schema {
                    name: object.schema.clone(),
                    range: index..index,
                    kinds: std::array::from_fn(|_| index..index),
                    hits: 0,
                });
            }
            if let Some(schema) = schemas.last_mut() {
                let kind = kind_index(object.kind);
                if schema.kinds[kind].is_empty() {
                    schema.kinds[kind].start = index;
                }
                schema.kinds[kind].end = index + 1;
                schema.range.end = index + 1;
            }
        }

        let mut counts: KindCounts = [0; KIND_COUNT];
        for object in &objects {
            counts[kind_index(object.kind)] += 1;
        }

        Self {
            database: database.to_owned(),
            objects,
            schemas,
            filter: String::new(),
            hits: Vec::new(),
            counts,
            hit_counts: counts,
        }
    }

    /// Caches the indices of the objects `filter` keeps, and the hits per schema, only when the
    /// filter text changed: a frame that only scrolls or clicks reuses what is there.
    fn keep(&mut self, filter: &str) {
        if self.filter == filter {
            return;
        }
        self.filter = filter.to_owned();
        self.hits.clear();
        if !filter.is_empty() {
            for (index, object) in self.objects.iter().enumerate() {
                if kept(object, filter) {
                    self.hits.push(index as u32);
                }
            }
        }
        let hits = &self.hits;
        for schema in self.schemas.iter_mut() {
            schema.hits = hit_window(hits, &schema.range).len() as u32;
        }
        let mut counts: KindCounts = [0; KIND_COUNT];
        for hit in hits {
            counts[kind_index(self.objects[*hit as usize].kind)] += 1;
        }
        self.hit_counts = counts;
    }

    /// How many objects of each kind this frame counts: what the filter keeps while it is on, the
    /// whole database otherwise.
    fn shown_counts(&self) -> KindCounts {
        if self.filter.is_empty() {
            self.counts
        } else {
            self.hit_counts
        }
    }
}

/// Which objects of one schema a frame draws: one window per kind the chips light, in ascending
/// order, every object of the kind or only the ones the filter keeps. One value, so drawing the
/// list never re-decides which of the two it is, and a list of mixed kinds costs no allocation.
enum Rows {
    /// Every object of each lit kind, at its range in the contents list.
    All([Range<usize>; KIND_COUNT]),
    /// The objects the filter keeps: a window into [`Contents::hits`] per lit kind.
    Hits([Range<usize>; KIND_COUNT]),
}

impl Rows {
    /// The windows this frame draws, in ascending order of the contents list.
    fn ranges(&self) -> &[Range<usize>; KIND_COUNT] {
        match self {
            Rows::All(ranges) | Rows::Hits(ranges) => ranges,
        }
    }

    /// How many objects this draws.
    fn len(&self) -> usize {
        self.ranges().iter().map(Range::len).sum()
    }

    /// A schema that holds nothing of a lit kind, or nothing the filter keeps of one.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Where the `row`-th object of this list sits in the contents list: the windows are in
    /// ascending order, so the row is looked up in them in turn.
    fn index_of(&self, contents: &Contents, row: usize) -> usize {
        let mut row = row;
        let found = self.ranges().iter().find_map(|range| {
            if row >= range.len() {
                row -= range.len();
                return None;
            }
            Some(range.start + row)
        });
        // `show_rows` only draws a row inside the list, so one of the windows always holds it.
        let at = found.unwrap_or(0);
        match self {
            Rows::All(_) => at,
            Rows::Hits(_) => contents.hits[at] as usize,
        }
    }
}

/// One schema's list as a frame draws it, as far as revealing one of its rows matters: which
/// objects it holds, in which schema of which database, and how tall its rows are.
struct SchemaList<'a> {
    /// Database the list belongs to, as the tree names it.
    database: &'a str,
    /// Schema the list belongs to.
    schema: &'a str,
    /// Every object of the database, in the order its contents answer holds them.
    contents: &'a Contents,
    /// The windows of that list this frame draws.
    rows: &'a Rows,
    /// How many lines each drawn row takes; `None` stands for one line per row.
    spans: Option<&'a [usize]>,
    /// The height of one row of the list.
    height: f32,
}

/// One header row a frame laid out: the label of its row, where the frame laid it out, and whether
/// it is the header of a database or of a schema under one.
struct StickyHeader {
    label: egui::WidgetText,
    rect: egui::Rect,
    database: bool,
}

impl StickyHeader {
    /// The header as a level of a [`StickyPath`].
    fn level(&self) -> StickyLevel {
        StickyLevel {
            label: self.label.clone(),
            rect: self.rect,
        }
    }

    /// The database header this header sits in: the database header laid out above it and nearest
    /// to it. A header response only comes back once its children are drawn, so the tree records a
    /// database after its schemas, not before them.
    fn enclosing<'a>(&self, headers: &'a [StickyHeader]) -> Option<&'a StickyHeader> {
        if self.database {
            return None;
        }
        headers
            .iter()
            .filter(|outer| outer.database && outer.rect.max.y <= self.rect.min.y)
            .max_by(|a, b| a.rect.max.y.total_cmp(&b.rect.max.y))
    }
}

/// One level of a pinned path: the label of the header row it stands for, and where the tree laid
/// that row out.
#[derive(Clone)]
pub struct StickyLevel {
    /// The label of the header row, its glyph in the colour of its kind.
    pub label: egui::WidgetText,
    /// Where the header row was laid out, in the coordinates of the panel it is drawn in.
    pub rect: egui::Rect,
}

/// The path of one header row a frame laid out, from the database down to that row: what the panel
/// pins at its top while the row itself has scrolled out of view.
pub struct StickyPath {
    /// The levels of the path, outermost first: the database, then the schema.
    pub levels: Vec<StickyLevel>,
}

impl StickyPath {
    /// Where the frame laid out the deepest header of the path.
    pub fn rect(&self) -> egui::Rect {
        self.levels
            .last()
            .map_or(egui::Rect::NOTHING, |level| level.rect)
    }
}

/// The object tree: the objects of a database from one query per database, its columns and the
/// rest loaded on first expand, all kept until [`Explorer::reset`].
pub struct Explorer {
    loaded: HashMap<Node, Loaded>,
    /// The tables and views whose columns are open. Only their arrow opens and closes them, so the
    /// arrow is where this is kept; a window needs them to count an open row at the height its
    /// columns take.
    open: HashSet<Node>,
    next_id: u64,
    filter: String,
    /// Which kinds each schema's own chip row lights, by database and schema; a schema not in it
    /// lights [`FILTERED_KINDS`]. Kept for the session, never written to the store.
    schema_kinds: HashMap<(String, String), KindChips>,
    /// The header rows laid out by the frame being drawn, in the order the frame laid them out.
    /// Emptied by [`Explorer::show`] and paired into paths by [`Explorer::take_sticky_paths`].
    headers: Vec<StickyHeader>,
    /// The object the app asked this tree to show, until its light has faded.
    reveal: Option<Reveal>,
}

/// One object the app asked a tree to show: the branches down to it are opened, its row scrolled
/// into view once, and it is lit while [`LIT_MS`] passes since the frame that found it.
struct Reveal {
    /// Database the object lives in, as the tree names it.
    database: String,
    /// Schema the object lives in.
    schema: String,
    /// The kind whose chip has to be lit for the row to be listed at all.
    kind: ObjectKind,
    /// The object to show.
    name: String,
    /// The part of its name the text that found it hits, drawn on the background that marks a hit.
    matched: Option<Range<usize>>,
    /// The row was found and the tree asked to scroll to it; it is not asked again, so the user can
    /// scroll away from it.
    scrolled: bool,
    /// The moment of the frame that found the row, in unix milliseconds: the light fades from here.
    lit_from: Option<i64>,
}

impl Reveal {
    /// Is `object` the row this reveal is about, in the schema it names?
    fn is_row(&self, database: &str, schema: &str, object: &DbObject) -> bool {
        self.database == database
            && self.schema == schema
            && self.kind == object.kind
            && self.name == object.name
    }

    /// Is this the schema the reveal sits in?
    fn is_schema(&self, database: &str, schema: &str) -> bool {
        self.database == database && self.schema == schema
    }
}

/// What one frame of the tree reads from the app, and where the actions it sets off collect.
struct Frame<'a> {
    /// Database queries run in, drawn bold.
    current_db: Option<&'a str>,
    /// Starred tables by database, cached by the app.
    favorites: &'a BTreeMap<String, Vec<TableRef>>,
    /// Tables and views opened last by database, newest first, cached by the app.
    recents: &'a BTreeMap<String, Vec<RecentObject>>,
    /// The moment this frame is drawn, in unix milliseconds: what a recent row counts its age from.
    now_ms: i64,
    /// Marked schemas by database, cached by the app; an unmarked schema is drawn among the rest.
    schema_marks: &'a BTreeMap<String, BTreeMap<String, SchemaMark>>,
    /// Confirm-before-write by database, cached by the app; an absent database is off.
    confirm_writes: &'a BTreeMap<String, bool>,
    /// Which of the two views the app draws every object tree in.
    view: TreeView,
    /// Whether a table row says how many rows its table holds.
    row_counts: bool,
    /// Whether the objects opened last get a `Recent` branch of their own.
    recent: bool,
    /// Which kinds the grouped view's chip row lights; one choice for the whole app.
    kinds: &'a mut KindChips,
    /// What the app should do, filled in while the tree is drawn.
    actions: &'a mut Vec<ExplorerAction>,
}

impl Explorer {
    /// A tree with nothing loaded yet.
    pub fn new() -> Self {
        Self {
            loaded: HashMap::new(),
            open: HashSet::new(),
            next_id: 0,
            filter: String::new(),
            schema_kinds: HashMap::new(),
            headers: Vec::new(),
            reveal: None,
        }
    }

    /// The header paths laid out since this was last taken: one per header row the tree laid out,
    /// each holding the levels from a database down to that row. A tree that draws no frame has no
    /// headers to give.
    pub fn take_sticky_paths(&mut self) -> Vec<StickyPath> {
        let headers = std::mem::take(&mut self.headers);
        headers
            .iter()
            .map(|header| StickyPath {
                levels: header
                    .enclosing(&headers)
                    .map(StickyHeader::level)
                    .into_iter()
                    .chain([header.level()])
                    .collect(),
            })
            .collect()
    }

    /// The `Explore` for `node` when it is neither loaded nor on its way; a node that failed is
    /// asked for again, which is how collapsing and expanding it retries.
    pub fn request(&mut self, node: Node) -> Option<Command> {
        if let Some(Loaded::Loading(_) | Loaded::Ready(_) | Loaded::Contents(_)) =
            self.loaded.get(&node)
        {
            return None;
        }
        let request_id = self.next_id;
        self.next_id += 1;
        self.loaded
            .insert(node.clone(), Loaded::Loading(request_id));
        Some(Command::Explore { request_id, node })
    }

    /// The databases the tree has listed, in the order the server gave them.
    pub fn databases(&self) -> Vec<String> {
        match self.loaded.get(&Node::Databases) {
            Some(Loaded::Ready(items)) => items.iter().map(|item| item.name.clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// Forgets every node and every pending request: the tree starts over with a new connection.
    pub fn reset(&mut self) {
        self.loaded.clear();
        self.open.clear();
        self.reveal = None;
    }

    /// Shows `name` of `kind` in `schema` of `database` in this tree: the frames after the ask open
    /// the branches down to it, light the kind its row needs, scroll its row into view and light it
    /// for [`LIT_MS`]. A row the tree cannot list — a filter it misses, a database it cannot list —
    /// leaves the branches open and the light unlit. `matched` is the part of the name the text that
    /// found the object hits, drawn on the background that marks a hit; `None` lights the row
    /// without marking a span.
    pub fn reveal(
        &mut self,
        database: &str,
        schema: &str,
        kind: ObjectKind,
        name: &str,
        matched: Option<Range<usize>>,
    ) {
        self.reveal = Some(Reveal {
            database: database.to_owned(),
            schema: schema.to_owned(),
            kind,
            name: name.to_owned(),
            matched,
            scrolled: false,
            lit_from: None,
        });
    }

    /// Stops showing a row: the tree drops the ask to open a branch, scroll to a row and light one.
    pub fn clear_reveal(&mut self) {
        self.reveal = None;
    }

    /// Rows of `[schema].[name]` of `database`, as the tree already lists them: the count the slow
    /// query guard asks with, so a table whose row was opened in the tree is not counted again. None
    /// when that database was never listed, holds no such row, or the server withheld the count.
    pub fn object_rows(&self, database: &str, schema: &str, name: &str) -> Option<u64> {
        match self.loaded.get(&Node::Contents {
            database: database.to_owned(),
        })? {
            Loaded::Contents(contents) => contents
                .objects
                .iter()
                .find(|object| object.schema == schema && object.name == name)
                .and_then(|object| object.rows),
            _ => None,
        }
    }

    /// The objects of every database this tree has listed, the database `current` queries run in
    /// first and the rest in the order the server listed them: what speed search ranks its hits
    /// over. A database the user never expanded holds nothing to rank.
    pub fn loaded_objects(&self, current: Option<&str>) -> Vec<(&str, &[DbObject])> {
        let listed = self.databases();
        let mut order: Vec<&String> = Vec::with_capacity(listed.len());
        if let Some(at) = listed
            .iter()
            .position(|name| Some(name.as_str()) == current)
        {
            order.push(&listed[at]);
        }
        order.extend(listed.iter().filter(|name| Some(name.as_str()) != current));
        order
            .into_iter()
            .filter_map(|database| {
                match self.loaded.get(&Node::Contents {
                    database: database.clone(),
                }) {
                    Some(Loaded::Contents(contents)) => {
                        Some((contents.database.as_str(), contents.objects.as_slice()))
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// Stores the answer of an `Explored`, a `Contents` or an `ExploreFailed` this explorer awaits;
    /// false, and nothing stored, when its request id is not the one pending for that node.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::Explored {
                request_id,
                node,
                items,
            } => self.store(*request_id, node, || Loaded::Ready(items.clone())),
            Event::Contents {
                request_id,
                database,
                objects,
            } => {
                let node = Node::Contents {
                    database: database.clone(),
                };
                self.store(*request_id, &node, || {
                    Loaded::Contents(Box::new(Contents::new(database, objects.clone())))
                })
            }
            Event::ExploreFailed {
                request_id,
                node,
                message,
            } => self.store(*request_id, node, || Loaded::Failed(message.clone())),
            _ => false,
        }
    }

    /// The filter box and the tree; returns everything the user set off in this frame. Objects
    /// whose name misses the filter are left out; the path to them stays.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &mut TreeCtx<'_>) -> Vec<ExplorerAction> {
        let mut actions = Vec::new();
        // Every frame lays its own headers out: last frame's rects are somewhere else by now.
        self.headers.clear();
        let mut frame = Frame {
            current_db: ctx.current_db,
            favorites: ctx.favorites,
            recents: ctx.recents,
            now_ms: ctx.now_ms,
            schema_marks: ctx.schema_marks,
            confirm_writes: ctx.confirm_writes,
            view: ctx.view,
            row_counts: ctx.row_counts,
            recent: ctx.recent,
            kinds: &mut *ctx.kinds,
            actions: &mut actions,
        };

        let filter_box = ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("filter objects")
                .desired_width(f32::INFINITY),
        );
        // the hint is asked for only under the pointer: egui keeps state per frame for every tooltip
        // it is told about, and a tree per open connection would pay for it
        if filter_box.hovered() {
            filter_box.on_hover_text("type to find");
        }
        // Every list is filtered before anything is drawn from it, so the chips that count a
        // database and the rows they count agree in the frame the text changed.
        for entry in self.loaded.values_mut() {
            if let Loaded::Contents(contents) = entry {
                contents.keep(&self.filter);
            }
        }
        self.show_root(ui, &mut frame);
        self.fade_reveal(ui, frame.now_ms);

        actions
    }

    /// Stores `loaded` under `node`, and only when `request_id` is the one pending for it; the
    /// answer is only built once that is known, so a stale one is not copied around.
    fn store(&mut self, request_id: u64, node: &Node, loaded: impl FnOnce() -> Loaded) -> bool {
        let awaited = matches!(
            self.loaded.get(node),
            Some(Loaded::Loading(pending)) if *pending == request_id
        );
        if awaited {
            self.loaded.insert(node.clone(), loaded());
        }
        awaited
    }

    /// The retry of a node that failed: asking marks it loading again, so one failure costs one
    /// query however often its header is toggled.
    fn retry(&mut self, node: &Node) -> Option<Command> {
        if !matches!(self.loaded.get(node), Some(Loaded::Failed(_))) {
            return None;
        }
        self.request(node.clone())
    }

    /// Ends the reveal of a row whose light has faded, and asks for the frame that fades it next,
    /// so the light dims instead of stopping at its first step. The frames it asks for are also what
    /// lets the scroll it asked for land: egui draws a scroll target two frames after it is set.
    fn fade_reveal(&mut self, ui: &egui::Ui, now_ms: i64) {
        let Some(left) = self
            .reveal
            .as_ref()
            .and_then(|wish| wish.lit_from)
            .map(|lit_from| LIT_MS - (now_ms - lit_from).max(0))
        else {
            return;
        };
        if left <= 0 {
            self.reveal = None;
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(LIT_STEP_MS));
        }
    }

    /// The part of `object`'s name to carry on a background: the span of the text that revealed the
    /// row, else the part the filter box's text hits.
    fn matched_of(&self, database: &str, schema: &str, object: &DbObject) -> Option<Range<usize>> {
        self.reveal
            .as_ref()
            .filter(|wish| wish.is_row(database, schema, object))
            .and_then(|wish| wish.matched.clone())
            .or_else(|| find_ignore_case(&object.name, &self.filter))
    }

    /// Does the reveal still have to reach the header of the group `schemas` holds? Once its row is
    /// found the group is the user's again.
    fn reveals_group(&self, database: &str, schemas: &[&Schema]) -> bool {
        self.reveal.as_ref().is_some_and(|wish| {
            !wish.scrolled
                && wish.database == database
                && schemas.iter().any(|schema| schema.name == wish.schema)
        })
    }

    /// Spends a reveal whose row the answer cannot hold: the schema is not in what `node` listed, is
    /// hidden by the tree's filter, or failed to list. Without this the tree holds a branch open for a
    /// wish that can never land, and the user cannot close it.
    fn spend_reveal_of(&mut self, node: &Node) {
        let Some(wish) = self.reveal.as_ref() else {
            return;
        };
        if wish.scrolled
            || !matches!(node, Node::Contents { database } if database == &wish.database)
        {
            return;
        }
        let filtering = !self.filter.is_empty();
        let hopeless = match self.loaded.get(node) {
            Some(Loaded::Contents(contents)) => contents
                .schemas
                .iter()
                .find(|schema| schema.name == wish.schema)
                .is_none_or(|schema| filtering && schema.hits == 0),
            Some(Loaded::Failed(_)) => true,
            _ => false,
        };
        if hopeless {
            self.reveal = None;
        }
    }

    /// Lights the chip that lists the revealed kind under this schema, in whichever chip row the
    /// view lights kinds: once per database in the grouped view, once per schema in the filtered.
    fn light_revealed_kind(&mut self, database: &str, schema: &str, frame: &mut Frame<'_>) {
        let Some(at) = self.reveal.as_ref().map(|wish| kind_index(wish.kind)) else {
            return;
        };
        match frame.view {
            TreeView::Grouped => frame.kinds[at] = true,
            TreeView::Filtered => {
                let key = (database.to_owned(), schema.to_owned());
                let mut lit = self
                    .schema_kinds
                    .get(&key)
                    .copied()
                    .unwrap_or(FILTERED_KINDS);
                lit[at] = true;
                self.schema_kinds.insert(key, lit);
            }
        }
    }

    /// The reveal of one schema's list: the row asked for is scrolled into view once, from the
    /// fixed height of the rows above it, and starts fading in the frame that found it. A list that
    /// holds no such row spends the wish: there is nothing left for it to show.
    fn reveal_row(&mut self, ui: &mut egui::Ui, list: &SchemaList<'_>, now_ms: i64) {
        let at = match self.reveal.as_ref() {
            Some(wish) if !wish.scrolled && wish.is_schema(list.database, list.schema) => {
                (0..list.rows.len()).find(|row| {
                    wish.is_row(
                        list.database,
                        list.schema,
                        &list.contents.objects[list.rows.index_of(list.contents, *row)],
                    )
                })
            }
            _ => return,
        };
        let Some(at) = at else {
            self.reveal = None;
            return;
        };
        let above: f32 = (0..at)
            .map(|row| list.spans.map_or(1, |spans| spans[row]) as f32)
            .sum::<f32>()
            * list.height;
        let left = ui.cursor().min;
        let rect = egui::Rect::from_min_size(
            egui::pos2(left.x, left.y + above),
            egui::vec2(ui.available_width(), list.height),
        );
        if !ui.clip_rect().intersects(rect) {
            // the jump is not a glide: rows hundreds of lines away are reached, not walked past.
            ui.scroll_to_rect_animation(
                rect,
                Some(egui::Align::Center),
                egui::style::ScrollAnimation::none(),
            );
        }
        if let Some(wish) = self.reveal.as_mut() {
            wish.scrolled = true;
            wish.lit_from = Some(now_ms);
        }
    }

    /// How lit a revealed row is in the frame drawn at `now_ms`: full in the frame that found it,
    /// gone once [`LIT_MS`] passed. `None` while no row is being lit.
    fn lit_of(&self, now_ms: i64) -> Option<f32> {
        let lit_from = self.reveal.as_ref()?.lit_from?;
        let age = (now_ms - lit_from).max(0) as f32;
        (age < LIT_MS as f32).then(|| 1.0 - age / LIT_MS as f32)
    }

    /// The root of the tree: the databases of the connected server, the first level under the
    /// profile, open from the first frame.
    fn show_root(&mut self, ui: &mut egui::Ui, frame: &mut Frame<'_>) {
        self.show_children(ui, &Node::Databases, frame);
    }

    /// Asks for `node` when this frame opened it, then draws its children.
    ///
    /// A node that failed is not asked from here: that would query again every frame its header
    /// stays open. [`Explorer::retry_toggled`] handles the retry on the toggle, and clicking the
    /// message handles it for a node without a header of its own, such as the databases.
    ///
    /// The entry leaves the map while its children are drawn, so a row can open a node of its own;
    /// it goes back before this returns.
    fn show_children(&mut self, ui: &mut egui::Ui, node: &Node, frame: &mut Frame<'_>) {
        if !self.loaded.contains_key(node)
            && let Some(command) = self.request(node.clone())
        {
            frame.actions.push(ExplorerAction::Send(command));
        }

        let entry = self.loaded.remove(node);
        let mut clicked = false;
        match &entry {
            Some(Loaded::Loading(_)) => {
                ui.weak(LOADING);
            }
            Some(Loaded::Failed(message)) => {
                let color = ui.visuals().error_fg_color;
                clicked = theme::clickable(
                    ui.add(
                        egui::Label::new(egui::WidgetText::from(message).color(color))
                            .selectable(false)
                            .sense(egui::Sense::click()),
                    ),
                )
                .clicked();
            }
            Some(Loaded::Ready(items)) => self.show_children_rows(ui, node, items, frame),
            Some(Loaded::Contents(contents)) => {
                self.show_schemas(ui, &contents.database, contents, frame)
            }
            None => {}
        }
        if let Some(entry) = entry {
            self.loaded.insert(node.clone(), entry);
        }
        if clicked && let Some(command) = self.retry(node) {
            frame.actions.push(ExplorerAction::Send(command));
        }
    }

    /// The children of `node` as the tree draws them. A list that can hold thousands of rows —
    /// the objects of a schema, the columns of a table — is laid out a viewport at a time.
    fn show_children_rows(
        &mut self,
        ui: &mut egui::Ui,
        node: &Node,
        items: &[Item],
        frame: &mut Frame<'_>,
    ) {
        match node {
            Node::Databases => {
                for database in items {
                    self.show_database(ui, database, frame);
                }
            }
            Node::Columns { .. } => {
                show_rows(ui, branch_row_height(ui), items.len(), None, |ui, row| {
                    let column = &items[row];
                    ui.horizontal(|ui| {
                        ui.label(&column.name);
                        if !column.detail.is_empty() {
                            ui.weak(&column.detail);
                        }
                    });
                });
            }
            // The tree no longer asks these: the schemas, the kinds and the objects of a database
            // come from its one contents answer, drawn by [`Explorer::show_schemas`].
            Node::Schemas { .. } | Node::Objects { .. } | Node::Contents { .. } => {}
        }
    }

    /// One database: in the grouped view its kind chips above everything else, the tables it opened
    /// last and its starred tables above its schemas, bold when queries run in it, and a context menu
    /// that starts a query in it, switches the connection to it or picks the view.
    fn show_database(&mut self, ui: &mut egui::Ui, database: &Item, frame: &mut Frame<'_>) {
        let name = database.name.as_str();
        let current = Some(name) == frame.current_db;
        let display = match database.detail.as_str() {
            "" | "ONLINE" => Cow::Borrowed(name),
            state => Cow::Owned(format!("{name} ({state})")),
        };
        let label = labelled(
            ui,
            icons::DATABASE,
            Tone::Keyword,
            &display,
            false,
            if current { Name::Strong } else { Name::Plain },
        );

        let starred = frame.favorites.get(name);
        // the `Recent` branch is the user's to switch off
        let recent = frame.recent.then_some(frame.recents.get(name)).flatten();
        let contents = Node::Contents {
            database: database.name.clone(),
        };
        self.spend_reveal_of(&contents);
        // the reveal holds the branch open until its row is found; after that the user owns it again
        let forced = self
            .reveal
            .as_ref()
            .is_some_and(|wish| wish.database == name && !wish.scrolled);
        let response = egui::CollapsingHeader::new(label.clone())
            .id_salt(("contents", name))
            .open(forced.then_some(true))
            .show(ui, |ui| {
                if frame.view == TreeView::Grouped {
                    let counts = self.kind_counts(name);
                    kind_chips(ui, counts, frame);
                }
                if let Some(recent) = recent {
                    self.show_recent(ui, name, recent, frame);
                }
                if let Some(starred) = starred {
                    self.show_starred(ui, name, starred, frame);
                }
                self.show_children(ui, &contents, frame);
            });
        let header = theme::clickable(response.header_response);

        header.context_menu(|ui| {
            if ui.button(NEW_QUERY).clicked() {
                frame.actions.push(new_query(name, None, None));
                ui.close();
            }
            if ui.button("Use database").clicked() {
                let use_database = Command::UseDatabase(database.name.clone());
                frame.actions.push(ExplorerAction::Send(use_database));
                ui.close();
            }
            let mut on = *frame.confirm_writes.get(name).unwrap_or(&false);
            if ui.checkbox(&mut on, CONFIRM_WRITES).clicked() {
                let setting = ExplorerAction::SetConfirmWrites {
                    database: database.name.clone(),
                    on,
                };
                frame.actions.push(setting);
                ui.close();
            }
            view_menu(ui, frame);
        });
        self.retry_toggled(header.changed(), &contents, frame);
        self.headers.push(StickyHeader {
            label,
            rect: header.rect,
            database: true,
        });
    }

    /// The starred tables of a database, above its schemas.
    fn show_starred(
        &self,
        ui: &mut egui::Ui,
        database: &str,
        starred: &[TableRef],
        frame: &mut Frame<'_>,
    ) {
        let starred = egui::CollapsingHeader::new(format!("{} {FAVORITES}", icons::STAR))
            .id_salt(("favorites", database))
            .show(ui, |ui| {
                let (rows, kept) = self.picked(starred, |table| table.name.as_str());
                show_rows(ui, tree_row_height(ui), rows, None, |ui, row| {
                    let table = row_at(starred, &kept, row);
                    show_row(
                        ui,
                        database,
                        &table.schema,
                        &table.name,
                        true,
                        &self.filter,
                        frame,
                    );
                });
            });
        theme::clickable(starred.header_response);
    }

    /// The tables and views of a database the user opened last, above its starred tables: newest
    /// first, each with how long ago it was opened at the right of its row.
    fn show_recent(
        &self,
        ui: &mut egui::Ui,
        database: &str,
        recent: &[RecentObject],
        frame: &mut Frame<'_>,
    ) {
        let recent =
            egui::CollapsingHeader::new(format!("{} {RECENT}", icons::CLOCK_COUNTER_CLOCKWISE))
                .id_salt(("recent", database))
                .show(ui, |ui| {
                    let (rows, kept) = self.picked(recent, |object| object.name.as_str());
                    show_rows(ui, tree_row_height(ui), rows, None, |ui, row| {
                        let object = row_at(recent, &kept, row);
                        show_recent_row(ui, database, object, &self.filter, frame);
                    });
                });
        theme::clickable(recent.header_response);
    }

    /// The schemas of a database, in the order the user works in them: favourites first with their
    /// star, the unmarked ones plain when there is no favourite and under a collapsed
    /// `Other schemas (n)` when there is one, and the hidden ones under a collapsed `Hidden (n)`.
    /// The contents list is sorted by schema name, so every group keeps that order. While the
    /// filter is on, a schema without a hit is not drawn at all.
    fn show_schemas(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        contents: &Contents,
        frame: &mut Frame<'_>,
    ) {
        let filtering = !self.filter.is_empty();
        let mut favorite: Vec<&Schema> = Vec::new();
        let mut other: Vec<&Schema> = Vec::new();
        let mut hidden: Vec<&Schema> = Vec::new();
        for schema in &contents.schemas {
            if filtering && schema.hits == 0 {
                continue;
            }
            match schema_mark(frame.schema_marks, database, &schema.name) {
                Some(SchemaMark::Favorite) => favorite.push(schema),
                Some(SchemaMark::Hidden) => hidden.push(schema),
                None => other.push(schema),
            }
        }

        for schema in &favorite {
            self.show_schema(
                ui,
                database,
                schema,
                Some(SchemaMark::Favorite),
                contents,
                frame,
            );
        }
        if favorite.is_empty() {
            for schema in &other {
                self.show_schema(ui, database, schema, None, contents, frame);
            }
        } else if !other.is_empty() {
            let forced = self.reveals_group(database, &other);
            let group = egui::CollapsingHeader::new(format!("{OTHER_SCHEMAS} ({})", other.len()))
                .id_salt(("other", database))
                .default_open(false)
                .open(forced.then_some(true))
                .show(ui, |ui| {
                    for schema in &other {
                        self.show_schema(ui, database, schema, None, contents, frame);
                    }
                });
            theme::clickable(group.header_response);
        }
        if !hidden.is_empty() {
            let forced = self.reveals_group(database, &hidden);
            let group = egui::CollapsingHeader::new(format!("{HIDDEN_SCHEMAS} ({})", hidden.len()))
                .id_salt(("hidden", database))
                .default_open(false)
                .open(forced.then_some(true))
                .show(ui, |ui| {
                    for schema in &hidden {
                        self.show_schema(
                            ui,
                            database,
                            schema,
                            Some(SchemaMark::Hidden),
                            contents,
                            frame,
                        );
                    }
                });
            theme::clickable(group.header_response);
        }
    }

    /// One schema: its row and, open, one flat list of the kinds its chips light. In the filtered
    /// view the row carries those chips; in the grouped view the kinds come from the chips above the
    /// database. The row's menu marks the schema favourite or hidden, and picks the view. While the
    /// filter is on the schema is drawn open, with the number of objects the filter keeps beside its
    /// name, and without touching the open state the user left it in: clearing the filter brings the
    /// tree back as it was.
    fn show_schema(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &Schema,
        mark: Option<SchemaMark>,
        contents: &Contents,
        frame: &mut Frame<'_>,
    ) {
        let id = ui.make_persistent_id(("schema", database, schema.name.as_str()));
        if self
            .reveal
            .as_ref()
            .is_some_and(|wish| !wish.scrolled && wish.is_schema(database, &schema.name))
        {
            // the same salt in the same ui as the header of this row derives its id from
            open_branch(ui, id);
            self.light_revealed_kind(database, &schema.name, frame);
        }
        let label = self.schema_label(ui, schema, mark);
        let pinned = label.clone();
        let chips = frame.view == TreeView::Filtered;

        if !self.filter.is_empty() {
            let row = ui
                .horizontal(|ui| self.show_schema_row(ui, database, schema, contents, label, chips))
                .inner;
            row.context_menu(|ui| schema_menu(ui, database, &schema.name, mark, frame));
            ui.indent(id, |ui| {
                self.show_schema_objects(ui, database, schema, contents, frame)
            });
            self.headers.push(StickyHeader {
                label: pinned,
                rect: row.rect,
                database: false,
            });
            return;
        }

        let mut clicked = false;
        let mut header =
            CollapsingState::load_with_default_open(ui.ctx(), id, false).show_header(ui, |ui| {
                let row = self.show_schema_row(ui, database, schema, contents, label, chips);
                clicked = row.clicked();
            });
        if clicked {
            header.toggle();
        }
        let (arrow, row, _body) =
            header.body(|ui| self.show_schema_objects(ui, database, schema, contents, frame));
        theme::clickable(arrow);
        row.response
            .container_context_menu(|ui| schema_menu(ui, database, &schema.name, mark, frame));
        self.headers.push(StickyHeader {
            label: pinned,
            rect: row.response.rect,
            database: false,
        });
    }

    /// The label of a schema row: its name, the number of objects the filter keeps beside it, and
    /// its mark.
    fn schema_label(
        &self,
        ui: &egui::Ui,
        schema: &Schema,
        mark: Option<SchemaMark>,
    ) -> egui::WidgetText {
        let name = if self.filter.is_empty() {
            Cow::Borrowed(schema.name.as_str())
        } else {
            Cow::Owned(format!("{} ({})", schema.name, schema.hits))
        };
        labelled(
            ui,
            icons::FOLDER_SIMPLE,
            Tone::Variable,
            &name,
            mark == Some(SchemaMark::Favorite),
            if mark == Some(SchemaMark::Hidden) {
                Name::Weak
            } else {
                Name::Plain
            },
        )
    }

    /// The content of a schema row: its label and, in the filtered view, the chips of the kinds this
    /// schema holds, right-aligned on the row. The name takes the room its chips leave, so a narrow
    /// panel cuts the name before it cuts a kind.
    fn show_schema_row(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &Schema,
        contents: &Contents,
        label: egui::WidgetText,
        chips: bool,
    ) -> egui::Response {
        if !chips {
            return theme::clickable(
                ui.add(
                    egui::Label::new(label)
                        .selectable(false)
                        .sense(egui::Sense::click()),
                ),
            );
        }

        let left = ui.cursor().min.x;
        let shown = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            self.show_schema_chips(ui, database, schema, contents)
        });
        let room = (shown.response.rect.left() - MARK_GAP - left).max(0.0);
        let height = ui.text_style_height(&egui::TextStyle::Body);
        let center = shown.response.rect.center().y;
        theme::clickable(
            ui.put(
                egui::Rect::from_min_size(
                    egui::pos2(left, center - height / 2.0),
                    egui::vec2(room, height),
                ),
                egui::Label::new(label)
                    .truncate()
                    .selectable(false)
                    .sense(egui::Sense::click()),
            ),
        )
    }

    /// The chips of one schema row, right to left so they read `Tables · Views · Procs · Fn`: one
    /// per kind the schema holds, its glyph and how many of it this frame counts, weak where the
    /// filter keeps none of it. A kind the schema holds none of is not drawn at all; the lit kinds
    /// are what the schema lists.
    fn show_schema_chips(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &Schema,
        contents: &Contents,
    ) {
        let key = (database.to_owned(), schema.name.clone());
        let mut lit = self
            .schema_kinds
            .get(&key)
            .copied()
            .unwrap_or(FILTERED_KINDS);
        for at in (0..KIND_COUNT).rev() {
            let held = &schema.kinds[at];
            if held.is_empty() {
                continue;
            }
            let kept = if contents.filter.is_empty() {
                held.len()
            } else {
                hit_window(&contents.hits, held).len()
            };
            let (kind, _) = KINDS[at];
            if ui
                .selectable_label(lit[at], chip(ui, kind, None, kept as u32))
                .clicked()
            {
                lit[at] = !lit[at];
                self.schema_kinds.insert(key.clone(), lit);
            }
        }
    }

    /// The objects this frame lists under one schema: one flat list, virtualised, of the kinds its
    /// chips light, in the order the contents answer holds them; every row the height of a branch.
    fn show_schema_objects(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &Schema,
        contents: &Contents,
        frame: &mut Frame<'_>,
    ) {
        let rows = self.schema_rows(schema, contents, frame);
        let spans = self.spans(database, &schema.name, contents, &rows);
        let height = branch_row_height(ui);
        self.reveal_row(
            ui,
            &SchemaList {
                database,
                schema: &schema.name,
                contents,
                rows: &rows,
                spans: spans.as_deref(),
                height,
            },
            frame.now_ms,
        );
        if rows.is_empty() {
            return;
        }
        let lit = self.lit_of(frame.now_ms);
        // which slot of the window the list draws a row in: the arrow of a table row is named by
        // that, never by the table, so a scroll reuses the ids instead of leaving one per table
        let mut slot = 0_usize;
        show_rows(ui, height, rows.len(), spans.as_deref(), |ui, row| {
            let at = slot;
            slot += 1;
            let object = &contents.objects[rows.index_of(contents, row)];
            let top = ui.cursor().min.y;
            if let Some(lit) = lit
                && self
                    .reveal
                    .as_ref()
                    .is_some_and(|wish| wish.is_row(database, &schema.name, object))
            {
                let band = egui::Rect::from_min_size(
                    egui::pos2(ui.cursor().min.x, top),
                    egui::vec2(ui.available_width(), height),
                );
                lit_row(ui, band, lit);
            }
            self.show_object(ui, database, &schema.name, object, at, frame);
        });
    }

    /// The windows of the contents list the list under one schema draws: one per kind its chips
    /// light, the whole kind or only the objects of it the filter keeps. The grouped view lights
    /// kinds once per database, the filtered view once per schema.
    fn schema_rows(&self, schema: &Schema, contents: &Contents, frame: &Frame<'_>) -> Rows {
        let lit = match frame.view {
            TreeView::Grouped => *frame.kinds,
            TreeView::Filtered => self
                .schema_kinds
                .get(&(contents.database.clone(), schema.name.clone()))
                .copied()
                .unwrap_or(FILTERED_KINDS),
        };
        if contents.filter.is_empty() {
            Rows::All(std::array::from_fn(|at| {
                if lit[at] {
                    (schema.kinds[at].start as usize)..(schema.kinds[at].end as usize)
                } else {
                    0..0
                }
            }))
        } else {
            Rows::Hits(std::array::from_fn(|at| {
                if lit[at] {
                    hit_window(&contents.hits, &schema.kinds[at])
                } else {
                    0..0
                }
            }))
        }
    }

    /// How many objects of each kind this frame counts in `database`, read from its contents answer;
    /// zeros while that answer has not arrived.
    fn kind_counts(&self, database: &str) -> KindCounts {
        match self.loaded.get(&Node::Contents {
            database: database.to_owned(),
        }) {
            Some(Loaded::Contents(contents)) => contents.shown_counts(),
            _ => [0; KIND_COUNT],
        }
    }

    /// One object: a table or view has an arrow into its columns and a name that opens its rows, and
    /// carries its row count at the right of the row; a procedure or function is a leaf.
    fn show_object(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &str,
        object: &DbObject,
        slot: usize,
        frame: &mut Frame<'_>,
    ) {
        let kind = object.kind;
        let name = object.name.as_str();
        match kind {
            ObjectKind::Table | ObjectKind::View => {
                let starred = is_favorite(frame.favorites, database, schema, name);
                let columns = columns_node(database, schema, name);
                // which table is open is the tree's own `open` set, so the state behind the arrow
                // is named by the slot the row is drawn in and not by the table: egui keeps a
                // rect for every focus-interested id it has ever seen, and a schema of thousands
                // of tables scrolls past every one of them.
                let id = ui.make_persistent_id(("columns", slot));
                let wants = self.open.contains(&columns);
                let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
                if state.is_open() != wants {
                    // the slot came from another table: the state in it, and the tween running on
                    // it, are that table's. This row starts where the tree says it is, and its
                    // body does not spend a tenth of a second showing the columns before it.
                    state.set_open(wants);
                    ui.ctx().animate_bool_with_time(id, wants, 0.0);
                }
                let branch = state.show_header(ui, |ui| {
                    let label = theme::clickable(
                        ui.add(
                            egui::Label::new(object_label(
                                ui,
                                kind,
                                name,
                                starred,
                                self.matched_of(database, schema, object),
                            ))
                            .selectable(false)
                            .sense(egui::Sense::click()),
                        ),
                    );
                    // the count is the rows of the table itself; a view has no rows of its
                    // own to count, whatever the metadata brought back for it.
                    if frame.row_counts
                        && kind == ObjectKind::Table
                        && let Some(rows) = object.rows
                    {
                        show_row_count(ui, rows);
                    }
                    label
                });
                let open = branch.is_open();
                let (arrow, header, _body) =
                    branch.body(|ui| self.show_children(ui, &columns, frame));
                let arrow = theme::clickable(arrow);
                if arrow.clicked() {
                    // the state behind the arrow answers, not the body: while a table tweens, its
                    // body is drawn on the way in and on the way out, and reading that back would
                    // answer with the wrong end of the tween.
                    if open {
                        self.open.insert(columns.clone());
                    } else {
                        self.open.remove(&columns);
                    }
                }
                if header.inner.clicked() {
                    frame.actions.push(open_table(database, schema, name));
                }
                header.response.container_context_menu(|ui| {
                    object_menu(ui, database, schema, name, starred, frame);
                });
                self.retry_toggled(arrow.clicked(), &columns, frame);
            }
            ObjectKind::Procedure | ObjectKind::Function => {
                let (glyph, tone) = mark_kind(kind);
                let label = labelled(ui, glyph, tone, name, false, Name::Plain);
                // the row keeps the arrow column of a table row empty, so its glyph lines up with
                // theirs and the row is as tall as the rest of the list.
                let response = theme::clickable(
                    ui.horizontal(|ui| {
                        ui.add_space(ui.spacing().indent);
                        ui.add(
                            egui::Label::new(label)
                                .selectable(false)
                                .sense(egui::Sense::click()),
                        )
                    })
                    .inner,
                );
                response.context_menu(|ui| {
                    if ui.button(SCRIPT_DEFINITION).clicked() {
                        frame
                            .actions
                            .push(script_definition(database, schema, name));
                        ui.close();
                    }
                    if kind == ObjectKind::Procedure {
                        script_as_menu(ui, database, schema, name, &[ScriptAs::Exec], frame);
                    }
                });
            }
        }
    }

    /// A header that was just collapsed or expanded and whose last answer failed asks again; while
    /// a header stays open the error stays on screen and no query goes out. `toggled` is what the
    /// header's own arrow reported.
    fn retry_toggled(&mut self, toggled: bool, node: &Node, frame: &mut Frame<'_>) {
        if !toggled {
            return;
        }
        if let Some(command) = self.retry(node) {
            frame.actions.push(ExplorerAction::Send(command));
        }
    }

    /// How many lines each drawn row of a kind branch takes: one, plus the columns of a table whose
    /// columns are open. `index_of` says which object of the contents list a drawn row shows. While
    /// no table anywhere is open — every frame of a tree that is only being scrolled through — this
    /// costs no pass over its rows and no allocation.
    fn spans(
        &self,
        database: &str,
        schema: &str,
        contents: &Contents,
        rows: &Rows,
    ) -> Option<Vec<usize>> {
        if self.open.is_empty() {
            return None;
        }
        let open = |name: &str| self.open.contains(&columns_node(database, schema, name));
        let name_of = |row: usize| contents.objects[rows.index_of(contents, row)].name.as_str();
        if !(0..rows.len()).any(|row| open(name_of(row))) {
            return None;
        }
        Some(
            (0..rows.len())
                .map(|row| {
                    let name = name_of(row);
                    if !open(name) {
                        return 1;
                    }
                    let columns = match self.loaded.get(&columns_node(database, schema, name)) {
                        Some(Loaded::Ready(items)) => items.len(),
                        Some(_) => 1,
                        None => 0,
                    };
                    1 + columns
                })
                .collect(),
        )
    }

    /// Does `name` survive the filter box?
    fn matches(&self, name: &str) -> bool {
        self.filter.is_empty() || contains_ignore_case(name, &self.filter)
    }

    /// How many rows of `rows` the filter lets through, and the indices it keeps: no indices when
    /// the filter is empty, so a list without a filter costs no pass over its rows and no
    /// allocation per frame.
    fn picked<T>(&self, rows: &[T], name: impl Fn(&T) -> &str) -> (usize, Option<Vec<usize>>) {
        if self.filter.is_empty() {
            return (rows.len(), None);
        }
        let kept: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| self.matches(name(row)))
            .map(|(row, _)| row)
            .collect();
        (kept.len(), Some(kept))
    }
}

impl Default for Explorer {
    fn default() -> Self {
        Self::new()
    }
}

/// The height of one tree row: a line of body text and the space between the rows.
fn tree_row_height(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y
}

/// The height of one row that is a collapsing header or a horizontal strip: it is at least as tall
/// as a button.
pub(crate) fn branch_row_height(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body)
        .max(ui.spacing().interact_size.y)
        + ui.spacing().item_spacing.y
}

/// The row `row` of `rows`, through the indices the filter kept.
fn row_at<'a, T>(rows: &'a [T], kept: &Option<Vec<usize>>, row: usize) -> &'a T {
    kept.as_ref().map_or(&rows[row], |kept| &rows[kept[row]])
}

/// Opens the branch `id` whatever the user left it in, so a revealed row sits under an open header.
/// `id` is the one the branch's own header derives from the ui it is drawn in.
fn open_branch(ui: &egui::Ui, id: egui::Id) {
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
    state.set_open(true);
    state.store(ui.ctx());
}

/// The band a revealed row is lit in: the accent, from full strength down to nothing as the light
/// fades. It is painted before the row, so the row's text stays on top of it.
fn lit_row(ui: &egui::Ui, rect: egui::Rect, lit: f32) {
    let accent = ui.visuals().selection.stroke.color;
    ui.painter()
        .rect_filled(rect, 0, accent.gamma_multiply(0.35 * lit));
    ui.painter().rect_stroke(
        rect,
        0,
        egui::Stroke::new(1.0, accent.gamma_multiply(lit)),
        egui::StrokeKind::Inside,
    );
}

/// Draws `rows` rows in the scroll area the tree lives in: the rows the viewport shows are laid
/// out, the rows above and below it are the space they would take. `spans` says how many lines a
/// row takes — one, unless it is open and shows children of its own — and stands for one line per
/// row when it is `None`.
fn show_rows(
    ui: &mut egui::Ui,
    row_height: f32,
    rows: usize,
    spans: Option<&[usize]>,
    mut draw: impl FnMut(&mut egui::Ui, usize),
) {
    let view = ui.clip_rect();
    let span = |row: usize| spans.map_or(1, |spans| spans[row]) as f32 * row_height;
    let top = view.min.y - ui.cursor().min.y;

    let mut above = 0.0;
    let mut next = 0;
    while next < rows && above + span(next) <= top {
        above += span(next);
        next += 1;
    }
    ui.add_space(above);

    while next < rows && ui.cursor().min.y <= view.max.y {
        draw(ui, next);
        next += 1;
    }

    let mut below = 0.0;
    for row in next..rows {
        below += span(row);
    }
    ui.add_space(below);
}

/// A table or view that is not a branch of its own: a row whose name senses clicks.
fn show_row(
    ui: &mut egui::Ui,
    database: &str,
    schema: &str,
    name: &str,
    starred: bool,
    filter: &str,
    frame: &mut Frame<'_>,
) {
    let response = theme::clickable(
        ui.add(
            egui::Label::new(object_label(
                ui,
                ObjectKind::Table,
                name,
                starred,
                find_ignore_case(name, filter),
            ))
            .selectable(false)
            .sense(egui::Sense::click()),
        ),
    );
    if response.clicked() {
        frame.actions.push(open_table(database, schema, name));
    }
    response.context_menu(|ui| object_menu(ui, database, schema, name, starred, frame));
}

/// One of the tables opened last: its name, which opens its rows like the same table in the schema
/// list, and how long ago it was opened at the right of the row.
fn show_recent_row(
    ui: &mut egui::Ui,
    database: &str,
    object: &RecentObject,
    filter: &str,
    frame: &mut Frame<'_>,
) {
    let starred = is_favorite(frame.favorites, database, &object.schema, &object.name);
    let label = object_label(
        ui,
        ObjectKind::Table,
        &object.name,
        starred,
        find_ignore_case(&object.name, filter),
    );
    let response = theme::clickable(
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(age_text(frame.now_ms, object.last_used));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(label)
                            .truncate()
                            .selectable(false)
                            .sense(egui::Sense::click()),
                    )
                })
                .inner
            })
            .inner
        })
        .inner,
    );
    if response.clicked() {
        frame
            .actions
            .push(open_table(database, &object.schema, &object.name));
    }
    response.context_menu(|ui| {
        object_menu(ui, database, &object.schema, &object.name, starred, frame);
    });
}

/// How long ago an object was opened: `today`, `yesterday`, or `N d` for anything older; a store
/// clock ahead of this one reads as `today`.
fn age_text(now_ms: i64, then_ms: i64) -> Cow<'static, str> {
    let days = now_ms.saturating_sub(then_ms).max(0) / DAY_MS;
    match days {
        0 => Cow::Borrowed("today"),
        1 => Cow::Borrowed("yesterday"),
        days => Cow::Owned(format!("{days} d")),
    }
}

/// What a table or view offers in its context menu: a fresh query tab on it, its `SELECT TOP
/// (1000)`, its name on the clipboard, its star, and its source.
fn object_menu(
    ui: &mut egui::Ui,
    database: &str,
    schema: &str,
    name: &str,
    starred: bool,
    frame: &mut Frame<'_>,
) {
    if ui.button(NEW_QUERY).clicked() {
        frame
            .actions
            .push(new_query(database, Some(schema), Some(name)));
        ui.close();
    }
    if ui.button("Select top 1000").clicked() {
        let sql = select_top_sql(database, &table_ref(schema, name));
        frame.actions.push(ExplorerAction::InsertSql(sql));
        ui.close();
    }
    if ui.button(format!("{} Copy name", icons::COPY)).clicked() {
        ui.ctx().copy_text(qualified_name(schema, name));
        ui.close();
    }
    let star_entry = if starred {
        UNSTAR.to_owned()
    } else {
        format!("{} {FAVORITE}", icons::STAR)
    };
    if ui.button(star_entry).clicked() {
        frame.actions.push(ExplorerAction::ToggleFavorite {
            database: database.to_owned(),
            table: table_ref(schema, name),
        });
        ui.close();
    }
    if ui.button(SCRIPT_DEFINITION).clicked() {
        frame
            .actions
            .push(script_definition(database, schema, name));
        ui.close();
    }
    script_as_menu(ui, database, schema, name, &TABLE_SCRIPTS, frame);
    view_menu(ui, frame);
}

/// What a schema offers in its context menu: a fresh query tab in it, a mark that makes it a
/// favourite, and one that hides it. A schema carries one mark, so each entry replaces whatever mark
/// it has with its own, or removes it.
fn schema_menu(
    ui: &mut egui::Ui,
    database: &str,
    schema: &str,
    mark: Option<SchemaMark>,
    frame: &mut Frame<'_>,
) {
    if ui.button(NEW_QUERY).clicked() {
        frame.actions.push(new_query(database, Some(schema), None));
        ui.close();
    }
    // One entry: it asks for `wanted` where the schema does not carry it yet, and for no mark where
    // it already does.
    let mut entry = |entry: Cow<str>, wanted: SchemaMark| {
        if ui.button(entry.as_ref()).clicked() {
            let asked = (mark != Some(wanted)).then_some(wanted);
            frame.actions.push(ExplorerAction::SetSchemaMark {
                database: database.to_owned(),
                schema: schema.to_owned(),
                mark: asked,
            });
            ui.close();
        }
    };
    entry(
        if mark == Some(SchemaMark::Favorite) {
            Cow::Borrowed(UNSTAR)
        } else {
            Cow::Owned(format!("{} {FAVORITE_SCHEMA}", icons::STAR))
        },
        SchemaMark::Favorite,
    );
    entry(
        Cow::Borrowed(if mark == Some(SchemaMark::Hidden) {
            UNHIDE_SCHEMA
        } else {
            HIDE_SCHEMA
        }),
        SchemaMark::Hidden,
    );
    view_menu(ui, frame);
}

/// The `View options` submenu, last in every row that offers it: the two ways the app draws its
/// object trees, the one it draws now marked.
fn view_menu(ui: &mut egui::Ui, frame: &mut Frame<'_>) {
    ui.menu_button(VIEW_OPTIONS, |ui| {
        for view in TreeView::ALL {
            if ui
                .radio_value(&mut frame.view, view, view.entry())
                .clicked()
            {
                frame.actions.push(ExplorerAction::SetTreeView(view));
                ui.close();
            }
        }
    });
}

/// The chip of one kind: its glyph in the colour of the kind, its label where the row spells it
/// out, and how many of it this frame counts. A kind with nothing to show is drawn weak through and
/// through, so a lit chip the filter emptied still reads as a chip and says it holds nothing.
fn chip(ui: &egui::Ui, kind: ObjectKind, label: Option<&str>, count: u32) -> egui::WidgetText {
    let (glyph, tone) = mark_kind(kind);
    let body = egui::TextStyle::Body.resolve(ui.style());
    let format = |color| egui::TextFormat {
        font_id: body.clone(),
        color,
        ..Default::default()
    };
    let visuals = ui.visuals();
    let shown = |strong| {
        if count == 0 {
            visuals.weak_text_color()
        } else {
            strong
        }
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(glyph, 0.0, format(shown(theme::tone_color(tone))));
    let name = shown(visuals.text_color());
    if let Some(label) = label {
        job.append(label, MARK_GAP, format(name));
    }
    job.append(
        &count.to_string(),
        MARK_GAP,
        format(visuals.weak_text_color()),
    );
    job.into()
}

/// The chip row at the top of an open database: one per kind, its glyph, its label and how many of
/// it this frame counts; the lit kinds are what the open schemas of the database list. The row
/// scrolls sideways when the panel is too narrow to show all of it.
fn kind_chips(ui: &mut egui::Ui, counts: KindCounts, frame: &mut Frame<'_>) {
    egui::ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
            for (at, (kind, label)) in KINDS.into_iter().enumerate() {
                let lit = frame.kinds[at];
                if ui
                    .selectable_label(lit, chip(ui, kind, Some(label), counts[at]))
                    .clicked()
                {
                    frame.kinds[at] = !lit;
                }
            }
        });
    });
}

/// The `Script as` submenu of `schema`.`name`, one entry per script in `kinds`.
fn script_as_menu(
    ui: &mut egui::Ui,
    database: &str,
    schema: &str,
    name: &str,
    kinds: &[ScriptAs],
    frame: &mut Frame<'_>,
) {
    ui.menu_button(SCRIPT_AS, |ui| {
        for &kind in kinds {
            if ui.button(kind.label()).clicked() {
                frame.actions.push(ExplorerAction::ScriptAs {
                    database: database.to_owned(),
                    schema: schema.to_owned(),
                    name: name.to_owned(),
                    kind,
                });
                ui.close();
            }
        }
    });
}

/// What the tree asks for the `New query` entry of a row: the database it belongs to, plus its
/// schema and table where the row names them.
fn new_query(database: &str, schema: Option<&str>, table: Option<&str>) -> ExplorerAction {
    ExplorerAction::NewQuery {
        database: database.to_owned(),
        schema: schema.map(str::to_owned),
        table: table.map(str::to_owned),
    }
}

/// What the tree asks for a click on the name of `schema`.`name` in `database`.
fn open_table(database: &str, schema: &str, name: &str) -> ExplorerAction {
    ExplorerAction::OpenTable {
        database: database.to_owned(),
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
}

/// The node holding the columns of `schema`.`name` in `database`.
fn columns_node(database: &str, schema: &str, name: &str) -> Node {
    Node::Columns {
        database: database.to_owned(),
        schema: schema.to_owned(),
        object: name.to_owned(),
    }
}

/// What the tree asks for the `Script definition` entry of `schema`.`name` in `database`.
fn script_definition(database: &str, schema: &str, name: &str) -> ExplorerAction {
    ExplorerAction::ScriptDefinition {
        database: database.to_owned(),
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
}

/// The glyph and colour a kind carries, everywhere the app names an object: the tree and the quick
/// search both draw from this map.
pub(crate) fn mark_kind(kind: ObjectKind) -> (&'static str, Tone) {
    match kind {
        ObjectKind::Table => (icons::TABLE, Tone::Ident),
        ObjectKind::View => (icons::EYE, Tone::Key),
        ObjectKind::Procedure => (icons::TERMINAL, Tone::Str),
        ObjectKind::Function => (icons::FUNCTION, Tone::Number),
    }
}

/// The row label of an object: its marks, then its name with `matched` — the part of it a search
/// hits — carried on a background.
fn object_label(
    ui: &egui::Ui,
    kind: ObjectKind,
    name: &str,
    starred: bool,
    matched: Option<Range<usize>>,
) -> egui::WidgetText {
    let (glyph, tone) = mark_kind(kind);
    let mut job = mark_job(ui, glyph, tone, starred);
    append_name(ui, &mut job, name, ui.visuals().text_color(), matched);
    job.into()
}

/// How many rows of a table the tree shows: `0`–`999` as they are, and bigger counts as `48.2k`,
/// `1.3M`, `2.1B` — the count is a metadata figure, so it is allowed to be rounded.
fn row_count_text(rows: u64) -> String {
    const UNITS: [(u64, char); 3] = [(1_000_000_000, 'B'), (1_000_000, 'M'), (1_000, 'k')];

    for &(scale, unit) in &UNITS {
        if rows >= scale {
            let tenths = (rows % scale) * 10 / scale;
            return format!("{}.{tenths}{unit}", rows / scale);
        }
    }
    rows.to_string()
}

/// The row count of a table, drawn weak at the right edge of the row, so the counts of the rows
/// above and below it line up.
fn show_row_count(ui: &mut egui::Ui, rows: u64) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.weak(row_count_text(rows));
    });
}

/// The position of `kind` among the kinds the tree lists, which is the width of a schema's per-kind
/// ranges; a kind the tree does not list here does not compile.
fn kind_index(kind: ObjectKind) -> usize {
    match kind {
        ObjectKind::Table => 0,
        ObjectKind::View => 1,
        ObjectKind::Procedure => 2,
        ObjectKind::Function => 3,
    }
}

/// Does `filter` keep this object: does it occur in its name, or in `schema`.`name`? Without a dot
/// the second is the two halves of the first; only a filter with a dot can straddle the dot, and
/// only then is the joined name built.
fn kept(object: &DbObject, filter: &str) -> bool {
    find_ignore_case(&object.name, filter).is_some()
        || find_ignore_case(&object.schema, filter).is_some()
        || (filter.contains('.')
            && find_ignore_case(&format!("{}.{}", object.schema, object.name), filter).is_some())
}

/// The window of `hits` that falls in `range`; the hits are in list order, so this is a search.
fn hit_window(hits: &[u32], range: &Range<u32>) -> Range<usize> {
    let from = hits.partition_point(|hit| *hit < range.start);
    let to = hits.partition_point(|hit| *hit < range.end);
    from..to
}

/// Where `needle` occurs in `haystack` ignoring case, as byte offsets; `None` where it does not, or
/// where the needle is empty.
pub(crate) fn find_ignore_case(haystack: &str, needle: &str) -> Option<Range<usize>> {
    if needle.is_empty() {
        return None;
    }
    haystack.char_indices().find_map(|(start, _)| {
        let mut wanted = needle.chars();
        let mut end = start;
        for (offset, letter) in haystack[start..].char_indices() {
            match wanted.next() {
                Some(need) if letter.to_lowercase().eq(need.to_lowercase()) => {
                    end = start + offset + letter.len_utf8();
                }
                Some(_) => return None,
                None => break,
            }
        }
        (wanted.next().is_none()).then_some(start..end)
    })
}

/// How the name of a tree label is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Name {
    /// The colour of ordinary text.
    Plain,
    /// The colour of the database queries run in.
    Strong,
    /// The colour of what the user moved out of the way.
    Weak,
}

/// The label of a tree node: the star of a starred table, its kind glyph in the colour of its kind,
/// then its name, in one job of one font so the row stays one line tall. Only the glyph carries a
/// colour of its own: the name is in the text colour, strong for the database queries run in, weak
/// for a schema the user hid.
fn labelled(
    ui: &egui::Ui,
    glyph: &str,
    tone: Tone,
    name: &str,
    starred: bool,
    name_in: Name,
) -> egui::WidgetText {
    let color = match name_in {
        Name::Plain => ui.visuals().text_color(),
        Name::Strong => ui.visuals().strong_text_color(),
        Name::Weak => ui.visuals().weak_text_color(),
    };
    let mut job = mark_job(ui, glyph, tone, starred);
    append_name(ui, &mut job, name, color, None);
    job.into()
}

/// The star of a starred row and the glyph of its kind, in the colour of that kind.
fn mark_job(ui: &egui::Ui, glyph: &str, tone: Tone, starred: bool) -> egui::text::LayoutJob {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    if starred {
        job.append(
            icons::STAR,
            0.0,
            egui::TextFormat {
                font_id: body.clone(),
                color: ui.visuals().selection.stroke.color,
                ..Default::default()
            },
        );
    }
    job.append(
        glyph,
        MARK_GAP,
        egui::TextFormat {
            font_id: body,
            color: theme::tone_color(tone),
            ..Default::default()
        },
    );
    job
}

/// `name` after the marks of a label, in `color`, with the part of it in `match_in` drawn on the
/// background that marks a filter hit.
fn append_name(
    ui: &egui::Ui,
    job: &mut egui::text::LayoutJob,
    name: &str,
    color: egui::Color32,
    match_in: Option<Range<usize>>,
) {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let format = |background| egui::TextFormat {
        font_id: body.clone(),
        color,
        background,
        ..Default::default()
    };
    let Range { start, end } = match_in.unwrap_or(0..0);
    if start == end {
        job.append(name, MARK_GAP, format(egui::Color32::TRANSPARENT));
        return;
    }
    job.append(&name[..start], MARK_GAP, format(egui::Color32::TRANSPARENT));
    job.append(&name[start..end], 0.0, format(theme::bracket_fill()));
    if end < name.len() {
        job.append(&name[end..], 0.0, format(egui::Color32::TRANSPARENT));
    }
}

/// `schema`.`name` as the tree names it, every part bracketed.
fn qualified_name(schema: &str, name: &str) -> String {
    format!("{}.{}", quote_ident(schema), quote_ident(name))
}

/// `schema`.`name` as the tree names it.
fn table_ref(schema: &str, name: &str) -> TableRef {
    TableRef {
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
}

/// The mark the user put on `schema` in `database`; None leaves it among the ordinary schemas.
fn schema_mark(
    marks: &BTreeMap<String, BTreeMap<String, SchemaMark>>,
    database: &str,
    schema: &str,
) -> Option<SchemaMark> {
    marks.get(database)?.get(schema).copied()
}

/// Is `schema`.`name` starred in `database`?
fn is_favorite(
    favorites: &BTreeMap<String, Vec<TableRef>>,
    database: &str,
    schema: &str,
    name: &str,
) -> bool {
    favorites.get(database).is_some_and(|tables| {
        tables
            .iter()
            .any(|table| table.schema == schema && table.name == name)
    })
}

/// Case-insensitive substring test, without lowercasing either side into a `String`.
fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    haystack.char_indices().any(|(start, _)| {
        let mut haystack = haystack[start..].chars();
        let mut needle = needle.chars();
        loop {
            match (haystack.next(), needle.next()) {
                (Some(a), Some(b)) if a.to_lowercase().eq(b.to_lowercase()) => {}
                (Some(_), None) | (None, None) => return true,
                _ => return false,
            }
        }
    })
}

/// The query a `New query` on `schema`.`name` starts with: its first thousand rows, the source on a
/// line of its own so the user continues under it.
pub fn new_query_sql(schema: &str, table: &str) -> String {
    format!(
        "SELECT TOP (1000) *\nFROM {};\n",
        qualified_name(schema, table)
    )
}

/// The SQL that reads the first thousand rows of `table` in `database`.
pub fn select_top_sql(database: &str, table: &TableRef) -> String {
    format!(
        "SELECT TOP (1000) * FROM {}.{};",
        quote_ident(database),
        qualified_name(&table.schema, &table.name)
    )
}

/// The glyphs the object tree draws in front of a name; a test or a scenario names a row by its
/// name, so it matches a painted label with these left out.
pub const MARKS: [&str; 6] = [
    icons::DATABASE,
    icons::FOLDER_SIMPLE,
    icons::TABLE,
    icons::EYE,
    icons::TERMINAL,
    icons::FUNCTION,
];

/// What a painted tree label says, without the kind glyphs in front of its name.
pub fn name_of(text: &str) -> String {
    MARKS
        .iter()
        .fold(text.to_owned(), |name, mark| name.replace(mark, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the panel wraps every tree in: the one scroll area the tree's rows are laid out in.
    fn in_panel_scroll<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, add)
            .inner
    }

    /// The request id and node of what `request` returned.
    fn explore(command: Option<Command>) -> (u64, Node) {
        let Some(Command::Explore { request_id, node }) = command else {
            panic!("request sends Command::Explore");
        };
        (request_id, node)
    }

    /// One child named `name`, of whatever node the test is about.
    fn item(name: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: String::new(),
        }
    }

    /// The contents of `Sales`: what one database expand asks for.
    fn contents() -> Node {
        Node::Contents {
            database: "Sales".to_owned(),
        }
    }

    /// The objects of `Sales` its contents answer brings back: one of every kind the tree lists.
    fn objects() -> Vec<DbObject> {
        vec![
            object("dbo", "Orders", ObjectKind::Table, Some(3)),
            object("dbo", "RecentOrders", ObjectKind::View, None),
            object("dbo", "new_order", ObjectKind::Procedure, None),
            object("dbo", "total", ObjectKind::Function, None),
        ]
    }

    /// One object of a contents list.
    fn object(schema: &str, name: &str, kind: ObjectKind, rows: Option<u64>) -> DbObject {
        DbObject {
            schema: schema.to_owned(),
            name: name.to_owned(),
            kind,
            rows,
        }
    }

    /// The objects the explorer has for `node`.
    fn stored_objects(explorer: &Explorer, node: &Node) -> Option<Vec<DbObject>> {
        match explorer.loaded.get(node) {
            Some(Loaded::Contents(contents)) => Some(contents.objects.clone()),
            _ => None,
        }
    }

    /// What the app around one tree holds: the view it draws every tree in, and the kinds its
    /// grouped chip row lights. The lit kinds are the app's, not the tree's, so a test that touches
    /// those chips carries one of these over its frames.
    struct Look {
        view: TreeView,
        /// Whether a table row says how many rows its table holds.
        row_counts: bool,
        /// Whether the objects opened last get a `Recent` branch of their own.
        recent: bool,
        kinds: KindChips,
        /// The moment the frame is drawn, in unix milliseconds: what a revealed row fades its light
        /// from.
        now_ms: i64,
    }

    impl Look {
        /// The app as it starts: the grouped view, tables and views lit, everything the tree has on.
        fn grouped() -> Self {
            Self {
                view: TreeView::Grouped,
                row_counts: true,
                recent: true,
                kinds: GROUPED_KINDS,
                now_ms: 0,
            }
        }

        /// The app with the filtered view chosen; its chips are per schema and live in the tree.
        fn filtered() -> Self {
            Self {
                view: TreeView::Filtered,
                row_counts: true,
                recent: true,
                kinds: GROUPED_KINDS,
                now_ms: 0,
            }
        }
    }

    /// One label the tree painted: the name of its row, where it is, the parts it is drawn in, and
    /// the parts of it drawn on the background that marks a filter hit.
    struct Painted {
        name: String,
        rect: egui::Rect,
        parts: Vec<(String, egui::Color32)>,
        highlights: Vec<String>,
    }

    /// What one frame of the tree did: what it asked the app to do, and what it painted where.
    struct Drawn {
        actions: Vec<ExplorerAction>,
        painted: Vec<Painted>,
        /// The filled rectangles this frame painted, among them the band a revealed row is lit in.
        rects: Vec<egui::epaint::RectShape>,
        /// The ids of the widgets this frame asked egui for focus with.
        focus: Vec<egui::accesskit::NodeId>,
    }

    impl Drawn {
        /// The names of the rows the tree painted this frame, in the order it painted them.
        fn texts(&self) -> Vec<&str> {
            self.painted
                .iter()
                .map(|painted| painted.name.as_str())
                .collect()
        }

        /// Where this frame drew the row named `wanted`.
        fn rect(&self, wanted: &str) -> egui::Rect {
            self.label_of(wanted).rect
        }

        /// The centre of the row named `wanted`: the point to click to hit it.
        fn center(&self, wanted: &str) -> egui::Pos2 {
            self.rect(wanted).center()
        }

        /// Whether this frame painted a band filled in `fill` over the row named `wanted`.
        fn lit_in(&self, wanted: &str, fill: egui::Color32) -> bool {
            let center = self.center(wanted);
            self.rects
                .iter()
                .any(|rect| rect.fill == fill && rect.rect.contains(center))
        }

        /// The parts of the label of the row named `wanted`, in the order they are drawn, each in
        /// the colour it is drawn in.
        fn parts(&self, wanted: &str) -> &[(String, egui::Color32)] {
            &self.label_of(wanted).parts
        }

        /// The parts of the label of the row named `wanted` that are drawn on a background.
        fn highlights(&self, wanted: &str) -> &[String] {
            &self.label_of(wanted).highlights
        }

        /// The label this frame painted for the row named `wanted`.
        fn label_of(&self, wanted: &str) -> &Painted {
            self.painted
                .iter()
                .find(|painted| painted.name == wanted)
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
        }
    }

    /// One frame of the tree in `ctx`, with `events` as its only input.
    fn frame(
        explorer: &mut Explorer,
        ctx: &egui::Context,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_with(explorer, ctx, None, favorites, events)
    }

    /// One frame of the tree in `ctx` with queries running in `current_db`, and `events` as its
    /// only input.
    fn frame_with(
        explorer: &mut Explorer,
        ctx: &egui::Context,
        current_db: Option<&str>,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_marked(
            explorer,
            ctx,
            current_db,
            favorites,
            &BTreeMap::new(),
            events,
        )
    }

    /// One frame of the tree with `schema_marks` as the app's cache of what the user marked.
    fn frame_marked(
        explorer: &mut Explorer,
        ctx: &egui::Context,
        current_db: Option<&str>,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        schema_marks: &BTreeMap<String, BTreeMap<String, SchemaMark>>,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_tree(
            explorer,
            ctx,
            &mut Look::grouped(),
            current_db,
            favorites,
            schema_marks,
            events,
        )
    }

    /// One frame of the tree as the app in `look` draws it, `events` its only input: a test that
    /// touches the chips of the grouped view keeps one `look` over its frames, because that state is
    /// the app's and not the tree's.
    fn frame_look(
        explorer: &mut Explorer,
        ctx: &egui::Context,
        look: &mut Look,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_tree(
            explorer,
            ctx,
            look,
            None,
            favorites,
            &BTreeMap::new(),
            events,
        )
    }

    /// One frame of the tree: the app draws `look`'s view with its lit kinds, `current_db` bold and
    /// the schemas as `schema_marks` marks them.
    fn frame_tree(
        explorer: &mut Explorer,
        ctx: &egui::Context,
        look: &mut Look,
        current_db: Option<&str>,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        schema_marks: &BTreeMap<String, BTreeMap<String, SchemaMark>>,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let mut actions = Vec::new();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 400.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let mut tree = TreeCtx {
                    current_db,
                    favorites,
                    recents: &BTreeMap::new(),
                    now_ms: look.now_ms,
                    schema_marks,
                    confirm_writes: &BTreeMap::new(),
                    view: look.view,
                    row_counts: look.row_counts,
                    recent: look.recent,
                    kinds: &mut look.kinds,
                };
                actions = in_panel_scroll(ui, |ui| explorer.show(ui, &mut tree));
            },
        );
        let painted = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    let job = &text.galley.job;
                    let parts = job
                        .sections
                        .iter()
                        .map(|section| {
                            let color = if section.format.color == egui::Color32::PLACEHOLDER {
                                text.fallback_color
                            } else {
                                section.format.color
                            };
                            (
                                job.text[section.byte_range.start.0..section.byte_range.end.0]
                                    .to_owned(),
                                color,
                            )
                        })
                        .collect();
                    let highlights = job
                        .sections
                        .iter()
                        .filter(|section| section.format.background != egui::Color32::TRANSPARENT)
                        .map(|section| {
                            job.text[section.byte_range.start.0..section.byte_range.end.0]
                                .to_owned()
                        })
                        .collect();
                    Some(Painted {
                        name: name_of(text.galley.text()),
                        rect: clipped.shape.visual_bounding_rect(),
                        parts,
                        highlights,
                    })
                }
                _ => None,
            })
            .collect();
        let rects = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => Some(rect.clone()),
                _ => None,
            })
            .collect();
        let focus = crate::ui::focus_ids(&output);
        output.drop_without_applying_deltas();
        Drawn {
            actions,
            painted,
            rects,
            focus,
        }
    }

    /// Answers every catalog query `drawn` asked for, so the next frame has its children.
    fn answer(explorer: &mut Explorer, drawn: &Drawn) {
        answer_with(explorer, drawn, &objects(), &[item("OrderId")]);
    }

    /// A press and a release of the primary button at `pos`.
    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        button_at(pos, egui::PointerButton::Primary)
    }

    /// A press and a release of the right button at `pos`: what opens a context menu.
    fn right_click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        button_at(pos, egui::PointerButton::Secondary)
    }

    /// A press and a release of `button` at `pos`.
    fn button_at(pos: egui::Pos2, button: egui::PointerButton) -> Vec<egui::Event> {
        let pressed = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button,
            modifiers: egui::Modifiers::NONE,
        };
        vec![pressed(true), pressed(false)]
    }

    /// The point that hits the arrow in front of the `name` text: the arrow owns the indent before
    /// it, and nothing else in the row.
    fn arrow_of(ctx: &egui::Context, name: &egui::Rect) -> egui::Pos2 {
        let indent = ctx.global_style().spacing.indent;
        egui::pos2(name.left() - indent / 2.0, name.center().y)
    }

    /// A context that draws a branch open the frame it is opened: egui tweens a branch open over
    /// `animation_time`, so a test would have to run frames of advancing time before the row it
    /// wants to click is on screen.
    fn ctx_without_animation() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.global_style_mut(|style| style.animation_time = 0.0);
        ctx
    }

    /// The tree opened down through `open` of `Sales`, with the frame that draws the rows the last
    /// of them lists.
    fn tree_at(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        open: &[&str],
    ) -> Drawn {
        let mut drawn = frame(explorer, ctx, favorites, Vec::new());
        answer(explorer, &drawn);
        for header in open {
            drawn = frame(explorer, ctx, favorites, Vec::new());
            let opened = drawn.center(header);
            drawn = frame(explorer, ctx, favorites, click_at(opened));
            answer(explorer, &drawn);
        }
        frame(explorer, ctx, favorites, Vec::new())
    }

    /// Answers every catalog query `drawn` asked for: one database, `rows` as the contents of every
    /// database opened and `columns` under every table of them. A node the tree no longer asks fails
    /// the test that asked for it.
    fn answer_with(explorer: &mut Explorer, drawn: &Drawn, rows: &[DbObject], columns: &[Item]) {
        for action in &drawn.actions {
            let ExplorerAction::Send(Command::Explore { request_id, node }) = action else {
                continue;
            };
            let answer = match node {
                Node::Databases => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: vec![item("Sales")],
                },
                Node::Contents { database } => Event::Contents {
                    request_id: *request_id,
                    database: database.clone(),
                    objects: rows.to_vec(),
                },
                Node::Columns { .. } => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: columns.to_vec(),
                },
                Node::Schemas { .. } | Node::Objects { .. } => {
                    panic!("the tree asks {node:?}, which its database's contents already list")
                }
            };
            explorer.apply(&answer);
        }
    }

    /// The tree opened down through `open` of `Sales`, with `rows` as the objects of that database
    /// and `columns` as the columns of every one of them, and the frame that draws those rows.
    fn tree_at_rows(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        open: &[&str],
        rows: &[DbObject],
        columns: &[Item],
    ) -> Drawn {
        let mut look = Look::grouped();
        tree_at_rows_look(ctx, explorer, &mut look, favorites, open, rows, columns)
    }

    /// The tree of `Sales` as the app in `look` opens it down through `open`, with `rows` as the
    /// contents of every database it opens and `columns` under every table of them; the frame that
    /// draws the rows of the last one.
    fn tree_at_rows_look(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        look: &mut Look,
        favorites: &BTreeMap<String, Vec<TableRef>>,
        open: &[&str],
        rows: &[DbObject],
        columns: &[Item],
    ) -> Drawn {
        let mut drawn = frame_look(explorer, ctx, look, favorites, Vec::new());
        answer_with(explorer, &drawn, rows, columns);
        for header in open {
            drawn = frame_look(explorer, ctx, look, favorites, Vec::new());
            let opened = drawn.center(header);
            drawn = frame_look(explorer, ctx, look, favorites, click_at(opened));
            answer_with(explorer, &drawn, rows, columns);
        }
        frame_look(explorer, ctx, look, favorites, Vec::new())
    }

    /// The events that scroll the tree down one screen with the wheel over `over`.
    fn wheel_down(over: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(over),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -400.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// The events that scroll the tree to its end with the wheel over `over`.
    fn wheel_to_end(over: egui::Pos2) -> Vec<egui::Event> {
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -10_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(over), wheel]
    }

    /// `count` tables named `name 0` … `name <count-1>`.
    fn named(count: usize, name: &str) -> Vec<DbObject> {
        (0..count)
            .map(|n| object("dbo", &format!("{name} {n}"), ObjectKind::Table, None))
            .collect()
    }

    /// `count` children named `name 0` … `name <count-1>`, of whatever node the test is about.
    fn named_items(count: usize, name: &str) -> Vec<Item> {
        (0..count).map(|n| item(&format!("{name} {n}"))).collect()
    }

    /// The starred tables of `Sales` with one starred table, and the tree opened to its `Favorites`
    /// branch, with the frame that draws the starred row.
    fn tree_at_a_starred_table(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        favorites: &BTreeMap<String, Vec<TableRef>>,
    ) -> Drawn {
        let mut drawn = frame(explorer, ctx, favorites, Vec::new());
        answer(explorer, &drawn);
        drawn = frame(explorer, ctx, favorites, Vec::new());
        let database = drawn.center("Sales");
        drawn = frame(explorer, ctx, favorites, click_at(database));
        answer(explorer, &drawn);
        drawn = frame(explorer, ctx, favorites, Vec::new());
        let starred = drawn.center(&format!("{} {FAVORITES}", icons::STAR));
        frame(explorer, ctx, favorites, click_at(starred))
    }

    /// The `OpenTable`s of a frame, by the parts they carry.
    fn opened(drawn: &Drawn) -> Vec<(&str, &str, &str)> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::OpenTable {
                    database,
                    schema,
                    name,
                } => Some((database.as_str(), schema.as_str(), name.as_str())),
                _ => None,
            })
            .collect()
    }

    /// The nodes a frame asked the catalog for.
    fn asked(drawn: &Drawn) -> Vec<Node> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::Send(Command::Explore { node, .. }) => Some(node.clone()),
                _ => None,
            })
            .collect()
    }

    /// The row counts a frame painted, in the order it painted them.
    fn counts_of(drawn: &Drawn) -> Vec<&str> {
        drawn
            .texts()
            .into_iter()
            .filter(|text| {
                !text.is_empty()
                    && text
                        .chars()
                        .all(|c| c.is_ascii_digit() || "kMB.".contains(c))
            })
            .collect()
    }

    /// The objects of `Sales` its contents answer brings back: two schemas, each holding a table and
    /// a view, and `dbo` also holding a procedure and a function.
    fn two_schemas() -> Vec<DbObject> {
        vec![
            object("dbo", "Orders", ObjectKind::Table, None),
            object("dbo", "RecentOrders", ObjectKind::View, None),
            object("dbo", "new_order", ObjectKind::Procedure, None),
            object("dbo", "total", ObjectKind::Function, None),
            object("hr", "Absence", ObjectKind::Table, None),
            object("hr", "AbsenceDays", ObjectKind::View, None),
        ]
    }

    /// Is `painted` a chip: its kind glyph and a count, and nothing else.
    fn is_chip(painted: &Painted) -> bool {
        painted
            .parts
            .first()
            .is_some_and(|(part, _)| KINDS.iter().any(|(kind, _)| mark_kind(*kind).0 == part))
            && painted.name.chars().all(|digit| digit.is_ascii_digit())
            && !painted.name.is_empty()
    }

    /// The chips drawn on the row named `row`: the kind of each and the count it carries, in the
    /// order the row draws them.
    fn chips_of_row(drawn: &Drawn, row: &str) -> Vec<(ObjectKind, String)> {
        let line = drawn.rect(row);
        drawn
            .painted
            .iter()
            .filter(|painted| {
                is_chip(painted)
                    && painted.rect.center().y > line.top()
                    && painted.rect.center().y < line.bottom()
            })
            .map(|painted| {
                let glyph = painted.parts[0].0.as_str();
                let kind = KINDS
                    .iter()
                    .find(|(kind, _)| mark_kind(*kind).0 == glyph)
                    .expect("the glyph of a kind")
                    .0;
                (kind, painted.name.clone())
            })
            .collect()
    }

    /// Where the tree drew the chip of `kind` counting `count` on the row named `row`.
    fn chip_on(drawn: &Drawn, row: &str, kind: ObjectKind, count: &str) -> egui::Rect {
        let line = drawn.rect(row);
        drawn
            .painted
            .iter()
            .find(|painted| {
                is_chip(painted)
                    && painted.name == count
                    && painted.parts[0].0 == mark_kind(kind).0
                    && painted.rect.center().y > line.top()
                    && painted.rect.center().y < line.bottom()
            })
            .unwrap_or_else(|| {
                panic!(
                    "a {kind:?} chip counting {count} is drawn on the {row} row: {:?}",
                    drawn.texts()
                )
            })
            .rect
    }

    /// The parts of the chip of `kind` counting `count`, wherever the frame drew it.
    fn chip_parts<'a>(
        drawn: &'a Drawn,
        kind: ObjectKind,
        count: &str,
    ) -> &'a [(String, egui::Color32)] {
        let (glyph, _) = mark_kind(kind);
        &drawn
            .painted
            .iter()
            .find(|painted| {
                painted.name.ends_with(count)
                    && painted.parts.first().is_some_and(|(part, _)| part == glyph)
            })
            .unwrap_or_else(|| {
                panic!(
                    "a {kind:?} chip counting {count} is drawn: {:?}",
                    drawn.texts()
                )
            })
            .parts
    }

    /// The `ScriptDefinition`s of a frame, by the parts they name.
    fn defined(drawn: &Drawn) -> Vec<(&str, &str, &str)> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::ScriptDefinition {
                    database,
                    schema,
                    name,
                } => Some((database.as_str(), schema.as_str(), name.as_str())),
                _ => None,
            })
            .collect()
    }

    /// The `SetTreeView`s of a frame.
    fn views_asked(drawn: &Drawn) -> Vec<TreeView> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::SetTreeView(view) => Some(*view),
                _ => None,
            })
            .collect()
    }

    /// Answers every catalog query `drawn` asked for with `message`.
    fn fail(explorer: &mut Explorer, drawn: &Drawn, message: &str) {
        for action in &drawn.actions {
            if let ExplorerAction::Send(Command::Explore { request_id, node }) = action {
                let failure = Event::ExploreFailed {
                    request_id: *request_id,
                    node: node.clone(),
                    message: message.to_owned(),
                };
                explorer.apply(&failure);
            }
        }
    }

    // an open node is drawn every frame: asking again each frame queues a catalog query per frame
    // and makes the branch flicker as answers arrive.
    #[test]
    fn a_node_is_asked_for_once_until_it_is_loaded() {
        let mut explorer = Explorer::new();
        let node = contents();

        let (request_id, asked) = explore(explorer.request(node.clone()));
        assert_eq!(asked, node);
        assert!(
            explorer.request(node.clone()).is_none(),
            "loading: nothing to ask for again"
        );

        let answer = Event::Contents {
            request_id,
            database: "Sales".to_owned(),
            objects: vec![
                object("dbo", "Orders", ObjectKind::Table, Some(3)),
                object("dbo", "Invoices", ObjectKind::Table, Some(1)),
            ],
        };
        assert!(explorer.apply(&answer), "the answer awaited for that node");
        assert_eq!(
            stored_objects(&explorer, &node).map(|objects| objects.len()),
            Some(2),
            "the answer's own objects are stored"
        );
        assert!(
            explorer.request(node).is_none(),
            "loaded: nothing to ask for"
        );
    }

    // two nodes answered under one id land their items in the wrong branch: the contents of one
    // database show up as the databases of another.
    #[test]
    fn every_request_carries_its_own_id() {
        let mut explorer = Explorer::new();

        let (first, _) = explore(explorer.request(Node::Databases));
        let (second, _) = explore(explorer.request(contents()));
        assert_ne!(first, second);
    }

    // an answer whose id is not the one pending for its node comes from a request that was
    // dropped, or is meant for another node: storing it shows a server that was left behind, or
    // objects under the wrong branch.
    #[test]
    fn an_answer_counts_only_for_the_request_pending_for_that_node() {
        let mut explorer = Explorer::new();
        let node = contents();
        let (request_id, _) = explore(explorer.request(node.clone()));

        let unknown_id = Event::Contents {
            request_id: request_id + 1,
            database: "Sales".to_owned(),
            objects: vec![object("dbo", "Orders", ObjectKind::Table, None)],
        };
        assert!(!explorer.apply(&unknown_id));

        let other_node = Event::Contents {
            request_id,
            database: "Northwind".to_owned(),
            objects: vec![object("dbo", "Orders", ObjectKind::Table, None)],
        };
        assert!(!explorer.apply(&other_node));
        assert_eq!(
            stored_objects(
                &explorer,
                &Node::Contents {
                    database: "Northwind".to_owned()
                }
            ),
            None
        );

        assert!(
            !explorer.apply(&Event::Disconnected),
            "not an answer at all"
        );

        let stale_failure = Event::ExploreFailed {
            request_id: request_id + 1,
            node: node.clone(),
            message: "timeout".to_owned(),
        };
        assert!(!explorer.apply(&stale_failure));
        assert_eq!(
            explorer.loaded.get(&node),
            Some(&Loaded::Loading(request_id)),
            "a rejected answer changed nothing"
        );

        let answer = Event::Contents {
            request_id,
            database: "Sales".to_owned(),
            objects: vec![object("dbo", "Orders", ObjectKind::Table, None)],
        };
        assert!(explorer.apply(&answer));
        assert_eq!(
            stored_objects(&explorer, &node).map(|objects| objects.len()),
            Some(1)
        );
    }

    // one failed catalog query must not leave that branch empty forever: collapsing and
    // expanding it again has to ask, under a new id so the old failure cannot land on the retry.
    #[test]
    fn a_failed_node_is_asked_for_again() {
        let mut explorer = Explorer::new();
        let node = contents();
        let (failed, _) = explore(explorer.request(node.clone()));

        let failure = Event::ExploreFailed {
            request_id: failed,
            node: node.clone(),
            message: "permission denied".to_owned(),
        };
        assert!(explorer.apply(&failure));
        assert_eq!(
            explorer.loaded.get(&node),
            Some(&Loaded::Failed("permission denied".to_owned())),
            "the node is kept as failed, with the message to show"
        );

        let (retry, asked) = explore(explorer.request(node.clone()));
        assert_ne!(retry, failed);
        assert_eq!(asked, node);

        let answer = Event::Contents {
            request_id: retry,
            database: "Sales".to_owned(),
            objects: vec![object("dbo", "Orders", ObjectKind::Table, None)],
        };
        assert!(explorer.apply(&answer));
        assert_eq!(
            stored_objects(&explorer, &node).map(|objects| objects.len()),
            Some(1)
        );
    }

    // a failed branch whose header stays open is drawn every frame: asking again from there turns
    // one failure into a query per frame, in front of the user's own queries on the one DB thread,
    // with the red error flipping back to "loading…" before it can be read.
    #[test]
    fn one_failure_costs_one_retry() {
        let mut explorer = Explorer::new();
        let node = Node::Databases;
        let (failed, _) = explore(explorer.request(node.clone()));
        let failure = Event::ExploreFailed {
            request_id: failed,
            node: node.clone(),
            message: "permission denied".to_owned(),
        };
        assert!(explorer.apply(&failure));

        let (retry, _) = explore(explorer.retry(&node));
        assert_ne!(retry, failed, "the failure is retried under a new id");
        assert!(
            explorer.retry(&node).is_none(),
            "the retry is on its way: no second query for one failure"
        );

        let second_failure = Event::ExploreFailed {
            request_id: retry,
            node: node.clone(),
            message: "still down".to_owned(),
        };
        assert!(explorer.apply(&second_failure));
        let (again, _) = explore(explorer.retry(&node));
        assert_ne!(again, retry);
    }

    // speed search ranks over what the tree has listed: the database its queries run in first, the
    // rest in the order the server listed them, and a database the user never expanded holds nothing
    // to rank. Rotating the list instead of moving one database puts the databases that came before
    // the current one behind it, so a table the user opens first outranks the one they work in.
    #[test]
    fn loaded_objects_lists_the_current_database_first_and_the_rest_as_the_server_listed_them() {
        let mut explorer = Explorer::new();
        let (id, node) = explore(explorer.request(Node::Databases));
        assert!(explorer.apply(&Event::Explored {
            request_id: id,
            node,
            items: vec![item("A"), item("B"), item("C"), item("D")],
        }));
        for name in ["A", "B", "C"] {
            let (id, _) = explore(explorer.request(Node::Contents {
                database: name.to_owned(),
            }));
            assert!(explorer.apply(&Event::Contents {
                request_id: id,
                database: name.to_owned(),
                objects: vec![object("dbo", name, ObjectKind::Table, None)],
            }));
        }
        let listed = |current: Option<&str>| -> Vec<&str> {
            explorer
                .loaded_objects(current)
                .iter()
                .map(|(database, _)| *database)
                .collect()
        };
        assert_eq!(
            listed(Some("B")),
            ["B", "A", "C"],
            "the current database first, the rest as the server listed them, and D never expanded"
        );
        assert_eq!(
            listed(None),
            ["A", "B", "C"],
            "without a current database the server's order stands"
        );
        assert_eq!(
            listed(Some("gone")),
            ["A", "B", "C"],
            "a current database the server does not list changes nothing"
        );
    }

    // the cache is keyed by node, not by connection: after a disconnect the next server would be
    // drawn with the databases of the one just left, its answers dropped as stale, and a reveal still
    // holding a branch open would never land.
    #[test]
    fn reset_forgets_loaded_nodes_pending_requests_and_a_reveal() {
        let mut explorer = Explorer::new();
        let loaded_node = Node::Databases;
        let pending_node = contents();

        let (loaded_id, _) = explore(explorer.request(loaded_node.clone()));
        let answer = Event::Explored {
            request_id: loaded_id,
            node: loaded_node.clone(),
            items: vec![item("Sales")],
        };
        assert!(explorer.apply(&answer));
        let (pending_id, _) = explore(explorer.request(pending_node.clone()));

        explorer.reset();

        assert_eq!(explorer.loaded.get(&loaded_node), None);
        assert_eq!(explorer.loaded.get(&pending_node), None);
        explorer.reveal("Sales", "dbo", ObjectKind::Table, "orders", None);
        explorer.reset();
        assert!(
            explorer.reveal.is_none(),
            "a reveal in flight is gone with the connection it was asked on"
        );

        let (fresh, _) = explore(explorer.request(loaded_node.clone()));
        assert_ne!(fresh, loaded_id, "ids are never reused");
        let late = Event::Explored {
            request_id: loaded_id,
            node: loaded_node,
            items: vec![item("Sales")],
        };
        assert!(!explorer.apply(&late), "the old request is gone");

        let (fresh, _) = explore(explorer.request(pending_node.clone()));
        assert_ne!(fresh, pending_id);
        let late = Event::ExploreFailed {
            request_id: pending_id,
            node: pending_node,
            message: "timeout".to_owned(),
        };
        assert!(
            !explorer.apply(&late),
            "a request that never got reset is gone"
        );
    }

    // egui keeps a rect for every focus-interested id it has ever seen, and only prunes that map
    // while the user walks the ui with Tab or the arrows: a tree that names a row by the table it
    // holds leaves one behind for every table it scrolls past, and two hundred screens of these
    // rows would be thousands of ids.
    #[test]
    fn scrolling_a_long_object_list_asks_egui_for_no_new_focus_ids() {
        let ctx = ctx_without_animation();
        ctx.enable_accesskit();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables: Vec<DbObject> = (0..10_000)
            .map(|n| object("dbo", &format!("table {n}"), ObjectKind::Table, None))
            .collect();
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &[],
        );
        let first: HashSet<egui::accesskit::NodeId> = drawn.focus.iter().copied().collect();
        let mut seen = first.clone();
        let over_tree = drawn.center("table 0");
        for _ in 0..200 {
            frame(&mut explorer, &ctx, &favorites, wheel_down(over_tree));
            let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
            seen.extend(drawn.focus.iter().copied());
        }
        assert!(
            first.len() > 10,
            "the tree draws rows egui can focus: {} ids on the first screen",
            first.len(),
        );
        assert!(
            seen.len() <= first.len() + 16,
            "two hundred screens of a 10 000-table list handed egui {} ids, more than the {} of one screen of them",
            seen.len(),
            first.len(),
        );
    }

    // a long list is drawn a viewport at a time, so the rows it leaves out live on as the space they
    // would take: without that space the list is only as long as what fits, and the tables below the
    // first screen can never be reached.
    #[test]
    fn a_long_object_list_scrolls_to_its_last_row() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(1_000, "table");
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &[],
        );

        assert!(
            drawn.texts().contains(&"table 0"),
            "the list starts at its first row"
        );
        assert!(
            !drawn.texts().contains(&"table 999"),
            "a row far below the viewport is not laid out"
        );

        let over_tree = drawn.center("table 0");
        frame(&mut explorer, &ctx, &favorites, wheel_to_end(over_tree));
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"table 999"),
            "scrolling reaches the last row: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"table 0"),
            "a row scrolled out above the viewport is not laid out"
        );
    }

    // the filter picks the rows before the window takes them: a window that indexes the list itself
    // draws the tables the filter dropped, and one sized by the whole list cuts the kept rows off.
    #[test]
    fn a_filter_on_a_long_list_draws_the_rows_it_keeps() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(1_000, "table");
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &[],
        );
        assert!(
            drawn.texts().contains(&"table 0"),
            "without a filter the list starts at its first row"
        );

        explorer.filter = "table 99".to_owned();
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"table 99"),
            "the first row the filter keeps: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.texts().contains(&"table 999"),
            "the last row the filter keeps: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"table 0"),
            "a row the filter drops is not drawn"
        );
    }

    // the load condition of the card: one database answers with one query. A tree that still asks
    // per schema, or per kind, pays the server for every branch the user opens.
    #[test]
    fn opening_a_database_asks_once_and_its_branches_cost_nothing() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();

        let mut nodes = Vec::new();
        let mut drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        nodes.extend(asked(&drawn));
        answer(&mut explorer, &drawn);
        for header in ["Sales", "dbo"] {
            drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
            nodes.extend(asked(&drawn));
            drawn = frame(
                &mut explorer,
                &ctx,
                &favorites,
                click_at(drawn.center(header)),
            );
            nodes.extend(asked(&drawn));
            answer(&mut explorer, &drawn);
        }
        drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        nodes.extend(asked(&drawn));

        assert_eq!(
            nodes,
            [Node::Databases, contents()],
            "the database answers with its whole list; the branches under it are drawn from it"
        );
    }

    // the filter has to reach the schemas the user never opened: one that only narrows what is
    // already drawn leaves `pay.PayRun` unfindable in a database where `dbo` was opened first.
    #[test]
    fn the_filter_finds_a_table_in_a_schema_the_user_never_opened() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let rows = [
            object("dbo", "EmployeePayslip", ObjectKind::Table, Some(12)),
            object("hr", "Absence", ObjectKind::Table, Some(4)),
            object("pay", "PayRun", ObjectKind::Table, Some(7)),
        ];

        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &rows,
            &[],
        );
        let before: Vec<String> = drawn.texts().iter().map(|text| text.to_string()).collect();
        assert!(
            before.iter().any(|text| text == "hr"),
            "without a filter every schema of the database is drawn: {before:?}"
        );

        explorer.filter = "pay".to_owned();
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert_eq!(
            drawn.texts(),
            [
                "pay",
                "Sales",
                "Tables2",
                "Views0",
                "Procs0",
                "Fn0",
                "dbo (1)",
                "EmployeePayslip",
                "12",
                "pay (1)",
                "PayRun",
                "7",
            ],
            "the schemas with a hit show their count, the one without a hit is not drawn, and the \
             chips count what the filter keeps"
        );
        assert_eq!(
            drawn.highlights("EmployeePayslip"),
            ["Pay"],
            "the match inside the name is highlighted"
        );
        assert_eq!(
            drawn.highlights("PayRun"),
            ["Pay"],
            "and so is the match that starts it"
        );

        explorer.filter = String::new();
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        let after: Vec<String> = drawn.texts().iter().map(|text| text.to_string()).collect();
        assert_eq!(
            after, before,
            "clearing the filter restores the tree as it was"
        );
        assert!(
            drawn.highlights("EmployeePayslip").is_empty(),
            "and the highlight with it"
        );
    }

    // the count is a metadata figure the user scans down the column of rows: a table drawn without
    // it, a row drawn with a count the kind does not carry, or a count that spells out 1 300 000
    // breaks that scan, and so does a unit that turns at the wrong number of zeros.
    #[test]
    fn a_table_row_carries_its_row_count_weak_at_the_right_of_the_row() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let rows = [
            object("dbo", "Billions", ObjectKind::Table, Some(2_100_000_000)),
            object("dbo", "Empty", ObjectKind::Table, Some(0)),
            object("dbo", "Just", ObjectKind::Table, Some(1_000)),
            object("dbo", "Millions", ObjectKind::Table, Some(1_300_000)),
            object("dbo", "Nearly", ObjectKind::Table, Some(999)),
            object("dbo", "Rounding", ObjectKind::Table, Some(1_999)),
            object("dbo", "Thousands", ObjectKind::Table, Some(48_200)),
            object("dbo", "Uncounted", ObjectKind::Table, None),
            object("dbo", "RecentOrders", ObjectKind::View, Some(5)),
        ];

        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &rows,
            &[],
        );
        let weak = egui::Style::default().visuals.weak_text_color();
        for (name, count) in [("Millions", "1.3M"), ("Thousands", "48.2k"), ("Empty", "0")] {
            assert_eq!(
                drawn.parts(count),
                [(count.to_owned(), weak)],
                "{name} carries its count as weak text"
            );
            assert!(
                drawn.rect(count).right() > drawn.rect(name).right(),
                "{count} sits right of the name of its row: {:?}",
                drawn.texts()
            );
        }
        assert_eq!(
            counts_of(&drawn),
            ["2.1B", "0", "1.0k", "1.3M", "999", "1.9k", "48.2k"],
            "every table of the list carries its count, in the short form from 1 000 up, and \
             `Uncounted` has none to draw"
        );
        assert!(
            drawn.texts().contains(&"RecentOrders"),
            "the view of the schema is drawn in the same list as its tables: {:?}",
            drawn.texts()
        );
        assert_eq!(
            counts_of(&drawn),
            ["2.1B", "0", "1.0k", "1.3M", "999", "1.9k", "48.2k"],
            "and a view draws no count, even one the server did count"
        );
    }

    // a table's columns are drawn while the rows of their branch are out of the cache: a branch that
    // is not put back loses its other tables the moment one of them is expanded.
    #[test]
    fn expanding_a_table_keeps_the_other_tables_of_its_branch() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = vec![
            object("dbo", "Orders", ObjectKind::Table, None),
            object("dbo", "Invoices", ObjectKind::Table, None),
            object("dbo", "Shipments", ObjectKind::Table, None),
        ];
        let columns = vec![item("OrderId"), item("Customer"), item("Total")];
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &columns,
        );

        let arrow = arrow_of(&ctx, &drawn.rect("Orders"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        answer_with(&mut explorer, &drawn, &tables, &columns);
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"OrderId"),
            "the open table shows its columns: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.texts().contains(&"Invoices"),
            "the tables beside it are still drawn: {:?}",
            drawn.texts()
        );
    }

    // the columns of a table are a windowed list of their own: without the space of the columns it
    // leaves out, the last column of a wide table can never be reached.
    #[test]
    fn a_long_column_list_scrolls_to_its_last_column() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = vec![
            object("dbo", "Orders", ObjectKind::Table, None),
            object("dbo", "Invoices", ObjectKind::Table, None),
        ];
        let columns = named_items(1_000, "column");
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &columns,
        );

        let arrow = arrow_of(&ctx, &drawn.rect("Orders"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        answer_with(&mut explorer, &drawn, &tables, &columns);
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert!(
            !drawn.texts().contains(&"column 999"),
            "a column far below the viewport is not laid out"
        );
        let over_columns = drawn.center("column 0");

        frame(&mut explorer, &ctx, &favorites, wheel_to_end(over_columns));
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"column 999"),
            "scrolling reaches the last column: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"column 0"),
            "a column scrolled out above the viewport is not laid out"
        );
    }

    // the starred tables are a windowed list of their own: without the space of the rows it leaves
    // out, a scroll past the first screen of a database with many stars lands on the wrong table.
    #[test]
    fn a_long_starred_list_scrolls_to_its_later_tables() {
        let ctx = ctx_without_animation();
        let stars: Vec<TableRef> = (0..1_000)
            .map(|n| table_ref("dbo", &format!("star {n}")))
            .collect();
        let favorites = BTreeMap::from([("Sales".to_owned(), stars)]);
        let mut explorer = Explorer::new();
        tree_at_a_starred_table(&ctx, &mut explorer, &favorites);
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        let name = |n: usize| format!("{}star {n}", icons::STAR);
        let line = drawn.rect(&name(1)).top() - drawn.rect(&name(0)).top();
        let over_stars = drawn.center(&name(0));
        assert!(
            !drawn.texts().contains(&name(999).as_str()),
            "a starred table far below the viewport is not laid out"
        );

        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -500.0 * line),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut explorer,
            &ctx,
            &favorites,
            vec![egui::Event::PointerMoved(over_stars), wheel],
        );
        let mut drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        for _ in 0..200 {
            drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        }

        let first_star = drawn
            .texts()
            .iter()
            .filter_map(|text| text.strip_prefix(&format!("{}star ", icons::STAR)))
            .filter_map(|n| n.parse::<usize>().ok())
            .min();
        assert!(
            first_star.is_some_and(|n| (490..=500).contains(&n)),
            "500 lines down is about the 500th star: {:?}",
            drawn.texts()
        );
    }

    // an open table takes the lines of its columns: a window that counts it as one line puts the
    // tables below it at the wrong place, so scrolling past it lands on the wrong table.
    #[test]
    fn scrolling_past_an_open_table_lands_on_the_table_after_its_columns() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(40, "table");
        let columns = named_items(40, "column");
        // the tree lists the objects in the order it sorts them, not the order the test made them
        let mut order: Vec<String> = tables.iter().map(|t| t.name.clone()).collect();
        order.sort();
        let drawn = tree_at_rows(
            &ctx,
            &mut explorer,
            &favorites,
            &["Sales", "dbo"],
            &tables,
            &columns,
        );

        let line = drawn.rect("table 1").top() - drawn.rect("table 0").top();
        let arrow = arrow_of(&ctx, &drawn.rect("table 0"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        answer_with(&mut explorer, &drawn, &tables, &columns);
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        let over_columns = drawn.center("column 0");

        let past_the_columns = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -50.0 * line),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut explorer,
            &ctx,
            &favorites,
            vec![egui::Event::PointerMoved(over_columns), past_the_columns],
        );
        let mut drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        for _ in 0..60 {
            drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        }

        let first_table = drawn
            .texts()
            .iter()
            .filter_map(|text| order.iter().position(|name| name == text))
            .min();
        assert!(
            first_table.is_some_and(|at| (5..=12).contains(&at)),
            "a few tables below the 41 lines of the open table: {:?}",
            drawn.texts()
        );
    }

    // the filter is a hand-rolled matcher: matching only from the start, comparing one side's case
    // only, or giving up after a partial prefix match all pass a test that only tries one name.
    #[test]
    fn the_filter_matches_a_part_of_the_name_ignoring_case() {
        let mut explorer = Explorer::new();

        assert!(explorer.matches("Orders"), "no filter: everything stays");

        for filter in ["", "O", "Ord", "der", "rs", "eRs", "ORDERS", "orders"] {
            explorer.filter = filter.to_owned();
            assert!(explorer.matches("Orders"), "filter {filter:?}");
        }

        for filter in ["ordersx", "Order s", "rdersx", "ses", "x"] {
            explorer.filter = filter.to_owned();
            assert!(!explorer.matches("Orders"), "filter {filter:?}");
        }

        explorer.filter = "ab".to_owned();
        assert!(
            explorer.matches("aab"),
            "a partial prefix, then a real match"
        );
        explorer.filter = "ä".to_owned();
        assert!(explorer.matches("Ärger"), "a case-folded non-ASCII letter");
        explorer.filter = "日".to_owned();
        assert!(explorer.matches("a日b"), "a letter without case at all");
    }

    // a star belongs to one schema in one database: comparing the name alone stars sales.Orders
    // when only dbo.Orders is starred, and picks the wrong label for the context menu.
    #[test]
    fn a_favorite_is_a_schema_and_a_name_in_one_database() {
        let mut favorites: BTreeMap<String, Vec<TableRef>> = BTreeMap::new();
        favorites.insert(
            "Sales".to_owned(),
            vec![table_ref("dbo", "Orders"), table_ref("sales", "Lines")],
        );

        assert!(is_favorite(&favorites, "Sales", "dbo", "Orders"));
        assert!(is_favorite(&favorites, "Sales", "sales", "Lines"));
        assert!(!is_favorite(&favorites, "Sales", "sales", "Orders"));
        assert!(!is_favorite(&favorites, "master", "dbo", "Orders"));
        assert!(!is_favorite(&favorites, "Sales", "dbo", "Lines"));
    }

    // a part that is not bracketed, or a `]` that is not doubled, ends the quoted name and turns
    // the rest of the name into SQL.
    #[test]
    fn select_top_sql_quotes_every_part_of_the_name() {
        let table = TableRef {
            schema: "dbo".to_owned(),
            name: "Orders".to_owned(),
        };
        assert_eq!(
            select_top_sql("Sales", &table),
            "SELECT TOP (1000) * FROM [Sales].[dbo].[Orders];"
        );

        let table = TableRef {
            schema: "a]b".to_owned(),
            name: "c]d".to_owned(),
        };
        assert_eq!(
            select_top_sql("we]ird", &table),
            "SELECT TOP (1000) * FROM [we]]ird].[a]]b].[c]]d];"
        );
    }

    // `Copy name` hands the same name the tree shows to the clipboard: an unbracketed `]` there is
    // the same broken name the SELECT guards against.
    #[test]
    fn qualified_name_brackets_both_parts() {
        assert_eq!(qualified_name("dbo", "Orders"), "[dbo].[Orders]");
        assert_eq!(qualified_name("a]b", "c]d"), "[a]]b].[c]]d]");
    }

    // the name is the one-click way to a table's rows: a name that does not sense clicks, or one
    // whose click toggles the branch instead, leaves the user with columns where the rows should
    // be.
    #[test]
    fn a_click_on_a_table_name_asks_to_open_it() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

        // the columns are loaded and the branch closed again first: a toggle there asks for
        // nothing, so only the columns on screen give it away
        let arrow = arrow_of(&ctx, &drawn.rect("Orders"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        answer(&mut explorer, &drawn);
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"OrderId"),
            "the arrow opened the columns"
        );
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        assert!(
            !drawn.texts().contains(&"OrderId"),
            "the arrow closed them again"
        );

        let name = drawn.center("Orders");
        let clicked = frame(&mut explorer, &ctx, &favorites, click_at(name));
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert_eq!(
            opened(&clicked),
            [("Sales", "dbo", "Orders")],
            "one OpenTable with the parts of the clicked row"
        );
        assert!(
            clicked
                .actions
                .iter()
                .all(|action| matches!(action, ExplorerAction::OpenTable { .. })),
            "a click on the name asks for nothing else"
        );
        assert!(
            !drawn.texts().contains(&"OrderId"),
            "a click on the name does not open the columns"
        );
    }

    // the arrow is what shows a table's columns: a name that takes the whole row's click, or a
    // header that no longer senses its own arrow, leaves the columns never asked for.
    #[test]
    fn a_click_on_the_arrow_asks_for_the_columns() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

        let arrow = arrow_of(&ctx, &drawn.rect("Orders"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));

        assert_eq!(asked(&drawn), [columns_node("Sales", "dbo", "Orders")]);
        assert!(
            opened(&drawn).is_empty(),
            "a click on the arrow opens no table"
        );
    }

    // the state behind a table's arrow answers for what is open, and not the body: while a closing
    // table tweens shut its body is still drawn, and reading that back would snap the table open
    // again. The other tests of this tree draw without a tween, so they cannot see it.
    #[test]
    fn a_table_closed_while_its_tween_runs_stays_closed() {
        let ctx = egui::Context::default();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let mut look = Look::grouped();
        let tables = named(4, "table");
        let columns = named_items(4, "column");
        // egui tweens a branch open over a tenth of a second: a test that wants the rows under a
        // header runs frames of advancing time, answering what every one of them asks, before it
        // clicks them.
        // egui tweens a branch open over a tenth of a second and moves its own clock on every
        // frame: a test that wants the rows under a header runs enough frames, answering what each
        // of them asks, before it clicks them.
        let mut at = |explorer: &mut Explorer, events: Vec<egui::Event>| {
            let drawn = frame_tree(
                explorer,
                &ctx,
                &mut look,
                None,
                &favorites,
                &BTreeMap::new(),
                events,
            );
            answer_with(explorer, &drawn, &tables, &columns);
            drawn
        };

        at(&mut explorer, Vec::new());
        let mut drawn = at(&mut explorer, Vec::new());
        drawn = at(&mut explorer, click_at(drawn.center("Sales")));
        for _ in 0..6 {
            drawn = at(&mut explorer, Vec::new());
        }
        drawn = at(&mut explorer, click_at(drawn.center("dbo")));
        for _ in 0..6 {
            drawn = at(&mut explorer, Vec::new());
        }

        let arrow = arrow_of(&ctx, &drawn.rect("table 0"));
        drawn = at(&mut explorer, click_at(arrow));
        for _ in 0..6 {
            drawn = at(&mut explorer, Vec::new());
        }
        assert!(
            drawn.texts().contains(&"column 0"),
            "the open table shows its columns: {:?}",
            drawn.texts()
        );

        drawn = at(&mut explorer, click_at(arrow));
        for _ in 0..8 {
            drawn = at(&mut explorer, Vec::new());
        }
        assert!(
            !drawn.texts().contains(&"column 0"),
            "the table closes and stays closed: {:?}",
            drawn.texts()
        );
    }

    // a table whose columns failed is retried by its arrow, and by the toggle alone: wired to
    // another response of the new header it is never retried, or retried every frame its header
    // stays open.
    #[test]
    fn the_arrow_retries_a_failed_column_list_once() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

        let arrow = arrow_of(&ctx, &drawn.rect("Orders"));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        fail(&mut explorer, &drawn, "permission denied");

        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"permission denied"),
            "the failure is shown: {:?}",
            drawn.texts()
        );
        assert!(
            asked(&drawn).is_empty(),
            "a header that stays open asks for nothing"
        );

        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(arrow));
        assert_eq!(
            asked(&drawn),
            [columns_node("Sales", "dbo", "Orders")],
            "the toggle asks again"
        );
    }

    // a view reads rows like a table does: a shared arm that splits, or one that only lets tables
    // through, leaves views no way in but the context menu.
    #[test]
    fn a_click_on_a_view_name_asks_to_open_it() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

        let name = drawn.center("RecentOrders");
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(name));

        assert_eq!(opened(&drawn), [("Sales", "dbo", "RecentOrders")]);
    }

    // a starred table is a row drawn by a second site: a click that only works in the Tables branch
    // leaves the Favorites branch a label nothing happens on.
    #[test]
    fn a_click_on_a_starred_table_name_asks_to_open_it() {
        let ctx = ctx_without_animation();
        let mut favorites: BTreeMap<String, Vec<TableRef>> = BTreeMap::new();
        favorites.insert("Sales".to_owned(), vec![table_ref("sales", "Invoice")]);
        let mut explorer = Explorer::new();
        let drawn = tree_at_a_starred_table(&ctx, &mut explorer, &favorites);

        // a starred row paints its star in front of the name, in one label
        let name = drawn.center(&format!("{}Invoice", icons::STAR));
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(name));

        assert_eq!(opened(&drawn), [("Sales", "sales", "Invoice")]);
    }

    // the menu is where the SELECT, the star and the source live now that a click opens the rows:
    // a menu hung on the wrong response of the new header stops opening on a right click.
    #[test]
    fn right_clicking_a_table_row_opens_its_menu() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

        let name = drawn.center("Orders");
        frame(&mut explorer, &ctx, &favorites, right_click_at(name));
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        for entry in [
            "Select top 1000",
            &format!("{} Copy name", icons::COPY),
            &format!("{} {FAVORITE}", icons::STAR),
            SCRIPT_DEFINITION,
        ] {
            assert!(
                drawn.texts().contains(&entry),
                "{entry}: {:?}",
                drawn.texts()
            );
        }
    }

    // a tree in which every kind of node looks alike says nothing at a glance: whether a row is a
    // table, a view or a procedure, and whether a name is a database or a schema, is told by the
    // glyph in front of it and the colour that glyph is drawn in.
    #[test]
    fn every_node_kind_carries_its_glyph_in_its_colour() {
        let favorites = BTreeMap::new();
        for (kind, glyph, tone) in [
            (ObjectKind::Table, icons::TABLE, Tone::Ident),
            (ObjectKind::View, icons::EYE, Tone::Key),
            (ObjectKind::Procedure, icons::TERMINAL, Tone::Str),
            (ObjectKind::Function, icons::FUNCTION, Tone::Number),
        ] {
            let ctx = ctx_without_animation();
            let text = ctx.style_of(egui::Theme::Dark).visuals.text_color();
            let mut explorer = Explorer::new();
            let mut look = Look::grouped();
            look.kinds = std::array::from_fn(|at| at == kind_index(kind));
            let rows = [object("dbo", "Orders", kind, None)];
            let drawn = tree_at_rows_look(
                &ctx,
                &mut explorer,
                &mut look,
                &favorites,
                &["Sales", "dbo"],
                &rows,
                &[],
            );

            for (name, mark, mark_tone) in [
                ("Sales", icons::DATABASE, Tone::Keyword),
                ("dbo", icons::FOLDER_SIMPLE, Tone::Variable),
                ("Orders", glyph, tone),
            ] {
                assert_eq!(
                    drawn.parts(name),
                    [
                        (mark.to_owned(), theme::tone_color(mark_tone)),
                        (name.to_owned(), text),
                    ],
                    "the {name} row of a {kind:?} list: {:?}",
                    drawn.texts()
                );
            }
        }
    }

    // the star of a starred table has to come before its kind glyph, and only the glyph may carry
    // the colour of the kind: a star behind the glyph, or a name drawn in that colour, no longer
    // reads as `this table is starred`.
    #[test]
    fn a_starred_table_row_reads_its_star_then_its_glyph_then_its_name() {
        let mut favorites: BTreeMap<String, Vec<TableRef>> = BTreeMap::new();
        favorites.insert("Sales".to_owned(), vec![table_ref("dbo", "Orders")]);
        let ctx = ctx_without_animation();
        let style = ctx.style_of(egui::Theme::Dark);
        let mut explorer = Explorer::new();
        let drawn = tree_at_a_starred_table(&ctx, &mut explorer, &favorites);

        assert_eq!(
            drawn.parts(&format!("{}Orders", icons::STAR)),
            [
                (icons::STAR.to_owned(), style.visuals.selection.stroke.color),
                (icons::TABLE.to_owned(), theme::tone_color(Tone::Ident)),
                ("Orders".to_owned(), style.visuals.text_color()),
            ],
            "the starred row under {FAVORITES}: {:?}",
            drawn.texts()
        );
    }

    // the database queries run in has to stand out among the databases of the server while its
    // glyph keeps the colour of its kind: one colour over the whole label, or a name that is never
    // strong, leaves the user guessing which database a statement runs against.
    #[test]
    fn the_current_database_is_drawn_strong_and_keeps_the_colour_of_its_glyph() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        answer(&mut explorer, &drawn);
        let drawn = frame_with(&mut explorer, &ctx, Some("Sales"), &favorites, Vec::new());
        let style = ctx.style_of(egui::Theme::Dark);

        assert_eq!(
            drawn.parts("Sales"),
            [
                (icons::DATABASE.to_owned(), theme::tone_color(Tone::Keyword)),
                ("Sales".to_owned(), style.visuals.strong_text_color()),
            ],
            "the database queries run in: {:?}",
            drawn.texts()
        );
    }

    /// Answers every catalog query `drawn` asked for: one database `Sales`, `schemas` as its
    /// schemas, and nothing under any branch of a schema.
    /// One table per schema name, so the contents list holds that schema.
    fn one_table_each(names: &[&str]) -> Vec<DbObject> {
        names
            .iter()
            .map(|name| object(name, "Ledger", ObjectKind::Table, None))
            .collect()
    }

    /// The database `Sales` opened, with `schemas` as its contents and `marks` as what the user
    /// marked of its schemas, and the frame that draws them.
    fn tree_with_schemas(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        marks: &BTreeMap<String, BTreeMap<String, SchemaMark>>,
        schemas: &[DbObject],
    ) -> Drawn {
        let mut drawn = frame_marked(explorer, ctx, None, &BTreeMap::new(), marks, Vec::new());
        answer_with(explorer, &drawn, schemas, &[]);
        drawn = frame_marked(explorer, ctx, None, &BTreeMap::new(), marks, Vec::new());
        let database = drawn.center("Sales");
        drawn = frame_marked(
            explorer,
            ctx,
            None,
            &BTreeMap::new(),
            marks,
            click_at(database),
        );
        answer_with(explorer, &drawn, schemas, &[]);
        frame_marked(explorer, ctx, None, &BTreeMap::new(), marks, Vec::new())
    }

    /// The tree of `Sales` opened down to its `FAVORITES` branch, with `stars` starred, `marks`
    /// marked and `schemas` as its contents, and the frame that draws the starred rows.
    fn tree_at_starred(
        ctx: &egui::Context,
        explorer: &mut Explorer,
        stars: &BTreeMap<String, Vec<TableRef>>,
        marks: &BTreeMap<String, BTreeMap<String, SchemaMark>>,
        schemas: &[DbObject],
    ) -> Drawn {
        let mut drawn = frame_marked(explorer, ctx, None, stars, marks, Vec::new());
        answer_with(explorer, &drawn, schemas, &[]);
        drawn = frame_marked(explorer, ctx, None, stars, marks, Vec::new());
        let database = drawn.center("Sales");
        drawn = frame_marked(explorer, ctx, None, stars, marks, click_at(database));
        answer_with(explorer, &drawn, schemas, &[]);
        drawn = frame_marked(explorer, ctx, None, stars, marks, Vec::new());
        let starred = drawn.center(&format!("{} {FAVORITES}", icons::STAR));
        frame_marked(explorer, ctx, None, stars, marks, click_at(starred))
    }

    /// The header of the branch of marked schemas, `n` of them.
    fn branch(header: &str, n: usize) -> String {
        format!("{header} ({n})")
    }

    /// The `SetSchemaMark`s of a frame, by the parts they carry.
    fn marks_asked(drawn: &Drawn) -> Vec<(&str, &str, Option<SchemaMark>)> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::SetSchemaMark {
                    database,
                    schema,
                    mark,
                } => Some((database.as_str(), schema.as_str(), *mark)),
                _ => None,
            })
            .collect()
    }

    /// The `NewQuery`s of a frame, by the parts they carry.
    fn queries_asked(drawn: &Drawn) -> Vec<(&str, Option<&str>, Option<&str>)> {
        drawn
            .actions
            .iter()
            .filter_map(|action| match action {
                ExplorerAction::NewQuery {
                    database,
                    schema,
                    table,
                } => Some((database.as_str(), schema.as_deref(), table.as_deref())),
                _ => None,
            })
            .collect()
    }

    // a schema the user hid has to be out of the way and still reachable: drawn among the others it
    // costs the same hunt as before, and a branch that will not open loses it for good.
    #[test]
    fn a_hidden_schema_waits_under_a_collapsed_hidden_branch() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)]),
        )]);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(
            &ctx,
            &mut explorer,
            &marks,
            &one_table_each(&["audit", "dbo"]),
        );

        assert!(
            drawn.texts().contains(&"dbo"),
            "the schema nobody hid stays in the list: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"audit"),
            "the hidden one is not drawn among them: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn
                .texts()
                .iter()
                .any(|text| text.starts_with(OTHER_SCHEMAS)),
            "without a favourite schema the rest stay plain: {:?}",
            drawn.texts()
        );

        let hidden = drawn.center(&branch(HIDDEN_SCHEMAS, 1));
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(hidden),
        );

        let style = ctx.style_of(egui::Theme::Dark);
        assert_eq!(
            drawn.parts("audit"),
            [
                (
                    icons::FOLDER_SIMPLE.to_owned(),
                    theme::tone_color(Tone::Variable),
                ),
                ("audit".to_owned(), style.visuals.weak_text_color()),
            ],
            "opened, its row keeps the glyph and tone of a schema and is drawn weak: {:?}",
            drawn.texts()
        );
    }

    // one starred schema may not cost the others their place in the tree: the rest have to move out
    // of its way without disappearing, and without a favourite no branch is in their way at all.
    #[test]
    fn a_favourite_schema_is_first_with_its_star_and_the_rest_move_under_a_branch() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("sales".to_owned(), SchemaMark::Favorite)]),
        )]);
        let mut explorer = Explorer::new();
        let schemas = one_table_each(&["dbo", "sales", "staging"]);
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &schemas);

        let style = ctx.style_of(egui::Theme::Dark);
        let favorite = format!("{}sales", icons::STAR);
        assert_eq!(
            drawn.parts(&favorite),
            [
                (icons::STAR.to_owned(), style.visuals.selection.stroke.color),
                (
                    icons::FOLDER_SIMPLE.to_owned(),
                    theme::tone_color(Tone::Variable),
                ),
                ("sales".to_owned(), style.visuals.text_color()),
            ],
            "the favourite carries its star before its glyph: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"dbo") && !drawn.texts().contains(&"staging"),
            "the others wait under a collapsed branch: {:?}",
            drawn.texts()
        );

        let other = drawn.center(&branch(OTHER_SCHEMAS, 2));
        assert!(
            other.y > drawn.center(&favorite).y,
            "the favourite comes first: {:?}",
            drawn.texts()
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(other),
        );
        assert!(
            drawn.texts().contains(&"dbo") && drawn.texts().contains(&"staging"),
            "opening the branch shows every one of them: {:?}",
            drawn.texts()
        );
    }

    // the three branches have a fixed order, and a mark belongs to one database: `Hidden` above
    // `Other schemas` puts what the user hides in the way of the rest, and a lookup that drops the
    // database hides `staging` here because another database hid it.
    #[test]
    fn hidden_schemas_sit_below_the_other_schemas() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([
            (
                "Sales".to_owned(),
                BTreeMap::from([
                    ("audit".to_owned(), SchemaMark::Hidden),
                    ("sales".to_owned(), SchemaMark::Favorite),
                ]),
            ),
            (
                "Northwind".to_owned(),
                BTreeMap::from([("staging".to_owned(), SchemaMark::Hidden)]),
            ),
        ]);
        let mut explorer = Explorer::new();
        let schemas = one_table_each(&["audit", "sales", "staging"]);
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &schemas);

        let favorite = format!("{}sales", icons::STAR);
        let other = drawn.center(&branch(OTHER_SCHEMAS, 1));
        let hidden = drawn.center(&branch(HIDDEN_SCHEMAS, 1));
        assert!(
            other.y > drawn.center(&favorite).y,
            "the favourite above the branches: {:?}",
            drawn.texts()
        );
        assert!(
            hidden.y > other.y,
            "`{HIDDEN_SCHEMAS}` below `{OTHER_SCHEMAS}`: {:?}",
            drawn.texts()
        );

        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(other),
        );
        assert!(
            drawn.texts().contains(&"staging"),
            "a mark of another database hides nothing here: {:?}",
            drawn.texts()
        );
    }

    // a database whose every schema is marked has no leftovers to gather: without the guard the tree
    // draws an `Other schemas (0)` header that opens on nothing.
    #[test]
    fn a_database_without_unmarked_schemas_gets_no_other_schemas_branch() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([
                ("audit".to_owned(), SchemaMark::Hidden),
                ("sales".to_owned(), SchemaMark::Favorite),
            ]),
        )]);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(
            &ctx,
            &mut explorer,
            &marks,
            &one_table_each(&["audit", "sales"]),
        );

        assert!(
            !drawn
                .texts()
                .iter()
                .any(|text| text.starts_with(OTHER_SCHEMAS)),
            "no branch of nothing: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.texts().contains(&branch(HIDDEN_SCHEMAS, 1).as_str()),
            "the hidden branch is still drawn: {:?}",
            drawn.texts()
        );
    }

    // the favourite mark is set from the same menu: an entry that asks for the wrong mark, or a
    // `Remove favorite` that re-marks instead of removing, leaves a schema out of first place.
    #[test]
    fn the_schema_menu_marks_a_schema_favourite_and_removes_it() {
        let ctx = ctx_without_animation();
        let schemas = one_table_each(&["audit", "dbo"]);
        let favorite_entry = format!("{} {FAVORITE_SCHEMA}", icons::STAR);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &BTreeMap::new(), &schemas);

        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            right_click_at(drawn.center("dbo")),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            Vec::new(),
        );
        let favorite = drawn.center(&favorite_entry);
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            click_at(favorite),
        );
        assert_eq!(
            marks_asked(&drawn),
            [("Sales", "dbo", Some(SchemaMark::Favorite))],
            "Favorite schema asks for the favourite mark"
        );

        // A context of its own: the menu the first half opened is still on the screen of the old one.
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("dbo".to_owned(), SchemaMark::Favorite)]),
        )]);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &schemas);

        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            right_click_at(drawn.center(&format!("{}dbo", icons::STAR))),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        assert!(
            !drawn.texts().contains(&favorite_entry.as_str()),
            "a favourite is not made a favourite a second time: {:?}",
            drawn.texts()
        );

        let remove = drawn.center(UNSTAR);
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(remove),
        );
        assert_eq!(
            marks_asked(&drawn),
            [("Sales", "dbo", None)],
            "Remove favorite asks to remove the mark"
        );
    }

    // the mark is set from the schema's own menu: an entry that asks for the wrong mark, or a menu
    // that never opens on a schema row, leaves a hidden schema hidden for good.
    #[test]
    fn the_schema_menu_marks_a_schema_hidden_and_back() {
        let ctx = ctx_without_animation();
        let schemas = one_table_each(&["audit", "dbo"]);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &BTreeMap::new(), &schemas);

        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            right_click_at(drawn.center("audit")),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            Vec::new(),
        );
        for entry in [&format!("{} {FAVORITE_SCHEMA}", icons::STAR), HIDE_SCHEMA] {
            assert!(
                drawn.texts().contains(&entry),
                "{entry}: {:?}",
                drawn.texts()
            );
        }

        let hide = drawn.center(HIDE_SCHEMA);
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            click_at(hide),
        );
        assert_eq!(
            marks_asked(&drawn),
            [("Sales", "audit", Some(SchemaMark::Hidden))],
            "Hide schema asks for the hidden mark"
        );

        // A context of its own: the menu the first half opened is still on the screen of the old one.
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)]),
        )]);
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &schemas);
        let hidden = drawn.center(&branch(HIDDEN_SCHEMAS, 1));
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(hidden),
        );

        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            right_click_at(drawn.center("audit")),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        assert!(
            !drawn.texts().contains(&HIDE_SCHEMA),
            "a hidden schema is not hidden a second time: {:?}",
            drawn.texts()
        );

        let unhide = drawn.center(UNHIDE_SCHEMA);
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(unhide),
        );
        assert_eq!(
            marks_asked(&drawn),
            [("Sales", "audit", None)],
            "Unhide schema asks to remove the mark"
        );
    }

    // hiding a schema moves its own row, not the tables starred in it: a Favorites branch drawn from
    // the visible schemas drops the tables the user starred.
    #[test]
    fn a_starred_table_of_a_hidden_schema_still_shows_under_favorites() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)]),
        )]);
        let stars = BTreeMap::from([("Sales".to_owned(), vec![table_ref("audit", "Ledger")])]);
        let mut explorer = Explorer::new();
        let drawn = tree_at_starred(
            &ctx,
            &mut explorer,
            &stars,
            &marks,
            &one_table_each(&["audit"]),
        );

        assert!(
            drawn
                .texts()
                .contains(&format!("{}Ledger", icons::STAR).as_str()),
            "the starred table of a hidden schema stays under {FAVORITES}: {:?}",
            drawn.texts()
        );
    }

    /// The rows this frame painted named `wanted`, in the order it painted them: the filter box
    /// paints the text typed into it, which is no row.
    fn row_rects(drawn: &Drawn, wanted: &str) -> Vec<egui::Rect> {
        drawn
            .painted
            .iter()
            .filter(|painted| painted.name == wanted)
            .map(|painted| painted.rect)
            .collect()
    }

    // the filter box narrows what is drawn, not where a schema sits: a hidden schema that matches
    // the filter while its branch is closed would surface among the visible ones.
    #[test]
    fn the_filter_box_leaves_a_schema_in_its_branch() {
        let ctx = ctx_without_animation();
        let marks = BTreeMap::from([(
            "Sales".to_owned(),
            BTreeMap::from([("audit".to_owned(), SchemaMark::Hidden)]),
        )]);
        let mut explorer = Explorer::new();
        tree_with_schemas(
            &ctx,
            &mut explorer,
            &marks,
            &one_table_each(&["audit", "dbo"]),
        );

        explorer.filter = "audit".to_owned();
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        assert_eq!(
            row_rects(&drawn, "audit").len(),
            1,
            "only the filter box itself says audit: {:?}",
            drawn.texts()
        );

        let rows = row_rects(&drawn, "audit (1)");
        assert!(
            rows.is_empty(),
            "a hidden schema stays in its branch while that branch is closed: {:?}",
            drawn.texts()
        );

        let hidden = drawn.center(&branch(HIDDEN_SCHEMAS, 1));
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            click_at(hidden),
        );
        let rows = row_rects(&drawn, "audit (1)");
        assert_eq!(
            rows.len(),
            1,
            "opened, its one hit is drawn beside its count: {:?}",
            drawn.texts()
        );
        assert!(
            rows[0].top() > drawn.rect(&branch(HIDDEN_SCHEMAS, 1)).top(),
            "and the row comes back under its own branch: {:?}",
            drawn.texts()
        );
    }

    // a query of one's own starts where the user is looking: an entry missing from one kind of row,
    // or one that names the wrong database or schema, opens a tab that runs somewhere else.
    #[test]
    fn new_query_asks_for_the_database_schema_or_table_of_its_row() {
        let favorites = BTreeMap::new();
        for (row, next, asked) in [
            ("Sales", "Use database", ("Sales", None, None)),
            (
                "dbo",
                &format!("{} {FAVORITE_SCHEMA}", icons::STAR)[..],
                ("Sales", Some("dbo"), None),
            ),
            (
                "Orders",
                "Select top 1000",
                ("Sales", Some("dbo"), Some("Orders")),
            ),
        ] {
            let ctx = ctx_without_animation();
            let mut explorer = Explorer::new();
            let drawn = tree_at(&ctx, &mut explorer, &favorites, &["Sales", "dbo"]);

            frame(
                &mut explorer,
                &ctx,
                &favorites,
                right_click_at(drawn.center(row)),
            );
            let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
            assert!(
                drawn.texts().contains(&NEW_QUERY),
                "{row} offers {NEW_QUERY}: {:?}",
                drawn.texts()
            );
            assert!(
                drawn.rect(NEW_QUERY).top() < drawn.rect(next).top(),
                "{NEW_QUERY} is the first entry of the {row} menu: {:?}",
                drawn.texts()
            );

            let drawn = frame(
                &mut explorer,
                &ctx,
                &favorites,
                click_at(drawn.center(NEW_QUERY)),
            );
            assert_eq!(queries_asked(&drawn), [asked], "the {row} row");
        }
    }

    // the kind branch rows are gone: a tree that still draws a `Tables` header, or lists kinds its
    // chips do not light, costs the user the row per kind per schema the card removes, or shows
    // kinds they turned off.
    #[test]
    fn the_grouped_view_lists_the_kinds_its_chips_light_under_every_open_schema() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::grouped();
        let mut explorer = Explorer::new();

        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &two_schemas(),
            &[],
        );

        let rows: Vec<&str> = drawn
            .texts()
            .into_iter()
            .filter(|text| !text.is_empty())
            .collect();
        assert_eq!(
            rows,
            [
                "filter objects",
                "Sales",
                "Tables2",
                "Views2",
                "Procs1",
                "Fn1",
                "dbo",
                "Orders",
                "RecentOrders",
                "hr",
            ],
            "the chips count the whole database, the open schema lists its tables then its views in \
             one list with no header between them, and the kinds its chips leave dark are missing: \
             {:?}",
            drawn.texts()
        );

        let procs = drawn.center("Procs1");
        frame_look(&mut explorer, &ctx, &mut look, &favorites, click_at(procs));
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"new_order"),
            "lighting the Procs chip adds the procedures to the same list: {:?}",
            drawn.texts()
        );
    }

    // a schema's chips belong to its own row: chips that light kinds for the whole database, or a
    // row that offers a kind it holds none of, list objects the user never asked for.
    #[test]
    fn the_filtered_view_lights_kinds_on_the_row_of_its_own_schema() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::filtered();
        let mut explorer = Explorer::new();
        let rows = [
            object("dbo", "Orders", ObjectKind::Table, None),
            object("dbo", "Invoices", ObjectKind::Table, None),
            object("dbo", "RecentOrders", ObjectKind::View, None),
            object("dbo", "new_order", ObjectKind::Procedure, None),
            object("hr", "Absence", ObjectKind::Table, None),
            object("hr", "AbsenceDays", ObjectKind::View, None),
            object("hr", "AbsenceLeft", ObjectKind::View, None),
        ];

        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo", "hr"],
            &rows,
            &[],
        );

        assert_eq!(
            chips_of_row(&drawn, "dbo"),
            [
                (ObjectKind::Procedure, "1".to_owned()),
                (ObjectKind::View, "1".to_owned()),
                (ObjectKind::Table, "2".to_owned()),
            ],
            "the dbo row carries a chip per kind it holds, counting its own objects"
        );
        assert_eq!(
            chips_of_row(&drawn, "hr"),
            [
                (ObjectKind::View, "2".to_owned()),
                (ObjectKind::Table, "1".to_owned()),
            ],
            "and the hr row carries none for the kinds it holds none of"
        );

        let tables: Vec<&str> = ["Orders", "Invoices", "Absence"]
            .into_iter()
            .filter(|name| drawn.texts().contains(name))
            .collect();
        assert_eq!(
            tables,
            ["Orders", "Invoices", "Absence"],
            "an opened schema lists tables and nothing else: {:?}",
            drawn.texts()
        );
        for name in ["RecentOrders", "new_order", "AbsenceDays"] {
            assert!(
                !drawn.texts().contains(&name),
                "{name} waits for its chip: {:?}",
                drawn.texts()
            );
        }

        let views = chip_on(&drawn, "dbo", ObjectKind::View, "1");
        frame_look(
            &mut explorer,
            &ctx,
            &mut look,
            &favorites,
            click_at(views.center()),
        );
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"RecentOrders"),
            "the Views chip of dbo lights dbo: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"AbsenceDays"),
            "and not the views of hr: {:?}",
            drawn.texts()
        );
    }

    // a chip that counts the whole database while a filter runs, or one drawn as strong as a chip
    // with hits, tells the user there is something to open where the filter left nothing.
    #[test]
    fn a_filter_leaves_only_hits_and_draws_an_emptied_chip_weak() {
        let weak = egui::Context::default()
            .style_of(egui::Theme::Dark)
            .visuals
            .weak_text_color();
        for view in TreeView::ALL {
            let ctx = ctx_without_animation();
            let favorites = BTreeMap::new();
            let mut look = match view {
                TreeView::Grouped => Look::grouped(),
                TreeView::Filtered => Look::filtered(),
            };
            let mut explorer = Explorer::new();
            let drawn = tree_at_rows_look(
                &ctx,
                &mut explorer,
                &mut look,
                &favorites,
                &["Sales", "dbo"],
                &two_schemas(),
                &[],
            );
            // the filtered view lights kinds per schema row: light the views of `dbo` there, where
            // the grouped view already lights them on the row above the database
            if view == TreeView::Filtered {
                let views = chip_on(&drawn, "dbo", ObjectKind::View, "1");
                frame_look(
                    &mut explorer,
                    &ctx,
                    &mut look,
                    &favorites,
                    click_at(views.center()),
                );
            }

            explorer.filter = "Recent".to_owned();
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());

            assert!(
                drawn.texts().contains(&"RecentOrders"),
                "the hit is drawn in the {view:?} view: {:?}",
                drawn.texts()
            );
            for name in ["Orders", "new_order", "total"] {
                assert!(
                    !drawn.texts().contains(&name),
                    "{name} misses the filter in the {view:?} view: {:?}",
                    drawn.texts()
                );
            }

            let emptied = chip_parts(&drawn, ObjectKind::Table, "0");
            assert!(
                emptied.iter().all(|(_, color)| *color == weak),
                "the chip of a kind the filter emptied is drawn weak: {emptied:?}"
            );
            let kept = chip_parts(&drawn, ObjectKind::View, "1");
            assert_eq!(
                kept[0].1,
                theme::tone_color(Tone::Key),
                "a chip with hits still reads in the colour of its kind: {kept:?}"
            );
        }
    }

    // the view is one choice for the app, taken from the row the user is looking at: an entry
    // missing from one of the four menus, or one that asks for another view than it names, leaves
    // the user hunting through menus for the setting they can see.
    #[test]
    fn the_view_options_menu_picks_the_view_of_every_row() {
        for (row, before) in [
            ("Sales", CONFIRM_WRITES),
            ("dbo", HIDE_SCHEMA),
            ("Orders", SCRIPT_AS),
            ("RecentOrders", SCRIPT_AS),
        ] {
            let ctx = ctx_without_animation();
            let favorites = BTreeMap::new();
            let mut look = Look::grouped();
            let mut explorer = Explorer::new();
            let drawn = tree_at_rows_look(
                &ctx,
                &mut explorer,
                &mut look,
                &favorites,
                &["Sales", "dbo"],
                &two_schemas(),
                &[],
            );

            frame_look(
                &mut explorer,
                &ctx,
                &mut look,
                &favorites,
                right_click_at(drawn.center(row)),
            );
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
            assert!(
                drawn.texts().contains(&VIEW_OPTIONS),
                "the {row} row offers {VIEW_OPTIONS}: {:?}",
                drawn.texts()
            );
            assert!(
                drawn.rect(VIEW_OPTIONS).top() > drawn.rect(before).top(),
                "{VIEW_OPTIONS} is the last entry of the {row} menu: {:?}",
                drawn.texts()
            );

            frame_look(
                &mut explorer,
                &ctx,
                &mut look,
                &favorites,
                click_at(drawn.center(VIEW_OPTIONS)),
            );
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
            for entry in [TreeView::Grouped.entry(), TreeView::Filtered.entry()] {
                assert!(
                    drawn.texts().contains(&entry),
                    "the {VIEW_OPTIONS} submenu offers {entry}: {:?}",
                    drawn.texts()
                );
            }

            let picked = drawn.center(TreeView::Filtered.entry());
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, click_at(picked));
            assert_eq!(
                views_asked(&drawn),
                [TreeView::Filtered],
                "the {row} row asks for the view its entry names"
            );
        }
    }

    // a procedure and a function are rows of the same list now: a row that lost its menu, or a menu
    // that lost its entries, leaves the source of an object out of reach.
    #[test]
    fn a_procedure_or_function_row_keeps_its_script_menu() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::grouped();
        look.kinds = [false, false, true, true];
        let mut explorer = Explorer::new();
        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &two_schemas(),
            &[],
        );

        for (row, entries) in [
            ("new_order", &[SCRIPT_DEFINITION, SCRIPT_AS][..]),
            ("total", &[SCRIPT_DEFINITION][..]),
        ] {
            frame_look(
                &mut explorer,
                &ctx,
                &mut look,
                &favorites,
                right_click_at(drawn.center(row)),
            );
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
            for entry in entries {
                assert!(
                    drawn.texts().contains(entry),
                    "the {row} row offers {entry}: {:?}",
                    drawn.texts()
                );
            }

            let asked = drawn.center(SCRIPT_DEFINITION);
            let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, click_at(asked));
            assert_eq!(
                defined(&drawn),
                [("Sales", "dbo", row)],
                "and its {SCRIPT_DEFINITION} names the row it was opened on"
            );
        }
    }

    // a procedure and a function have no arrow but cost what a table row costs: a list whose rows
    // are not one height is scrolled to the wrong place, and its window lands on other rows.
    #[test]
    fn every_row_of_a_mixed_list_is_as_tall_as_a_branch_row() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::grouped();
        look.kinds = [true; KIND_COUNT];
        let mut explorer = Explorer::new();
        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &two_schemas(),
            &[],
        );

        let tables = drawn.rect("RecentOrders").top() - drawn.rect("Orders").top();
        let leaves = drawn.rect("total").top() - drawn.rect("new_order").top();
        assert!(
            (leaves - tables).abs() < 0.5,
            "a procedure and a function sit as far apart as two tables: {tables} vs {leaves}"
        );
    }

    // the quick search found the object, the tree has to show it: without the branches opening the
    // row stays under a closed schema, and without the jump it stays below the fold of a long list.
    #[test]
    fn a_revealed_row_is_opened_scrolled_to_and_lit() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(1_000, "table");
        let drawn = tree_at_rows(&ctx, &mut explorer, &favorites, &["Sales"], &tables, &[]);
        assert!(
            !drawn.texts().contains(&"table 999"),
            "the row is under a closed schema before it is revealed"
        );

        explorer.reveal("Sales", "dbo", ObjectKind::Table, "table 999", None);
        // the frame of the ask opens the branch; egui lands a scroll target two frames later.
        frame(&mut explorer, &ctx, &favorites, Vec::new());
        frame(&mut explorer, &ctx, &favorites, Vec::new());
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"table 999"),
            "the revealed row is on screen: {:?}",
            drawn.texts()
        );
        let lit = ctx
            .global_style()
            .visuals
            .selection
            .stroke
            .color
            .gamma_multiply(0.35);
        assert!(drawn.lit_in("table 999", lit), "and lit");
    }

    // the light says `here`, not `always`: a row that stays lit keeps pointing at one object while
    // the user moved on, and repaints the tree for nothing.
    #[test]
    fn the_light_of_a_revealed_row_fades() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::grouped();
        let mut explorer = Explorer::new();
        let tables = named(1_000, "table");
        tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales"],
            &tables,
            &[],
        );

        explorer.reveal("Sales", "dbo", ObjectKind::Table, "table 999", None);
        frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        let lit = ctx
            .global_style()
            .visuals
            .selection
            .stroke
            .color
            .gamma_multiply(0.35);
        assert!(
            drawn.lit_in("table 999", lit),
            "the row is lit when it is found"
        );

        look.now_ms = LIT_MS;
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        assert!(
            !drawn.lit_in("table 999", lit),
            "the light is gone once its two seconds passed"
        );
    }

    // in the filtered view a schema lists only what its own chips light: revealing a view under a
    // schema that lights tables alone scrolls to a row that is never drawn.
    #[test]
    fn a_revealed_row_lights_the_kind_its_schema_has_to_list() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::filtered();
        let mut explorer = Explorer::new();
        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &two_schemas(),
            &[],
        );
        assert!(
            !drawn.texts().contains(&"RecentOrders"),
            "a filtered schema lists its tables until its chips say otherwise: {:?}",
            drawn.texts()
        );

        explorer.reveal("Sales", "dbo", ObjectKind::View, "RecentOrders", None);
        frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());

        assert!(
            drawn.texts().contains(&"RecentOrders"),
            "the revealed view is listed: {:?}",
            drawn.texts()
        );
        assert!(
            chips_of_row(&drawn, "dbo")
                .iter()
                .any(|(kind, _)| *kind == ObjectKind::View),
            "the Views chip of `dbo` is lit"
        );
    }

    // a revealed schema can wait in the `Other schemas` group: with that header closed the row the
    // reveal came for is never drawn, and the wish never lands.
    #[test]
    fn a_revealed_schema_opens_the_group_it_waits_in() {
        let ctx = ctx_without_animation();
        let mut marks: BTreeMap<String, BTreeMap<String, SchemaMark>> = BTreeMap::new();
        marks.insert(
            "Sales".to_owned(),
            [("dbo".to_owned(), SchemaMark::Favorite)]
                .into_iter()
                .collect(),
        );
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &two_schemas());
        assert!(
            drawn
                .texts()
                .iter()
                .any(|text| text.starts_with(OTHER_SCHEMAS))
                && !drawn.texts().contains(&"Absence"),
            "`hr` waits in a closed group: {:?}",
            drawn.texts()
        );

        explorer.reveal("Sales", "hr", ObjectKind::Table, "Absence", None);
        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        assert!(
            drawn.texts().contains(&"Absence"),
            "the revealed schema is opened where it sits: {:?}",
            drawn.texts()
        );
    }

    // the grouped view lists kinds on the database's own chip row: a reveal whose kind is switched
    // off there has to light it, or the row it came for stays unlisted.
    #[test]
    fn a_revealed_row_lights_the_kind_the_grouped_view_lists() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::grouped();
        // the user lists tables of `Sales` and no views
        look.kinds[kind_index(ObjectKind::View)] = false;
        let mut explorer = Explorer::new();
        let mut rows = named(2, "table");
        rows.push(object("dbo", "vw_total", ObjectKind::View, None));
        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &rows,
            &[],
        );
        assert!(drawn.texts().contains(&"table 0"));
        assert!(
            !drawn.texts().contains(&"vw_total"),
            "the Views chip of `Sales` is off: {:?}",
            drawn.texts()
        );

        explorer.reveal("Sales", "dbo", ObjectKind::View, "vw_total", None);
        frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"vw_total"),
            "the reveal lights the Views chip it needs: {:?}",
            drawn.texts()
        );
    }

    // the filtered view lights tables by default, but a chip the user switched off has to light for a
    // reveal too: the row asked for is otherwise hidden behind that choice.
    #[test]
    fn a_revealed_table_lights_the_tables_chip_of_its_schema() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut look = Look::filtered();
        let mut explorer = Explorer::new();
        let rows = named(2, "table");
        let drawn = tree_at_rows_look(
            &ctx,
            &mut explorer,
            &mut look,
            &favorites,
            &["Sales", "dbo"],
            &rows,
            &[],
        );
        assert!(drawn.texts().contains(&"table 0"));
        // the user switches the Tables chip of `dbo` off
        let chip = chip_on(&drawn, "dbo", ObjectKind::Table, "2");
        let drawn = frame_look(
            &mut explorer,
            &ctx,
            &mut look,
            &favorites,
            click_at(chip.center()),
        );
        assert!(
            !drawn.texts().contains(&"table 0"),
            "`dbo` lists nothing with its Tables chip off: {:?}",
            drawn.texts()
        );

        explorer.reveal("Sales", "dbo", ObjectKind::Table, "table 1", None);
        frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        let drawn = frame_look(&mut explorer, &ctx, &mut look, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"table 1"),
            "the reveal lights the Tables chip of `dbo` again: {:?}",
            drawn.texts()
        );
    }

    // a revealed schema can wait in the `Hidden` group too: the two groups are drawn apart, so the
    // one that is not forced open hides the row the reveal came for.
    #[test]
    fn a_revealed_schema_opens_the_hidden_group() {
        let ctx = ctx_without_animation();
        let mut marks: BTreeMap<String, BTreeMap<String, SchemaMark>> = BTreeMap::new();
        marks.insert(
            "Sales".to_owned(),
            [("hr".to_owned(), SchemaMark::Hidden)]
                .into_iter()
                .collect(),
        );
        let mut explorer = Explorer::new();
        let drawn = tree_with_schemas(&ctx, &mut explorer, &marks, &two_schemas());
        assert!(
            drawn
                .texts()
                .iter()
                .any(|text| text.starts_with(HIDDEN_SCHEMAS))
                && !drawn.texts().contains(&"Absence"),
            "`hr` waits in a closed group: {:?}",
            drawn.texts()
        );

        explorer.reveal("Sales", "hr", ObjectKind::Table, "Absence", None);
        frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        let drawn = frame_marked(
            &mut explorer,
            &ctx,
            None,
            &BTreeMap::new(),
            &marks,
            Vec::new(),
        );
        assert!(
            drawn.texts().contains(&"Absence"),
            "the revealed schema is opened where it sits: {:?}",
            drawn.texts()
        );
    }

    // once the revealed row is found the branch is the user's again: collapsing it has to stick, and
    // the tree must not force it open or scroll to it again every frame.
    #[test]
    fn a_branch_collapses_again_once_its_row_was_revealed() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(20, "table");
        let drawn = tree_at_rows(&ctx, &mut explorer, &favorites, &["Sales"], &tables, &[]);
        let schema = drawn.center("dbo");

        explorer.reveal("Sales", "dbo", ObjectKind::Table, "table 19", None);
        // the frame of the ask opens the branch; egui lands a scroll target two frames later.
        frame(&mut explorer, &ctx, &favorites, Vec::new());
        frame(&mut explorer, &ctx, &favorites, Vec::new());
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert!(
            drawn.texts().contains(&"table 19"),
            "the reveal opened the schema to its last row: {:?}",
            drawn.texts()
        );

        // the user collapses the schema again
        frame(&mut explorer, &ctx, &favorites, click_at(schema));
        let drawn = frame(&mut explorer, &ctx, &favorites, Vec::new());
        assert!(
            !drawn.texts().contains(&"table 19"),
            "the click closed it again and the tree lets it stay closed: {:?}",
            drawn.texts()
        );
    }

    // a reveal for a schema the answer does not hold can never land: the tree has to stop holding the
    // database open for it, or the user cannot close the branch again.
    #[test]
    fn a_reveal_the_answer_cannot_hold_is_spent() {
        let ctx = ctx_without_animation();
        let favorites = BTreeMap::new();
        let mut explorer = Explorer::new();
        let tables = named(3, "table");
        let drawn = tree_at_rows(&ctx, &mut explorer, &favorites, &["Sales"], &tables, &[]);
        let database = drawn.center("Sales");

        explorer.reveal("Sales", "ghost", ObjectKind::Table, "missing", None);
        frame(&mut explorer, &ctx, &favorites, Vec::new());
        let drawn = frame(&mut explorer, &ctx, &favorites, click_at(database));
        assert!(
            !drawn.texts().contains(&"dbo"),
            "the database closes: the wish for a schema it does not hold is spent: {:?}",
            drawn.texts()
        );
    }
}
