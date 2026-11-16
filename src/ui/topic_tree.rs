//! The topic tree of an open Pulsar connection: the tenants and namespaces it browses, the topics
//! under them and, under a topic, its subscriptions with their backlog. Rows are one flat list of a
//! fixed height, so a frame lays out only the rows its viewport shows.

use std::collections::{HashMap, HashSet};

use crate::db::catalog::Item;
use crate::db::protocol::Event;
use crate::pulsar::protocol::PulsarCommand;
use crate::pulsar::tree::{PARTITIONED, TopicAnswer, TopicNode};
use crate::ui::icons;
use crate::ui::text_fit::{elide_middle, text_width};
use crate::ui::theme;

/// Hint in the box that narrows the topics.
const FILTER: &str = "filter topics";

/// Shown where an answer is on its way.
const LOADING: &str = "loading…";

/// Shown under a topic whose answer named no subscription.
const NO_SUBSCRIPTIONS: &str = "no subscriptions";

/// Points a name keeps free beyond its measured width, so a width rounded down never cuts its last glyph.
const NAME_SLACK: f32 = 2.0;

/// What the app should do because of what the user did in the topic tree.
pub enum TopicTreeAction {
    /// Send this command to the Pulsar thread.
    Send(PulsarCommand),
}

/// What the tree knows of one answer it asked for.
enum Loaded {
    /// Asked for under this request id, its answer not seen yet.
    Loading(u64),
    /// What the answer brought back.
    Ready(TopicAnswer),
    /// The request failed and the tree shows that; collapsing and expanding the node asks again.
    Failed(String),
}

/// How deep a row hangs in the tree, which is what its glyph and its ask are picked from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    /// A tenant of the broker.
    Tenant,
    /// A namespace of a tenant.
    Namespace,
    /// A topic of a namespace.
    Topic,
    /// A subscription of a topic.
    Subscription,
    /// Loading or failure text of the node above it.
    Note,
}

/// One row of the flattened tree, as the frame that laid it out last named it.
struct Row {
    /// The name the row shows.
    name: String,
    /// What the tree knows of it, in weak text behind the name.
    detail: String,
    /// How deep it hangs.
    level: Level,
    /// How many indents its name sits in.
    indent: u8,
    /// Whether the row reports a failure, drawn in the error colour.
    error: bool,
    /// Whether the node this row names is drawn open.
    open: bool,
    /// The node this row names: what its caret asks the broker for.
    node: Option<TopicNode>,
}

/// The topic tree of one open connection: its roots listed on the first frame, everything below them
/// on the first expand, all of it kept until [`TopicTree::reset`].
pub struct TopicTree {
    /// The tenant and namespace the profile browses, as the connection names them: ``, `tenant` or
    /// `tenant/namespace`. The tree roots at what is left below that scope.
    scope: String,
    /// What each node the tree asked for knows, keyed by [`TopicNode::key`].
    nodes: HashMap<String, Loaded>,
    /// The nodes last drawn open.
    open: HashSet<String>,
    /// The rows as the last frame laid them out; empty and rebuilt when anything changed what shows.
    rows: Vec<Row>,
    /// Whether the rows still match what the tree knows, the filter and the open nodes.
    stale: bool,
    next_id: u64,
    /// The filter box: a substring of the topic names to list, in any case.
    filter: String,
}

impl TopicTree {
    /// A tree with nothing listed yet.
    pub fn new() -> Self {
        Self {
            scope: String::new(),
            nodes: HashMap::new(),
            open: HashSet::new(),
            rows: Vec::new(),
            stale: true,
            next_id: 0,
            filter: String::new(),
        }
    }

    /// Forgets every answer, every pending request and the filter: the tree starts over with a new
    /// connection.
    pub fn reset(&mut self) {
        self.nodes.clear();
        self.open.clear();
        self.rows.clear();
        self.scope.clear();
        self.filter.clear();
        self.stale = true;
    }

    /// The `List` for the roots of `scope` when they are neither listed nor on their way; a scope
    /// that moved starts the tree over, and a failed listing is asked for again.
    pub fn request(&mut self, scope: &str) -> Option<PulsarCommand> {
        if self.scope != scope {
            self.nodes.clear();
            self.open.clear();
            self.scope = scope.to_owned();
            self.stale = true;
        }
        if matches!(
            self.nodes.get(""),
            Some(Loaded::Loading(_) | Loaded::Ready(_))
        ) {
            return None;
        }
        let node = self.root();
        let request_id = self.take_id();
        self.nodes.insert(node.key(), Loaded::Loading(request_id));
        Some(PulsarCommand::List { request_id, node })
    }

    /// Stores the answer of a `PulsarListed` or `PulsarListFailed` this tree awaits; false, and
    /// nothing stored, when its request id is not the one pending for the node it answers.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::PulsarListed {
                request_id,
                node,
                answer,
            } => self.store(node, *request_id, || Loaded::Ready(answer.clone())),
            Event::PulsarListFailed {
                request_id,
                node,
                message,
            } => self.store(node, *request_id, || Loaded::Failed(message.clone())),
            _ => false,
        }
    }

    /// The filter box and the topics under it; returns everything the user set off in this frame.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<TopicTreeAction> {
        let mut actions = Vec::new();
        let before = self.filter.clone();
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text(FILTER)
                .desired_width(f32::INFINITY),
        );
        if self.filter != before {
            self.stale = true;
        }
        if self.stale {
            self.rows = self.build_rows();
            self.stale = false;
        }

        let row_height = ui.text_style_height(&egui::TextStyle::Body);
        let pitch = row_height + ui.spacing().item_spacing.y;
        let view = ui.clip_rect();
        let top = ui.cursor().min.y;
        let first = (((view.min.y - top) / pitch).floor().max(0.0) as usize).min(self.rows.len());
        let last = (((view.max.y - top) / pitch).ceil().max(0.0) as usize + 1)
            .clamp(first, self.rows.len());
        ui.add_space(first as f32 * pitch);
        let mut toggled = None;
        for row in &self.rows[first..last] {
            self.show_row(ui, row, row_height, &mut toggled);
        }
        ui.add_space((self.rows.len() - last) as f32 * pitch);

        if let Some(node) = toggled {
            let key = node.key();
            if !self.open.remove(&key) {
                actions.extend(self.expand(node).map(TopicTreeAction::Send));
            }
        }
        actions
    }

    /// The node the tree roots at: what is left of the tree below the scope the profile browses.
    fn root(&self) -> TopicNode {
        match self.split_scope() {
            None => TopicNode::Tenants,
            Some((tenant, None)) => TopicNode::Namespaces { tenant },
            Some((tenant, Some(namespace))) => TopicNode::Topics { tenant, namespace },
        }
    }

    /// The scope as tenant and namespace: `None` for a broker browsed whole, a namespace of `None`
    /// for a tenant browsed down to its namespaces.
    fn split_scope(&self) -> Option<(String, Option<String>)> {
        match self.scope.split_once('/') {
            None if self.scope.is_empty() => None,
            None => Some((self.scope.clone(), None)),
            Some((tenant, namespace)) => Some((tenant.to_owned(), Some(namespace.to_owned()))),
        }
    }

    /// Opens `node` and returns the `List` it needs, when its children are neither listed nor on
    /// their way; failed children are asked for again.
    fn expand(&mut self, node: TopicNode) -> Option<PulsarCommand> {
        self.open.insert(node.key());
        if matches!(
            self.nodes.get(&node.key()),
            Some(Loaded::Loading(_) | Loaded::Ready(_))
        ) {
            return None;
        }
        let request_id = self.take_id();
        self.nodes.insert(node.key(), Loaded::Loading(request_id));
        Some(PulsarCommand::List { request_id, node })
    }

    /// Stores `loaded` for `node`, and only when `request_id` is the one pending for it.
    fn store(&mut self, node: &TopicNode, request_id: u64, loaded: impl FnOnce() -> Loaded) -> bool {
        let key = node.key();
        let awaited = matches!(
            self.nodes.get(&key),
            Some(Loaded::Loading(id)) if *id == request_id
        );
        if awaited {
            self.nodes.insert(key, loaded());
            self.stale = true;
        }
        awaited
    }

    /// The next request id.
    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// The rows the tree shows now: the nodes that survive the filter, each followed by what hangs
    /// under it while it is open.
    fn build_rows(&self) -> Vec<Row> {
        let needle = self.filter.to_lowercase();
        let mut rows = Vec::new();
        let root = self.root();
        let roots = self.children_of(&root.key());
        match root {
            TopicNode::Tenants => {
                for tenant in roots {
                    if self.tenant_shows(&tenant.name, &needle) {
                        self.push_tenant(tenant, &needle, &mut rows);
                    }
                }
            }
            TopicNode::Namespaces { ref tenant } => {
                for namespace in roots {
                    if self.namespace_shows(tenant, &namespace.name, &needle) {
                        self.push_namespace(tenant, namespace, &mut rows);
                    }
                }
            }
            TopicNode::Topics {
                ref tenant,
                ref namespace,
            } => {
                let scope = format!("{tenant}/{namespace}");
                for topic in roots {
                    if topic_matches(&topic.name, &needle) {
                        self.push_topic(&scope, topic, &mut rows);
                    }
                }
            }
            TopicNode::Topic { .. } => {}
        }
        rows
    }

    /// The tenant row and, while it is open, its namespaces.
    fn push_tenant(&self, tenant: &Item, needle: &str, rows: &mut Vec<Row>) {
        let open = self.open.contains(&tenant.name);
        rows.push(Row {
            name: tenant.name.clone(),
            detail: tenant.detail.clone(),
            level: Level::Tenant,
            indent: 0,
            error: false,
            open,
            node: Some(TopicNode::Namespaces {
                tenant: tenant.name.clone(),
            }),
        });
        if !open {
            return;
        }
        self.push_note(&tenant.name, 1, rows);
        for namespace in self.children_of(&tenant.name) {
            if self.namespace_shows(&tenant.name, &namespace.name, needle) {
                self.push_namespace(&tenant.name, namespace, rows);
            }
        }
    }

    /// The namespace row and, while it is open, its topics.
    fn push_namespace(&self, tenant: &str, namespace: &Item, rows: &mut Vec<Row>) {
        let key = format!("{tenant}/{}", namespace.name);
        let open = self.open.contains(&key);
        rows.push(Row {
            name: namespace.name.clone(),
            detail: namespace.detail.clone(),
            level: Level::Namespace,
            indent: 1,
            error: false,
            open,
            node: Some(TopicNode::Topics {
                tenant: tenant.to_owned(),
                namespace: namespace.name.clone(),
            }),
        });
        if !open {
            return;
        }
        self.push_note(&key, 2, rows);
        for topic in self.children_of(&key) {
            self.push_topic(&key, topic, rows);
        }
    }

    /// The topic row and, while it is open, its subscriptions.
    fn push_topic(&self, parent: &str, topic: &Item, rows: &mut Vec<Row>) {
        let key = format!("{parent}/{}", topic.name);
        let open = self.open.contains(&key);
        let detail = self.topic_detail(topic, &key);
        rows.push(Row {
            name: topic.name.clone(),
            detail,
            level: Level::Topic,
            indent: 2,
            error: false,
            open,
            node: Some(TopicNode::Topic { topic: key.clone() }),
        });
        if !open {
            return;
        }
        self.push_note(&key, 3, rows);
        if let Some(Loaded::Ready(TopicAnswer::Topic(held))) = self.nodes.get(&key) {
            for subscription in &held.subscriptions {
                rows.push(Row {
                    name: subscription.name.clone(),
                    detail: subscription.detail.clone(),
                    level: Level::Subscription,
                    indent: 3,
                    error: false,
                    open: false,
                    node: None,
                });
            }
        }
    }

    /// What a topic row says beside its name: what the namespace listing knew, until the topic's own
    /// answer says how many parts it is and what waits for it.
    fn topic_detail(&self, topic: &Item, key: &str) -> String {
        let mut parts: Vec<String> = Vec::new();
        match self.nodes.get(key) {
            Some(Loaded::Ready(TopicAnswer::Topic(held))) => {
                if held.partitions > 0 {
                    parts.push(format!("{} parts", held.partitions));
                }
                if !held.subscriptions.is_empty() {
                    parts.push(format!("backlog {}", held.backlog));
                }
            }
            _ if topic.detail == PARTITIONED => parts.push(PARTITIONED.to_owned()),
            _ => {}
        }
        parts.join(" · ")
    }

    /// The loading or failure line under an open node that has no children to show yet, at the
    /// indent its children would have taken.
    fn push_note(&self, key: &str, indent: u8, rows: &mut Vec<Row>) {
        let text = match self.nodes.get(key) {
            Some(Loaded::Failed(message)) => (message.clone(), true),
            Some(Loaded::Loading(_)) | None => (LOADING.to_owned(), false),
            Some(Loaded::Ready(TopicAnswer::Children(children))) if children.is_empty() => {
                (NO_SUBSCRIPTIONS.to_owned(), false)
            }
            Some(Loaded::Ready(TopicAnswer::Topic(held))) if held.subscriptions.is_empty() => {
                (NO_SUBSCRIPTIONS.to_owned(), false)
            }
            Some(Loaded::Ready(_)) => return,
        };
        rows.push(Row {
            name: text.0,
            detail: String::new(),
            level: Level::Note,
            indent,
            error: text.1,
            open: false,
            node: None,
        });
    }

    /// The children listed for `key`; empty while they are on their way or failed.
    fn children_of(&self, key: &str) -> &[Item] {
        match self.nodes.get(key) {
            Some(Loaded::Ready(TopicAnswer::Children(children))) => children,
            _ => &[],
        }
    }

    /// Whether a tenant still shows under the filter: a tenant whose namespaces are listed and none
    /// of them survives is one the filter asked away.
    fn tenant_shows(&self, tenant: &str, needle: &str) -> bool {
        needle.is_empty()
            || match self.nodes.get(tenant) {
                Some(Loaded::Ready(TopicAnswer::Children(namespaces))) => namespaces
                    .iter()
                    .any(|namespace| self.namespace_shows(tenant, &namespace.name, needle)),
                // Namespaces not listed yet: the filter cannot know what hangs under the tenant.
                _ => true,
            }
    }

    /// Whether a namespace still shows: its topics are listed and one of them matches, or they are
    /// not listed yet.
    fn namespace_shows(&self, tenant: &str, namespace: &str, needle: &str) -> bool {
        needle.is_empty()
            || match self.nodes.get(&format!("{tenant}/{namespace}")) {
                Some(Loaded::Ready(TopicAnswer::Children(topics))) => topics
                    .iter()
                    .any(|topic| topic_matches(&topic.name, needle)),
                _ => true,
            }
    }

    /// One row of the tree, always one text line high: the rows a frame skips take that height.
    fn show_row(
        &self,
        ui: &mut egui::Ui,
        row: &Row,
        height: f32,
        toggled: &mut Option<TopicNode>,
    ) {
        ui.horizontal(|ui| {
            ui.add_space(ui.spacing().indent * f32::from(row.indent));
            match row.level {
                Level::Note => {
                    let text = egui::RichText::new(&row.name);
                    let text = if row.error {
                        text.color(ui.visuals().error_fg_color)
                    } else {
                        text.weak()
                    };
                    ui.add(egui::Label::new(text).truncate());
                }
                Level::Subscription => {
                    name_and_detail(
                        ui,
                        height,
                        &format!("{} {}", icons::LIST, row.name),
                        &row.name,
                        &row.detail,
                    );
                }
                level => {
                    let caret = if row.open {
                        theme::icon_label(ui, icons::CARET_DOWN, "Collapse")
                    } else {
                        theme::icon_label(ui, icons::CARET_RIGHT, "Expand")
                    };
                    if caret.clicked() {
                        *toggled = row.node.clone();
                    }
                    let glyph = match level {
                        Level::Tenant => icons::FOLDER,
                        Level::Namespace => icons::FOLDER_SIMPLE,
                        _ => icons::BROADCAST,
                    };
                    let full = row
                        .node
                        .as_ref()
                        .map(TopicNode::key)
                        .unwrap_or_else(|| row.name.clone());
                    let response = name_and_detail(
                        ui,
                        height,
                        &format!("{glyph} {}", row.name),
                        &full,
                        &row.detail,
                    );
                    if level == Level::Topic {
                        response.context_menu(|ui| topic_menu(ui, &full));
                    }
                }
            }
        });
    }
}

/// What a topic offers in its context menu. `Browse messages` and `Stats` arrive with the topic page
/// of the cards after this one; the name the broker answers is here now.
fn topic_menu(ui: &mut egui::Ui, topic: &str) {
    if ui.button(format!("{} Copy name", icons::COPY)).clicked() {
        ui.ctx().copy_text(format!("persistent://{topic}"));
        ui.close();
    }
}

impl Default for TopicTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether a topic name survives the filter.
fn topic_matches(name: &str, needle: &str) -> bool {
    needle.is_empty() || name.to_lowercase().contains(needle)
}

/// A name with the room it needs, cut in the middle where the row is too narrow, and the detail in
/// weak text behind it, cut first; the response of the name, for a click or a menu. `full` is what
/// the name shows on hover.
fn name_and_detail(
    ui: &mut egui::Ui,
    height: f32,
    name: &str,
    full: &str,
    detail: &str,
) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let room = ui.available_width();
    let name_width = if detail.is_empty() {
        room
    } else {
        (text_width(ui, &font, name) + NAME_SLACK).min(room)
    };
    let response = ui.allocate_ui_with_layout(
        egui::vec2(name_width, height),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            let shown = elide_middle(name, name_width - NAME_SLACK, |text| {
                text_width(ui, &font, text)
            });
            ui.add(
                egui::Label::new(shown.as_ref())
                    .truncate()
                    .sense(egui::Sense::click()),
            )
        },
    )
    .inner;
    if !detail.is_empty() && ui.available_width() > NAME_SLACK {
        ui.add(egui::Label::new(egui::RichText::new(detail).weak()).truncate());
    }
    response.on_hover_text(full)
}
