//! The object tree: databases, schemas, objects and columns, loaded on first expand.

use std::collections::{BTreeMap, HashMap};

use crate::db::catalog::{Item, Node, ObjectKind, quote_ident};
use crate::db::protocol::{Command, Event};
use crate::store::favorites::TableRef;

/// The branches of a schema, in the order the tree shows them.
const KINDS: [(ObjectKind, &str); 4] = [
    (ObjectKind::Table, "Tables"),
    (ObjectKind::View, "Views"),
    (ObjectKind::Procedure, "Procedures"),
    (ObjectKind::Function, "Functions"),
];

/// Header of the branch holding the starred tables of a database.
const STARRED: &str = "★ Favorites";

/// Context menu entry that stars a table.
const STAR: &str = "★ Favorite";

/// Context menu entry that un-stars a table.
const UNSTAR: &str = "Remove favorite";

/// What the app should do because of what the user did in the tree.
pub enum ExplorerAction {
    /// Send this command to the DB thread.
    Send(Command),
    /// Put this SQL in the editor.
    InsertSql(String),
    /// Star or un-star `table` in `database`.
    ToggleFavorite {
        /// Database the table lives in, as the tree names it.
        database: String,
        /// The table whose star changes.
        table: TableRef,
    },
}

/// What this explorer knows of one node.
enum Loaded {
    /// Asked for under this request id, answer not seen yet.
    Loading(u64),
    /// Its children, as the server listed them.
    Ready(Vec<Item>),
    /// Listing them failed; collapsing and expanding the node asks again.
    Failed(String),
}

/// The object tree, every node's children loaded on first expand and kept until [`Explorer::reset`].
pub struct Explorer {
    loaded: HashMap<Node, Loaded>,
    next_id: u64,
    filter: String,
}

/// What one frame of the tree reads from the app, and where the actions it sets off collect.
struct Frame<'a> {
    /// Database queries run in, drawn bold.
    current_db: Option<&'a str>,
    /// Starred tables by database, cached by the app.
    favorites: &'a BTreeMap<String, Vec<TableRef>>,
    /// What the app should do, filled in while the tree is drawn.
    actions: &'a mut Vec<ExplorerAction>,
}

impl Explorer {
    /// A tree with nothing loaded yet.
    pub fn new() -> Self {
        Self {
            loaded: HashMap::new(),
            next_id: 0,
            filter: String::new(),
        }
    }

    /// The `Explore` for `node` when it is neither loaded nor on its way; a node that failed is
    /// asked for again, which is how collapsing and expanding it retries.
    pub fn request(&mut self, node: Node) -> Option<Command> {
        if let Some(Loaded::Loading(_) | Loaded::Ready(_)) = self.loaded.get(&node) {
            return None;
        }
        let request_id = self.next_id;
        self.next_id += 1;
        self.loaded
            .insert(node.clone(), Loaded::Loading(request_id));
        Some(Command::Explore { request_id, node })
    }

    /// Forgets every node and every pending request: the tree starts over with a new connection.
    pub fn reset(&mut self) {
        self.loaded.clear();
    }

    /// Stores the answer of an `Explored` or `ExploreFailed` this explorer awaits; false, and
    /// nothing stored, when its request id is not the one pending for that node.
    pub fn apply(&mut self, ev: &Event) -> bool {
        let (request_id, node, loaded) = match ev {
            Event::Explored {
                request_id,
                node,
                items,
            } => (*request_id, node.clone(), Loaded::Ready(items.clone())),
            Event::ExploreFailed {
                request_id,
                node,
                message,
            } => (*request_id, node.clone(), Loaded::Failed(message.clone())),
            _ => return false,
        };
        let awaited = matches!(
            self.loaded.get(&node),
            Some(Loaded::Loading(pending)) if *pending == request_id
        );
        if awaited {
            self.loaded.insert(node, loaded);
        }
        awaited
    }

    /// The filter box and the tree; returns everything the user set off in this frame. Objects
    /// whose name misses the filter are left out; the path to them stays.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        current_db: Option<&str>,
        favorites: &BTreeMap<String, Vec<TableRef>>,
    ) -> Vec<ExplorerAction> {
        let mut actions = Vec::new();
        let mut frame = Frame {
            current_db,
            favorites,
            actions: &mut actions,
        };

        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("filter objects")
                .desired_width(f32::INFINITY),
        );
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| self.show_root(ui, &mut frame));

        actions
    }

    /// The root of the tree: the databases of the connected server, open from the first frame.
    fn show_root(&mut self, ui: &mut egui::Ui, frame: &mut Frame<'_>) {
        let node = Node::Databases;
        egui::CollapsingHeader::new("Databases")
            .id_salt(node.clone())
            .default_open(true)
            .show(ui, |ui| self.show_children(ui, node, frame));
    }

    /// Asks for `node` now that this frame opened it, then draws its children.
    ///
    /// The entry leaves the cache while its rows are drawn, so a row can open a node of its own;
    /// it is put back before this returns.
    fn show_children(&mut self, ui: &mut egui::Ui, node: Node, frame: &mut Frame<'_>) {
        if let Some(command) = self.request(node.clone()) {
            frame.actions.push(ExplorerAction::Send(command));
        }

        let children = self.loaded.remove(&node);
        match children.as_ref() {
            Some(Loaded::Loading(_)) => {
                ui.weak("loading…");
            }
            Some(Loaded::Failed(message)) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, message);
            }
            Some(Loaded::Ready(items)) => match &node {
                Node::Databases => {
                    for database in items {
                        self.show_database(ui, database, frame);
                    }
                }
                Node::Schemas { database } => {
                    for schema in items {
                        self.show_schema(ui, database, &schema.name, frame);
                    }
                }
                Node::Objects {
                    database,
                    schema,
                    kind,
                } => {
                    for object in items {
                        self.show_object(ui, database, schema, *kind, &object.name, frame);
                    }
                }
                Node::Columns { .. } => {
                    for column in items {
                        ui.horizontal(|ui| {
                            ui.label(&column.name);
                            if !column.detail.is_empty() {
                                ui.weak(&column.detail);
                            }
                        });
                    }
                }
            },
            None => {}
        }

        if let Some(children) = children {
            self.loaded.insert(node, children);
        }
    }

    /// One database: its starred tables above its schemas, bold when queries run in it, and a
    /// context menu to switch the connection to it.
    fn show_database(&mut self, ui: &mut egui::Ui, database: &Item, frame: &mut Frame<'_>) {
        let name = database.name.as_str();
        let current = Some(name) == frame.current_db;
        let label = match database.detail.as_str() {
            "" | "ONLINE" => database_label(name, current),
            state => database_label(&format!("{name} ({state})"), current),
        };

        let node = Node::Schemas {
            database: database.name.clone(),
        };
        let starred = frame.favorites.get(name);
        let header = egui::CollapsingHeader::new(label)
            .id_salt(node.clone())
            .show(ui, |ui| {
                if let Some(starred) = starred {
                    self.show_starred(ui, name, starred, frame);
                }
                self.show_children(ui, node, frame);
            });

        header.header_response.context_menu(|ui| {
            if ui.button("Use database").clicked() {
                frame
                    .actions
                    .push(ExplorerAction::Send(Command::UseDatabase(
                        database.name.clone(),
                    )));
                ui.close();
            }
        });
    }

    /// The starred tables of a database, above its schemas.
    fn show_starred(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        starred: &[TableRef],
        frame: &mut Frame<'_>,
    ) {
        egui::CollapsingHeader::new(STARRED)
            .id_salt(("favorites", database))
            .show(ui, |ui| {
                for table in starred {
                    if self.matches(&table.name) {
                        show_row(ui, database, &table.schema, &table.name, true, frame);
                    }
                }
            });
    }

    /// One schema: a branch for every kind of object it holds.
    fn show_schema(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &str,
        frame: &mut Frame<'_>,
    ) {
        egui::CollapsingHeader::new(schema)
            .id_salt(("schema", database, schema))
            .show(ui, |ui| {
                for (kind, branch) in KINDS {
                    let node = Node::Objects {
                        database: database.to_owned(),
                        schema: schema.to_owned(),
                        kind,
                    };
                    egui::CollapsingHeader::new(branch)
                        .id_salt(node.clone())
                        .show(ui, |ui| self.show_children(ui, node, frame));
                }
            });
    }

    /// One object: a table or view opens into its columns and offers its SELECT and its star; a
    /// procedure or function is a leaf.
    fn show_object(
        &mut self,
        ui: &mut egui::Ui,
        database: &str,
        schema: &str,
        kind: ObjectKind,
        name: &str,
        frame: &mut Frame<'_>,
    ) {
        if !self.matches(name) {
            return;
        }
        match kind {
            ObjectKind::Table | ObjectKind::View => {
                let starred = is_favorite(frame.favorites, database, schema, name);
                let node = Node::Columns {
                    database: database.to_owned(),
                    schema: schema.to_owned(),
                    object: name.to_owned(),
                };
                let header = egui::CollapsingHeader::new(object_label(name, starred))
                    .id_salt(node.clone())
                    .show(ui, |ui| self.show_children(ui, node, frame));
                object_menu(
                    &header.header_response,
                    database,
                    schema,
                    name,
                    starred,
                    frame,
                );
            }
            ObjectKind::Procedure | ObjectKind::Function => {
                ui.label(name);
            }
        }
    }

    /// Does `name` survive the filter box?
    fn matches(&self, name: &str) -> bool {
        self.filter.is_empty() || contains_ignore_case(name, &self.filter)
    }
}

impl Default for Explorer {
    fn default() -> Self {
        Self::new()
    }
}

/// The header label of a database, bold when queries run in it.
fn database_label(name: &str, current: bool) -> egui::RichText {
    let label = egui::RichText::new(name);
    if current { label.strong() } else { label }
}

/// A table or view that is not a branch of its own: a row that senses clicks.
fn show_row(
    ui: &mut egui::Ui,
    database: &str,
    schema: &str,
    name: &str,
    starred: bool,
    frame: &mut Frame<'_>,
) {
    let response =
        ui.add(egui::Label::new(object_label(name, starred)).sense(egui::Sense::click()));
    object_menu(&response, database, schema, name, starred, frame);
}

/// What a table or view offers: its `SELECT TOP (1000)` on a double click, and in its context menu
/// the same, its name on the clipboard, and its star.
fn object_menu(
    response: &egui::Response,
    database: &str,
    schema: &str,
    name: &str,
    starred: bool,
    frame: &mut Frame<'_>,
) {
    if response.double_clicked() {
        let sql = select_top_sql(database, &table_ref(schema, name));
        frame.actions.push(ExplorerAction::InsertSql(sql));
    }

    response.context_menu(|ui| {
        if ui.button("Select top 1000").clicked() {
            let sql = select_top_sql(database, &table_ref(schema, name));
            frame.actions.push(ExplorerAction::InsertSql(sql));
            ui.close();
        }
        if ui.button("Copy name").clicked() {
            let qualified = format!("{}.{}", quote_ident(schema), quote_ident(name));
            ui.ctx().copy_text(qualified);
            ui.close();
        }
        if ui.button(if starred { UNSTAR } else { STAR }).clicked() {
            frame.actions.push(ExplorerAction::ToggleFavorite {
                database: database.to_owned(),
                table: table_ref(schema, name),
            });
            ui.close();
        }
    });
}

/// The row label of an object, starred ones carrying a `★` in front.
fn object_label(name: &str, starred: bool) -> egui::WidgetText {
    if starred {
        egui::RichText::new(format!("★ {name}")).into()
    } else {
        egui::WidgetText::from(name)
    }
}

/// `schema`.`name` as the tree names it.
fn table_ref(schema: &str, name: &str) -> TableRef {
    TableRef {
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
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

/// The SQL that reads the first thousand rows of `table` in `database`.
pub fn select_top_sql(database: &str, table: &TableRef) -> String {
    format!(
        "SELECT TOP (1000) * FROM {}.{}.{};",
        quote_ident(database),
        quote_ident(&table.schema),
        quote_ident(&table.name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The objects of `dbo` in `Sales`, the node a table list answers.
    fn tables() -> Node {
        Node::Objects {
            database: "Sales".to_owned(),
            schema: "dbo".to_owned(),
            kind: ObjectKind::Table,
        }
    }

    // an open node is drawn every frame: asking again each frame queues a catalog query per frame
    // and makes the branch flicker as answers arrive.
    #[test]
    fn a_node_is_asked_for_once_until_it_is_loaded() {
        let mut explorer = Explorer::new();
        let node = tables();

        let (request_id, asked) = explore(explorer.request(node.clone()));
        assert_eq!(asked, node);
        assert!(
            explorer.request(node.clone()).is_none(),
            "loading: nothing to ask for again"
        );

        let answer = Event::Explored {
            request_id,
            node: node.clone(),
            items: vec![item("Orders")],
        };
        assert!(explorer.apply(&answer), "the answer awaited for that node");
        assert!(
            explorer.request(node).is_none(),
            "loaded: nothing to ask for"
        );
    }

    // two nodes answered under one id land their items in the wrong branch: the schemas of one
    // database show up as the tables of another.
    #[test]
    fn every_request_carries_its_own_id() {
        let mut explorer = Explorer::new();

        let (first, _) = explore(explorer.request(Node::Databases));
        let (second, _) = explore(explorer.request(Node::Schemas {
            database: "Sales".to_owned(),
        }));
        assert_ne!(first, second);
    }

    // an answer whose id is not the one pending for its node comes from a request that was
    // dropped, or is meant for another node: storing it shows a server that was left behind, or
    // items under the wrong branch.
    #[test]
    fn an_answer_counts_only_for_the_request_pending_for_that_node() {
        let mut explorer = Explorer::new();
        let node = tables();
        let (request_id, _) = explore(explorer.request(node.clone()));

        let unknown_id = Event::Explored {
            request_id: request_id + 1,
            node: node.clone(),
            items: vec![item("Orders")],
        };
        assert!(!explorer.apply(&unknown_id));

        let other_node = Event::Explored {
            request_id,
            node: Node::Schemas {
                database: "Sales".to_owned(),
            },
            items: vec![item("dbo")],
        };
        assert!(!explorer.apply(&other_node));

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
        assert!(
            explorer.request(node.clone()).is_none(),
            "the node is still loading: a rejected answer changed nothing"
        );

        let answer = Event::Explored {
            request_id,
            node: node.clone(),
            items: vec![item("Orders")],
        };
        assert!(explorer.apply(&answer));
    }

    // one failed catalog query must not leave that branch empty forever: collapsing and
    // expanding it again has to ask, under a new id so the old failure cannot land on the retry.
    #[test]
    fn a_failed_node_is_asked_for_again() {
        let mut explorer = Explorer::new();
        let node = Node::Schemas {
            database: "Sales".to_owned(),
        };
        let (failed, _) = explore(explorer.request(node.clone()));

        let failure = Event::ExploreFailed {
            request_id: failed,
            node: node.clone(),
            message: "permission denied".to_owned(),
        };
        assert!(explorer.apply(&failure));

        let (retry, asked) = explore(explorer.request(node.clone()));
        assert_ne!(retry, failed);
        assert_eq!(asked, node);

        let answer = Event::Explored {
            request_id: retry,
            node: node.clone(),
            items: vec![item("dbo")],
        };
        assert!(explorer.apply(&answer));
        assert!(explorer.request(node).is_none(), "the retry loaded it");
    }

    // the cache is keyed by node, not by connection: after a disconnect the next server would be
    // drawn with the databases of the one just left, and its answers would be dropped as stale.
    #[test]
    fn reset_forgets_loaded_nodes_and_pending_requests() {
        let mut explorer = Explorer::new();
        let node = Node::Databases;
        let (request_id, _) = explore(explorer.request(node.clone()));
        let answer = Event::Explored {
            request_id,
            node: node.clone(),
            items: vec![item("Sales")],
        };
        assert!(explorer.apply(&answer));

        explorer.reset();

        let (fresh, _) = explore(explorer.request(node.clone()));
        assert_ne!(fresh, request_id, "ids are never reused");
        let late = Event::Explored {
            request_id,
            node,
            items: vec![item("Sales")],
        };
        assert!(!explorer.apply(&late), "the old request is gone");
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
}
