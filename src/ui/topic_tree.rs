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
    /// Open the topic page of `tenant/namespace/name`.
    Open(String),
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
        let node = self.root();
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

    /// Stores the answer of a `PulsarListed` or `PulsarListFailed` this tree awaits; false, and
    /// nothing stored, when its request id is not the one pending for the node it answers.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::PulsarListed {
                request_id,
                node,
                answer,
            } => self.store(node, *request_id, || {
                Loaded::Ready(match answer {
                    // Rows in the order the broker answered them shuffle under the user's cursor.
                    TopicAnswer::Children(items) => {
                        let mut items = items.clone();
                        items.sort_by(|a, b| a.name.cmp(&b.name));
                        TopicAnswer::Children(items)
                    }
                    answer => answer.clone(),
                })
            }),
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
            if let Some(action) = self.show_row(ui, row, row_height, &mut toggled) {
                actions.push(action);
            }
        }
        ui.add_space((self.rows.len() - last) as f32 * pitch);

        if let Some(node) = toggled {
            let key = node.key();
            if !self.open.remove(&key) {
                actions.extend(self.expand(node).map(TopicTreeAction::Send));
            }
            // The row that toggled is drawn open or closed only in the frame that lays the rows out
            // again.
            self.stale = true;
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

    /// Whether the tree knows `topic` is split over partitions: from the namespace's listing, or
    /// from the topic's own answer once its node is loaded.
    pub fn partitioned(&self, topic: &str) -> bool {
        if let Some(Loaded::Ready(TopicAnswer::Topic(detail))) = self.nodes.get(topic) {
            return detail.partitions > 0;
        }
        let name = topic.rsplit('/').next().unwrap_or(topic);
        let parent = topic.rsplit_once('/').map_or("", |(parent, _)| parent);
        self.children_of(parent)
            .iter()
            .any(|item| item.name == name && item.detail == PARTITIONED)
    }

    /// Stores `loaded` for `node`, and only when `request_id` is the one pending for it.
    fn store(
        &mut self,
        node: &TopicNode,
        request_id: u64,
        loaded: impl FnOnce() -> Loaded,
    ) -> bool {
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
                        self.push_namespace(tenant, namespace, &needle, &mut rows);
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
                self.push_namespace(&tenant.name, namespace, needle, rows);
            }
        }
    }

    /// The namespace row and, while it is open, the topics that survive the filter.
    fn push_namespace(&self, tenant: &str, namespace: &Item, needle: &str, rows: &mut Vec<Row>) {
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
            if topic_matches(&topic.name, needle) {
                self.push_topic(&key, topic, rows);
            }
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
                if held.partitions == 1 {
                    parts.push("1 part".to_owned());
                } else if held.partitions > 1 {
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
    /// Returns what the row set off, a topic row opening its page.
    fn show_row(
        &self,
        ui: &mut egui::Ui,
        row: &Row,
        height: f32,
        toggled: &mut Option<TopicNode>,
    ) -> Option<TopicTreeAction> {
        let mut opened = None;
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
                        if response.clicked() {
                            opened = Some(TopicTreeAction::Open(full.clone()));
                        }
                        response.context_menu(|ui| topic_menu(ui, &full, &mut opened));
                    }
                }
            }
        });
        opened
    }
}

/// What a topic offers in its context menu: its page, and the name the broker answers it by.
fn topic_menu(ui: &mut egui::Ui, topic: &str, chosen: &mut Option<TopicTreeAction>) {
    if ui.button(format!("{} Stats", icons::BROADCAST)).clicked() {
        *chosen = Some(TopicTreeAction::Open(topic.to_owned()));
        ui.close();
    }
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
    let response = ui
        .allocate_ui_with_layout(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pulsar::tree::TopicDetail;

    /// What the panel wraps every tree in: the one scroll area the tree's rows are laid out in.
    fn in_panel_scroll<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, add)
            .inner
    }

    /// The request id and node of a `List`.
    fn asked(command: Option<PulsarCommand>) -> (u64, TopicNode) {
        let Some(PulsarCommand::List { request_id, node }) = command else {
            panic!("request sends PulsarCommand::List");
        };
        (request_id, node)
    }

    /// The answer of `node` to request `request_id`, listing `items` under it.
    fn children_answer(request_id: u64, node: &TopicNode, items: &[Item]) -> Event {
        Event::PulsarListed {
            request_id,
            node: node.clone(),
            answer: TopicAnswer::Children(items.to_vec()),
        }
    }

    /// One tenant, namespace or topic with its detail.
    fn item(name: &str, detail: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: detail.to_owned(),
        }
    }

    /// What one frame of the tree did: the actions it set off, and the text it painted where.
    struct Drawn {
        actions: Vec<TopicTreeAction>,
        painted: Vec<(String, egui::Rect)>,
    }

    impl Drawn {
        /// The text the tree painted this frame, in the order it painted it.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// The centres of every `wanted` text, in the order they were painted.
        fn centers(&self, wanted: &str) -> Vec<egui::Pos2> {
            self.painted
                .iter()
                .filter(|(text, _)| text == wanted)
                .map(|(_, rect)| rect.center())
                .collect()
        }

        /// The centre of the first `wanted` text: the point to click to hit it.
        fn center(&self, wanted: &str) -> egui::Pos2 {
            *self
                .centers(wanted)
                .first()
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
        }

        /// The nodes this frame asked the broker about, with the id each went out under.
        fn asks(&self) -> Vec<(u64, TopicNode)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TopicTreeAction::Send(PulsarCommand::List { request_id, node }) => {
                        Some((*request_id, node.clone()))
                    }
                    TopicTreeAction::Send(_) | TopicTreeAction::Open(_) => None,
                })
                .collect()
        }

        /// The topics this frame asked the app to open a page for.
        fn opened(&self) -> Vec<String> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TopicTreeAction::Open(topic) => Some(topic.clone()),
                    TopicTreeAction::Send(_) => None,
                })
                .collect()
        }
    }

    /// One frame of the tree in `ctx`, with `events` as its only input.
    fn frame(tree: &mut TopicTree, ctx: &egui::Context, events: Vec<egui::Event>) -> Drawn {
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
            |ui| actions = in_panel_scroll(ui, |ui| tree.show(ui)),
        );
        let painted = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    clipped.shape.visual_bounding_rect(),
                )),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        Drawn { actions, painted }
    }

    /// A context that draws at once: no animation to wait for.
    fn ctx_without_animation() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.global_style_mut(|style| style.animation_time = 0.0);
        ctx
    }

    /// A press and a release of the primary button at `pos`.
    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        let pressed = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        vec![pressed(true), pressed(false)]
    }

    /// Types `text` one character at a time, the way a keyboard does.
    fn typed(text: &str) -> Vec<egui::Event> {
        text.chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect()
    }

    /// A mouse wheel over the tree.
    fn wheel(delta: egui::Vec2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(egui::pos2(100.0, 200.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// A tree on a broker browsed whole, its tenants listed as `items` and drawn once.
    fn listed(items: &[Item]) -> (TopicTree, egui::Context, Drawn) {
        scoped("", items)
    }

    /// A tree browsed in `scope`, its roots listed as `items` and drawn once.
    fn scoped(scope: &str, items: &[Item]) -> (TopicTree, egui::Context, Drawn) {
        let ctx = ctx_without_animation();
        let mut tree = TopicTree::new();
        let (request_id, node) = asked(tree.request(scope));
        assert!(tree.apply(&children_answer(request_id, &node, items)));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        (tree, ctx, drawn)
    }

    /// A tree with one tenant `public`, its namespace `default` open over `topics`.
    fn open_namespace(topics: &[Item]) -> (TopicTree, egui::Context, Drawn) {
        let (mut tree, ctx, drawn) = listed(&[item("public", "")]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, node) = opened.asks()[0].clone();
        assert_eq!(
            node,
            TopicNode::Namespaces {
                tenant: "public".to_owned()
            },
            "the tenant's caret lists its namespaces"
        );
        assert!(tree.apply(&children_answer(request_id, &node, &[item("default", "")])));

        let drawn = frame(&mut tree, &ctx, Vec::new());
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, node) = opened.asks()[0].clone();
        assert_eq!(
            node,
            TopicNode::Topics {
                tenant: "public".to_owned(),
                namespace: "default".to_owned(),
            },
            "the namespace's caret lists its topics"
        );
        assert!(tree.apply(&children_answer(request_id, &node, topics)));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        (tree, ctx, drawn)
    }

    // Asking again while the roots are on their way or stored queues a request per frame; an answer
    // for another request is not the listing, and a failed listing has to be asked for again or the
    // tree stays dead.
    #[test]
    fn the_roots_are_asked_once_and_only_their_own_answer_counts() {
        let mut tree = TopicTree::new();
        let (first, root) = asked(tree.request(""));
        assert_eq!(root, TopicNode::Tenants);
        assert!(tree.request("").is_none(), "pending: nothing to ask again");

        assert!(
            !tree.apply(&children_answer(
                first + 1,
                &TopicNode::Tenants,
                &[item("public", "")]
            )),
            "an id nobody awaits"
        );
        assert!(
            !tree.apply(&children_answer(
                first,
                &TopicNode::Namespaces {
                    tenant: "public".to_owned()
                },
                &[item("default", "")]
            )),
            "the namespaces of a tenant are not the tenants"
        );
        assert!(!tree.apply(&Event::Disconnected), "not an answer at all");

        assert!(tree.apply(&Event::PulsarListFailed {
            request_id: first,
            node: TopicNode::Tenants,
            message: "401: the broker refused this service account".to_owned(),
        }));
        let (second, _) = asked(tree.request(""));
        assert_ne!(second, first, "a failed listing is asked for anew");

        assert!(tree.apply(&children_answer(second, &TopicNode::Tenants, &[])));
        assert!(tree.request("").is_none(), "listed: nothing to ask for");
    }

    // A profile that browses one tenant or one namespace must not walk the whole broker: the tree
    // roots where the scope leaves something below it, and a connection with another scope starts a
    // tree of its own.
    #[test]
    fn the_scope_of_the_profile_is_where_the_tree_roots() {
        let mut tree = TopicTree::new();
        let (_, node) = asked(tree.request("acerta"));
        assert_eq!(
            node,
            TopicNode::Namespaces {
                tenant: "acerta".to_owned()
            }
        );

        let mut tree = TopicTree::new();
        let (_, node) = asked(tree.request("acerta/ce-calendar"));
        assert_eq!(
            node,
            TopicNode::Topics {
                tenant: "acerta".to_owned(),
                namespace: "ce-calendar".to_owned(),
            }
        );

        let mut tree = TopicTree::new();
        let (first, _) = asked(tree.request(""));
        assert!(tree.apply(&children_answer(first, &TopicNode::Tenants, &[])));
        let (second, node) = asked(tree.request("acerta"));
        assert_eq!(node.key(), "acerta", "the tree moved under the scope");
        assert_ne!(second, first, "and asked for it itself");
        assert!(
            !tree.apply(&children_answer(first, &TopicNode::Tenants, &[])),
            "the answer of the old root counts for nothing"
        );

        let mut tree = TopicTree::new();
        let (id, node) = asked(tree.request("acerta/ce-calendar"));
        assert!(tree.apply(&children_answer(id, &node, &[])));
        assert!(
            tree.request("acerta/ce-calendar").is_none(),
            "a scoped root is listed once, not asked for again every frame"
        );
    }

    // One pending id per node: an id shared by two nodes, or an answer stored under another node,
    // shows one namespace's topics under the next.
    #[test]
    fn a_listing_answer_counts_only_for_the_node_that_asked_for_it() {
        let (mut tree, ctx, drawn) = listed(&[item("public", ""), item("pulsar", "")]);
        let first = frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_RIGHT)[0]),
        );
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let second = frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_RIGHT)[0]),
        );
        let ((id_public, _), (id_pulsar, _)) = (first.asks()[0].clone(), second.asks()[0].clone());
        assert_ne!(id_public, id_pulsar);

        let namespaces = |request_id: u64, tenant: &str| {
            children_answer(
                request_id,
                &TopicNode::Namespaces {
                    tenant: tenant.to_owned(),
                },
                &[item("default", "")],
            )
        };
        assert!(!tree.apply(&namespaces(id_pulsar, "public")), "pulsar's id");
        assert!(
            !tree.apply(&namespaces(id_public + 99, "public")),
            "nobody awaits"
        );
        assert!(tree.apply(&namespaces(id_public, "public")));

        let drawn = frame(&mut tree, &ctx, Vec::new());
        let listed = drawn
            .texts()
            .iter()
            .filter(|text| text.contains(icons::FOLDER_SIMPLE))
            .count();
        assert_eq!(listed, 1, "only public is answered: {:?}", drawn.texts());
        assert!(
            drawn.texts().contains(&LOADING),
            "pulsar still loads: {:?}",
            drawn.texts()
        );
    }

    // Expanding is where a namespace is read: a request per frame or per collapse floods the broker,
    // and topics left in the order the broker answered them shuffle under the user's cursor.
    #[test]
    fn expanding_a_namespace_lists_its_topics_once_and_sorted() {
        let (mut tree, ctx, drawn) =
            open_namespace(&[item("orders", PARTITIONED), item("audit", "")]);
        let texts = drawn.texts();
        let at = |wanted: &str| texts.iter().position(|text| *text == wanted);
        assert!(
            at(&format!("{icon} audit", icon = icons::BROADCAST))
                < at(&format!("{icon} orders", icon = icons::BROADCAST)),
            "{texts:?}"
        );
        assert!(texts.contains(&PARTITIONED), "{texts:?}");

        frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_DOWN)));
        let closed = frame(&mut tree, &ctx, Vec::new());
        assert!(!closed.texts().contains(&"orders"));
        let reopened = frame(&mut tree, &ctx, click_at(closed.center(icons::CARET_RIGHT)));
        assert!(reopened.asks().is_empty(), "topics are kept");
    }

    // A click on a topic's name is the way to its page: the caret beside that name opens the row of
    // the tree instead, and a frame that clicks nothing opens nothing again.
    #[test]
    fn a_click_on_a_topic_name_opens_its_page() {
        let (mut tree, ctx, drawn) = open_namespace(&[item("orders", PARTITIONED)]);
        let name = format!("{icon} orders", icon = icons::BROADCAST);

        let clicked = frame(&mut tree, &ctx, click_at(drawn.center(&name)));
        assert_eq!(
            clicked.opened(),
            ["public/default/orders".to_owned()],
            "{:?}",
            clicked.texts()
        );

        let idle = frame(&mut tree, &ctx, Vec::new());
        assert!(
            idle.opened().is_empty(),
            "a frame without a click: {:?}",
            idle.texts()
        );

        let caret = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        assert!(
            caret.opened().is_empty(),
            "the caret opens the row, not the page: {:?}",
            caret.opened()
        );
        assert!(!caret.asks().is_empty(), "the caret asks for the topic");
    }

    // A topic says how many parts it is and who reads it only after its own answer: without the
    // partition count a partitioned topic looks whole, and a subscription nobody can see is the
    // whole point of the tree.
    #[test]
    fn expanding_a_topic_shows_its_parts_and_its_subscriptions() {
        let (mut tree, ctx, drawn) = open_namespace(&[item("orders", PARTITIONED)]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, node) = opened.asks()[0].clone();
        assert_eq!(
            node,
            TopicNode::Topic {
                topic: "public/default/orders".to_owned()
            }
        );
        assert!(tree.apply(&Event::PulsarListed {
            request_id,
            node,
            answer: TopicAnswer::Topic(TopicDetail {
                partitions: 3,
                backlog: 4,
                subscriptions: vec![item("s1", "backlog 4 · consumers 0")],
            }),
        }));

        let drawn = frame(&mut tree, &ctx, Vec::new());
        let texts = drawn.texts();
        assert!(texts.contains(&"3 parts · backlog 4"), "{texts:?}");
        assert!(
            texts.contains(&format!("{icon} s1", icon = icons::LIST).as_str()),
            "{texts:?}"
        );
        assert!(texts.contains(&"backlog 4 · consumers 0"), "{texts:?}");
    }

    // An open topic with nothing reading it has to say so: an empty row under it reads as a hang.
    #[test]
    fn an_open_topic_without_subscriptions_says_so() {
        let (mut tree, ctx, drawn) = open_namespace(&[item("audit", "")]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, node) = opened.asks()[0].clone();
        assert!(tree.apply(&Event::PulsarListed {
            request_id,
            node,
            answer: TopicAnswer::Topic(TopicDetail::default()),
        }));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&NO_SUBSCRIPTIONS),
            "{:?}",
            drawn.texts()
        );
        assert!(!drawn.texts().contains(&LOADING));
    }

    // A filter that matches nothing leaves a branch of the tree standing over an empty list, and one
    // that is case-sensitive hides the topic the user types in lower case.
    #[test]
    fn the_filter_narrows_the_topics_and_away_the_namespaces_without_one() {
        let (mut tree, ctx, drawn) = open_namespace(&[item("Orders", ""), item("audit", "")]);
        frame(&mut tree, &ctx, click_at(drawn.center(FILTER)));
        frame(&mut tree, &ctx, typed("OR"));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let texts = drawn.texts();
        assert!(
            texts.contains(&format!("{icon} Orders", icon = icons::BROADCAST).as_str()),
            "{texts:?}"
        );
        assert!(
            !texts.iter().any(|text| text.contains("audit")),
            "{texts:?}"
        );

        frame(&mut tree, &ctx, typed("derp"));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let texts = drawn.texts();
        assert!(
            !texts.iter().any(|text| text.contains(icons::FOLDER_SIMPLE)),
            "the namespace with no match is gone: {texts:?}"
        );
        assert!(
            !texts.iter().any(|text| text.contains(icons::FOLDER)),
            "and so is its tenant: {texts:?}"
        );
    }

    // A failed listing that shows nothing leaves the user guessing, and one that is never asked for
    // again is dead until the connection is: the next expand retries.
    #[test]
    fn a_failed_listing_shows_its_message_and_the_next_expand_asks_again() {
        let (mut tree, ctx, drawn) = listed(&[item("public", "")]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, node) = opened.asks()[0].clone();
        let message = "403: Access to tenant 'public' is not permitted";
        assert!(tree.apply(&Event::PulsarListFailed {
            request_id,
            node: node.clone(),
            message: message.to_owned(),
        }));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&message), "{:?}", drawn.texts());

        frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_DOWN)));
        let closed = frame(&mut tree, &ctx, Vec::new());
        let reopened = frame(&mut tree, &ctx, click_at(closed.center(icons::CARET_RIGHT)));
        let retry = reopened.asks();
        assert_eq!(retry.len(), 1, "expanding a failed tenant asks again");
        assert_ne!(retry[0].0, request_id);
    }

    /// The ids of the widgets a frame of the tree asked egui for focus with.
    fn asked_focus(
        tree: &mut TopicTree,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Vec<egui::accesskit::NodeId> {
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
                in_panel_scroll(ui, |ui| {
                    tree.show(ui);
                });
            },
        );
        let ids = crate::ui::focus_ids(&output);
        output.drop_without_applying_deltas();
        ids
    }

    // egui keeps a rect for every focus-interested id it has ever seen, and only prunes that map
    // while the user walks the ui with Tab or the arrows: a tree that names a row by the topic it
    // holds leaves one behind for every topic it scrolls past, and two hundred screens of these
    // rows would be thousands of ids.
    #[test]
    fn scrolling_a_long_namespace_asks_egui_for_no_new_focus_ids() {
        let topics: Vec<Item> = (0..10_000)
            .map(|number| item(&format!("calendar-timespend-{number:04}"), ""))
            .collect();
        let (mut tree, ctx, _) = open_namespace(&topics);
        ctx.enable_accesskit();

        let first: HashSet<egui::accesskit::NodeId> = asked_focus(&mut tree, &ctx, Vec::new())
            .into_iter()
            .collect();
        let mut seen = first.clone();
        for _ in 0..200 {
            seen.extend(asked_focus(&mut tree, &ctx, wheel(egui::vec2(0.0, -400.0))));
            seen.extend(asked_focus(&mut tree, &ctx, Vec::new()));
        }
        assert!(
            first.len() > 10,
            "the tree draws topics egui can focus: {} ids on the first screen",
            first.len(),
        );
        assert!(
            seen.len() <= first.len() + 16,
            "two hundred screens of a 10 000-topic namespace handed egui {} ids, more than the {} of one screen of them",
            seen.len(),
            first.len(),
        );
    }

    // A namespace of two thousand topics draws its viewport and still reaches its last topic: rows
    // outside the viewport have to keep their fixed height.
    #[test]
    fn a_long_namespace_draws_its_viewport_and_scrolls_to_its_last_topic() {
        let topics: Vec<Item> = (0..2000)
            .map(|number| item(&format!("calendar-timespend-{number:04}"), ""))
            .collect();
        let (mut tree, ctx, drawn) = open_namespace(&topics);
        let last = format!("{icon} calendar-timespend-1999", icon = icons::BROADCAST);
        assert!(drawn.texts().len() < 100, "{}", drawn.texts().len());
        assert!(!drawn.texts().contains(&last.as_str()));

        frame(&mut tree, &ctx, wheel(egui::vec2(0.0, -1_000_000.0)));
        let mut drawn = frame(&mut tree, &ctx, Vec::new());
        for _ in 0..8 {
            drawn = frame(&mut tree, &ctx, Vec::new());
        }
        assert!(
            drawn.texts().contains(&last.as_str()),
            "{:?}",
            drawn.texts()
        );

        frame(&mut tree, &ctx, wheel(egui::vec2(0.0, 1_000_000.0)));
        for _ in 0..8 {
            drawn = frame(&mut tree, &ctx, Vec::new());
        }
        frame(&mut tree, &ctx, click_at(drawn.center(FILTER)));
        frame(&mut tree, &ctx, typed("1999"));
        let filtered = frame(&mut tree, &ctx, Vec::new());
        assert!(
            filtered.texts().contains(&last.as_str()),
            "the filter keeps the topic that matches: {:?}",
            filtered.texts()
        );
        assert!(
            filtered.texts().len() < 10,
            "the filter narrows two thousand topics to the matching ones: {:?}",
            filtered.texts()
        );
    }

    // A new connection must start collapsed, unfiltered and with its own answers: a reset that keeps
    // the open rows, the listings or the filter shows the old broker's state on the new one.
    #[test]
    fn reset_forgets_the_open_rows_the_listings_and_the_filter() {
        let (mut tree, ctx, drawn) = open_namespace(&[item("orders", "")]);
        frame(&mut tree, &ctx, click_at(drawn.center(FILTER)));
        frame(&mut tree, &ctx, typed("zzz"));

        tree.reset();
        let (request_id, node) = asked(tree.request(""));
        assert_eq!(node, TopicNode::Tenants, "the scope is gone too");
        assert!(tree.apply(&children_answer(request_id, &node, &[item("public", "")])));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn
                .texts()
                .contains(&format!("{icon} public", icon = icons::FOLDER).as_str()),
            "the filter is gone: {:?}",
            drawn.texts()
        );
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        assert_eq!(
            opened.asks()[0].1,
            TopicNode::Namespaces {
                tenant: "public".to_owned()
            },
            "the tree starts collapsed"
        );
    }

    // A caret named by its glyph is read out as a private-use character, and one that keeps the
    // name of the other state tells a screen reader the wrong thing about the row.
    #[test]
    fn the_caret_is_named_by_what_a_click_does() {
        use egui_kittest::kittest::Queryable;
        let (tree, _ctx, _drawn) = listed(&[item("public", "")]);
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(|ctx| {
                crate::ui::theme::install(ctx);
                ctx.global_style_mut(|style| style.animation_time = 0.0);
            })
            .build_ui_state(
                |ui, tree: &mut TopicTree| {
                    in_panel_scroll(ui, |ui| tree.show(ui));
                },
                tree,
            );
        harness.run_steps(2);
        assert!(harness.query_by_label("Collapse").is_none());

        harness.get_by_label("Expand").click();
        harness.run_steps(2);
        harness.get_by_label("Collapse");
        assert!(harness.query_by_label("Expand").is_none());
    }
}
