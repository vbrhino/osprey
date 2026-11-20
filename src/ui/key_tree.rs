//! The key tree of an open Redis connection: its keys grouped into folders on ':', a folder listed
//! from a complete scan above it when there is one and scanned with a SCAN of its own otherwise.
//! The children of a prefix are cut when a scan answer changes what lists them, and a frame lays
//! out only the rows its viewport shows.

use std::collections::{BTreeMap, HashMap, HashSet};

use egui::collapsing_header::CollapsingState;

use crate::db::catalog::Item;
use crate::db::protocol::Event;
use crate::kv::protocol::KvCommand;
use crate::ui::icons;
use crate::ui::theme;

/// Hint in the box that narrows the tree to one prefix.
const NARROW: &str = "narrow the prefix";

/// Shown under a folder whose scan stopped before the keyspace was walked.
const INCOMPLETE: &str = "more keys exist — narrow the prefix";

/// Shown where a scan this frame asked for has not come back yet.
const LOADING: &str = "loading…";

/// What a folder whose loaded keys are all hashes offers in its context menu: those keys as one
/// table, a row per key.
const OPEN_AS_TABLE: &str = "Open as table";

/// The `TYPE` a folder has to hold under every key for `Open as table` to be an offer.
const HASH: &str = "hash";

/// The width the type of a key keeps at the right of its row, so the name is cut at a width that
/// always leaves room for it.
const KIND_WIDTH: f32 = 70.0;

/// What the tree makes of one part of a key name.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyNode {
    /// A branch: `prefix` is `name` and the ':' behind it, added to the parent prefix; `count` is
    /// the number of keys hanging under it.
    Folder {
        name: String,
        prefix: String,
        count: usize,
    },
    /// A key: `key` is its whole name, `kind` the TYPE the server reported for it.
    Key {
        name: String,
        key: String,
        kind: String,
    },
}

/// Children of `prefix` among `keys`: folders first, then keys, each sorted by name.
pub fn children(keys: &[Item], prefix: &str) -> Vec<KeyNode> {
    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
    let mut leaves: BTreeMap<&str, &Item> = BTreeMap::new();
    for item in keys {
        let Some(rest) = item.name.strip_prefix(prefix) else {
            continue;
        };
        match rest.split_once(':') {
            Some((head, _)) => *folders.entry(head).or_default() += 1,
            None => {
                leaves.insert(rest, item);
            }
        }
    }

    let mut nodes: Vec<KeyNode> = folders
        .into_iter()
        .map(|(name, count)| KeyNode::Folder {
            name: name.to_owned(),
            prefix: format!("{prefix}{name}:"),
            count,
        })
        .collect();
    nodes.extend(leaves.into_iter().map(|(name, item)| KeyNode::Key {
        name: name.to_owned(),
        key: item.name.clone(),
        kind: item.detail.clone(),
    }));
    nodes
}

/// What the app should do because of what the user did in the key tree.
pub enum KeyTreeAction {
    /// Send this command to the Redis thread.
    Send(KvCommand),
    /// Open a tab for this key.
    Open(String),
    /// Open a tab with the keys of this folder as one table: `prefix` is the folder as the tree
    /// names it, and its loaded keys are all hashes.
    OpenTable(String),
}

/// What one prefix of the tree knows.
enum Loaded {
    /// Asked for under this request id, its answer not seen yet.
    Loading(u64),
    /// The keys the scan returned, and whether it walked the whole keyspace to get them.
    Ready { keys: Vec<Item>, complete: bool },
    /// The scan failed and the folder shows that; collapsing and expanding it asks again.
    Failed(String),
}

/// The key tree of one open connection: every prefix scanned on first expand and kept until
/// [`KeyTree::reset`].
pub struct KeyTree {
    /// What each prefix the tree asked for knows, including the request pending for it.
    scans: HashMap<String, Loaded>,
    /// The children of every prefix the tree lists, cut from the scans the last time one of them
    /// changed; a frame that lists a prefix again takes them from here.
    listed: HashMap<String, Vec<KeyNode>>,
    /// The folders last drawn open: a closed folder is one row a frame can count, an open one has
    /// children of its own to draw.
    open: HashSet<String>,
    /// The folders whose loaded keys are all hashes, so `Open as table` has columns to lay out.
    /// Cut with the children of a prefix, so a frame that lists a folder again reads a set and not
    /// its keys.
    hash_folders: HashSet<String>,
    /// How many times the tree cut the children of a prefix; a frame that lists a prefix it already
    /// has cuts none. Counted while testing.
    #[cfg(test)]
    cuts: usize,
    next_id: u64,
    /// The prefix the root of the tree lists, as the filter box last asked for it.
    root: String,
    /// The filter box: Enter makes it the root and scans it as a prefix.
    filter: String,
}

/// What one frame of the tree reads from the app, and where the actions it sets off collect.
struct Frame<'a> {
    /// Prefixes this frame needs keys for and nothing it has covers.
    wanted: &'a mut Vec<String>,
    /// What the app should do, filled in while the tree is drawn.
    actions: &'a mut Vec<KeyTreeAction>,
    /// The children of the prefixes on screen, held out of the map while their level is drawn.
    listed: &'a mut HashMap<String, Vec<KeyNode>>,
    /// The folders this frame leaves open, so the next one knows their row is more than a row.
    open: &'a mut HashSet<String>,
    /// Where this frame writes which of the folders it cuts are all hashes.
    hash_folders: &'a mut HashSet<String>,
    /// Where this frame counts the children it cut.
    #[cfg(test)]
    cuts: &'a mut usize,
    /// The band of rows this frame shows, in the same coordinates as the cursor of its ui.
    visible: egui::Rangef,
    /// The height of one key row including the space behind it, measured on the first key drawn.
    row: Option<f32>,
    /// The height of one closed folder row including the space behind it, measured on the first
    /// folder drawn.
    header: Option<f32>,
}

impl KeyTree {
    /// A tree with nothing scanned yet.
    pub fn new() -> Self {
        Self {
            scans: HashMap::new(),
            listed: HashMap::new(),
            open: HashSet::new(),
            hash_folders: HashSet::new(),
            #[cfg(test)]
            cuts: 0,
            next_id: 0,
            root: String::new(),
            filter: String::new(),
        }
    }

    /// The `Scan` for `prefix` when it is neither scanned nor on its way; a prefix that failed is
    /// asked for again, which is how collapsing and expanding its folder retries.
    pub fn request(&mut self, prefix: &str) -> Option<KvCommand> {
        if matches!(
            self.scans.get(prefix),
            Some(Loaded::Loading(_) | Loaded::Ready { .. })
        ) {
            return None;
        }
        let request_id = self.next_id;
        self.next_id += 1;
        self.scans
            .insert(prefix.to_owned(), Loaded::Loading(request_id));
        Some(KvCommand::Scan {
            request_id,
            prefix: prefix.to_owned(),
        })
    }

    /// The type the server reported for `key` in a scan, None when no scan listed it.
    pub fn kind_of(&self, key: &str) -> Option<&str> {
        self.scans
            .values()
            .filter_map(|loaded| match loaded {
                Loaded::Ready { keys, .. } => Some(keys),
                _ => None,
            })
            .flatten()
            .find(|item| item.name == key)
            .map(|item| item.detail.as_str())
    }

    /// The keys the tree lists under `prefix`, sorted by name: empty while no scan listed that
    /// folder. These are the keys `Open as table` reads.
    pub fn folder_keys(&self, prefix: &str) -> Vec<String> {
        let mut names: Vec<String> = under(&self.scans, prefix)
            .map(|item| item.name.clone())
            .collect();
        names.sort();
        names
    }

    /// Forgets every scan, every pending request and the narrowed prefix: the tree starts over with
    /// a new connection.
    pub fn reset(&mut self) {
        // `listed` goes with the first answer of the new connection, in [`KeyTree::store`], and
        // `open` mirrors what egui still holds open for these prefixes: neither is read before a
        // scan answers again.
        self.scans.clear();
        self.hash_folders.clear();
        self.root.clear();
        self.filter.clear();
    }

    /// Stores the answer of a `KeysScanned` or `ScanFailed` this tree awaits; false, and nothing
    /// stored, when its request id is not the one pending for that prefix.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::KeysScanned {
                request_id,
                prefix,
                keys,
                complete,
            } => self.store(prefix, *request_id, || Loaded::Ready {
                keys: keys.clone(),
                complete: *complete,
            }),
            Event::ScanFailed {
                request_id,
                prefix,
                message,
            } => self.store(prefix, *request_id, || Loaded::Failed(message.clone())),
            _ => false,
        }
    }

    /// The box that narrows the tree to one prefix and the tree itself; returns everything the
    /// user set off in this frame.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<KeyTreeAction> {
        let mut actions = Vec::new();
        let box_response = ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text(NARROW)
                .desired_width(f32::INFINITY),
        );
        if box_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let prefix = self.filter.clone();
            self.root.clone_from(&prefix);
            actions.extend(self.request(&prefix).map(KeyTreeAction::Send));
        }

        // The tree is drawn over an immutable view of what is known, so a folder can open a folder
        // of its own; what it still needs is asked for once the frame is over.
        let mut wanted = Vec::new();
        let view = ui.clip_rect();
        let mut frame = Frame {
            wanted: &mut wanted,
            actions: &mut actions,
            listed: &mut self.listed,
            open: &mut self.open,
            hash_folders: &mut self.hash_folders,
            #[cfg(test)]
            cuts: &mut self.cuts,
            visible: egui::Rangef::new(view.min.y, view.max.y),
            row: None,
            header: None,
        };
        show_level(ui, &self.scans, &self.root, &mut frame);
        for prefix in wanted {
            actions.extend(self.request(&prefix).map(KeyTreeAction::Send));
        }
        actions
    }

    /// Stores `loaded` under `prefix`, and only when `request_id` is the one pending for it; the
    /// answer is only built once that is known, so a stale one is not copied around.
    fn store(&mut self, prefix: &str, request_id: u64, loaded: impl FnOnce() -> Loaded) -> bool {
        let awaited = matches!(
            self.scans.get(prefix),
            Some(Loaded::Loading(pending)) if *pending == request_id
        );
        if awaited {
            self.scans.insert(prefix.to_owned(), loaded());
            // What the tree lists of every prefix comes from these scans: an answer makes the
            // children it kept cut from them, and the folders it read hashes from, stale.
            self.listed.clear();
            self.hash_folders.clear();
        }
        awaited
    }
}

impl Default for KeyTree {
    fn default() -> Self {
        Self::new()
    }
}

/// The children of `prefix`, and the folders below the ones on screen.
fn show_level(
    ui: &mut egui::Ui,
    scans: &HashMap<String, Loaded>,
    prefix: &str,
    frame: &mut Frame<'_>,
) {
    match source(scans, prefix) {
        Some(Loaded::Ready { keys, complete }) => {
            // What a prefix lists is cut when a scan answer changes it, not when a frame lists it:
            // the list is taken out of its slot in the map for the level and handed back after it.
            let nodes = match frame.listed.get_mut(prefix) {
                Some(slot) => std::mem::take(slot),
                None => {
                    #[cfg(test)]
                    {
                        *frame.cuts += 1;
                    }
                    let nodes = children(keys, prefix);
                    // Which folders of this level are all hashes is settled here, once per scan
                    // answer, and not again on every frame they stay open on screen.
                    for node in &nodes {
                        if let KeyNode::Folder { prefix, .. } = node
                            && only_hashes(scans, prefix)
                        {
                            frame.hash_folders.insert(prefix.clone());
                        }
                    }
                    nodes
                }
            };
            show_children(ui, scans, &nodes, frame);
            match frame.listed.get_mut(prefix) {
                Some(slot) => *slot = nodes,
                None => {
                    frame.listed.insert(prefix.to_owned(), nodes);
                }
            }
            if !complete {
                ui.weak(INCOMPLETE);
            }
        }
        Some(Loaded::Loading(_)) => {
            ui.weak(LOADING);
        }
        Some(Loaded::Failed(message)) => {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, message);
        }
        None => {
            frame.wanted.push(prefix.to_owned());
            ui.weak(LOADING);
        }
    }
}

/// What the tree can list `prefix` with: a complete scan of a prefix `prefix` starts with, whose
/// keys hold every key under `prefix`; else what a scan of `prefix` itself brought back.
fn source<'a>(scans: &'a HashMap<String, Loaded>, prefix: &str) -> Option<&'a Loaded> {
    covering(scans, prefix).or_else(|| scans.get(prefix))
}

/// The closest complete scan whose prefix `prefix` starts with, so expanding it costs no scan.
fn covering<'a>(scans: &'a HashMap<String, Loaded>, prefix: &str) -> Option<&'a Loaded> {
    scans
        .iter()
        .filter(|(scanned, loaded)| {
            prefix.starts_with(scanned.as_str())
                && matches!(loaded, Loaded::Ready { complete: true, .. })
        })
        .max_by_key(|(scanned, _)| scanned.len())
        .map(|(_, loaded)| loaded)
}

/// The rows of one level: a frame draws the rows its viewport shows and keeps the space of the
/// rows outside it, counted at the height of the rows it drew. A folder that is open is always
/// drawn: what hangs under it has no height to count until it is.
fn show_children(
    ui: &mut egui::Ui,
    scans: &HashMap<String, Loaded>,
    nodes: &[KeyNode],
    frame: &mut Frame<'_>,
) {
    let spacing = ui.spacing().item_spacing.y;
    // which slot of the window a drawn row takes: a folder's header is named by that, never by
    // its prefix, so a scroll reuses the ids instead of leaving one per folder
    let mut drawn = 0_usize;
    let mut kept = 0.0;
    let mut next = 0;
    while next < nodes.len() {
        let pitch = match &nodes[next] {
            KeyNode::Key { .. } => frame.row,
            KeyNode::Folder { prefix, .. } => {
                if frame.open.contains(prefix.as_str()) {
                    None
                } else {
                    frame.header
                }
            }
        };
        if let Some(pitch) = pitch.filter(|pitch| *pitch > 0.0) {
            let top = ui.cursor().top() + kept;
            if top >= frame.visible.max || top + pitch <= frame.visible.min {
                kept += pitch;
                next += 1;
                continue;
            }
        }
        if kept > 0.0 {
            ui.allocate_space(egui::vec2(0.0, kept - spacing));
            kept = 0.0;
        }
        let before = ui.cursor().top();
        show_node(ui, scans, &nodes[next], drawn, frame);
        drawn += 1;
        match &nodes[next] {
            KeyNode::Key { .. } => frame.row = Some(ui.cursor().top() - before),
            KeyNode::Folder { .. } => frame.header = Some(ui.cursor().top() - before),
        }
        next += 1;
    }
    if kept > 0.0 {
        ui.allocate_space(egui::vec2(0.0, kept - spacing));
    }
}

/// One row of the tree: a folder opens into its own children, a key shows its type and a click on
/// its name opens the key.
fn show_node(
    ui: &mut egui::Ui,
    scans: &HashMap<String, Loaded>,
    node: &KeyNode,
    slot: usize,
    frame: &mut Frame<'_>,
) {
    match node {
        KeyNode::Folder {
            name,
            prefix,
            count,
        } => {
            // which folder is open is the tree's own `open` set: the state behind the arrow is
            // named by the slot the row is drawn in and not by the prefix, so a scroll reuses the
            // ids instead of leaving one behind for every folder it passes.
            let id = ui.make_persistent_id(("keys", slot));
            let wants = frame.open.contains(prefix.as_str());
            let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
            if state.is_open() != wants {
                // the slot came from another folder: the state in it, and the tween running on it,
                // are that folder's. This row starts where the tree says it is, and its body does
                // not spend a tenth of a second showing what the folder before it left behind.
                state.set_open(wants);
                ui.ctx().animate_bool_with_time(id, wants, 0.0);
            }
            let mut clicked = false;
            let mut header = state.show_header(ui, |ui| {
                let label = theme::clickable(
                    ui.add(
                        egui::Label::new(folder_label(ui, name, *count))
                            .truncate()
                            .selectable(false)
                            .sense(egui::Sense::click()),
                    ),
                );
                clicked = label.clicked();
                label
            });
            if clicked {
                header.toggle();
            }
            let open = header.is_open();
            let (arrow, header_row, _body) = header.body(|ui| show_level(ui, scans, prefix, frame));
            let arrow = theme::clickable(arrow);
            if open {
                if !frame.open.contains(prefix.as_str()) {
                    frame.open.insert(prefix.clone());
                }
            } else {
                frame.open.remove(prefix);
            }
            if (clicked || arrow.clicked()) && matches!(scans.get(prefix), Some(Loaded::Failed(_)))
            {
                frame.wanted.push(prefix.clone());
            }
            // Only a folder of hashes has fields the table can lay out as columns; a folder holding
            // a string, a list or a key that went away between scan and click offers nothing. Which
            // folders those are was settled when this level was cut, so a frame reads a set here.
            if frame.hash_folders.contains(prefix) {
                header_row.response.container_context_menu(|ui| {
                    if ui
                        .button(format!("{} {OPEN_AS_TABLE}", icons::TABLE))
                        .clicked()
                    {
                        frame.actions.push(KeyTreeAction::OpenTable(prefix.clone()));
                        ui.close();
                    }
                });
            }
        }
        KeyNode::Key { name, key, kind } => {
            // One row per key, never a second one: the rows a frame skips take the height of the
            // rows it drew, which only holds while every key row has that height. The name gets
            // the width left of the type and is cut there, so nothing wraps under the row.
            let kind_width = if kind.is_empty() { 0.0 } else { KIND_WIDTH };
            let name_width = (ui.available_width() - kind_width).max(0.0);
            let row = ui.text_style_height(&egui::TextStyle::Body);
            ui.horizontal(|ui| {
                let mut opened = None;
                ui.allocate_ui_with_layout(
                    egui::vec2(name_width, row),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let response = theme::clickable(
                            ui.add(
                                egui::Label::new(name)
                                    .truncate()
                                    .selectable(false)
                                    .sense(egui::Sense::click()),
                            ),
                        );
                        if response.clicked() {
                            opened = Some(key);
                        }
                    },
                );
                if let Some(key) = opened {
                    frame.actions.push(KeyTreeAction::Open(key.clone()));
                }
                if !kind.is_empty() {
                    ui.weak(kind.as_str());
                }
            });
        }
    }
}

/// The keys the tree has loaded under `prefix`: those of the scan that lists it, kept to the keys
/// of that folder. `folder_keys` and `only_hashes` read the same list.
fn under<'a>(scans: &'a HashMap<String, Loaded>, prefix: &str) -> impl Iterator<Item = &'a Item> {
    source(scans, prefix)
        .into_iter()
        .filter_map(|loaded| match loaded {
            Loaded::Ready { keys, .. } => Some(keys.iter()),
            Loaded::Loading(_) | Loaded::Failed(_) => None,
        })
        .flatten()
        .filter(move |item| item.name.starts_with(prefix))
}

/// True when the tree has keys loaded under `prefix` and every one of them is a hash.
fn only_hashes(scans: &HashMap<String, Loaded>, prefix: &str) -> bool {
    let mut under = under(scans, prefix).peekable();
    under.peek().is_some() && under.all(|item| item.detail == HASH)
}

/// The header of a folder: its name, and how many keys hang under it in weak text.
fn folder_label(ui: &egui::Ui, name: &str, count: usize) -> egui::WidgetText {
    let font_id = egui::TextStyle::Body.resolve(ui.style());
    let count = format!(" {count}");
    let mut job = egui::text::LayoutJob::default();
    job.append(
        name,
        0.0,
        egui::TextFormat {
            font_id: font_id.clone(),
            color: ui.visuals().text_color(),
            ..Default::default()
        },
    );
    job.append(
        &count,
        0.0,
        egui::TextFormat {
            font_id,
            color: ui.visuals().weak_text_color(),
            ..Default::default()
        },
    );
    job.into()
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

    /// A key with the type the server reported for it.
    fn key(name: &str, kind: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: kind.to_owned(),
        }
    }

    /// The `Scan` of a `request`, as its request id and prefix.
    fn scan(command: Option<KvCommand>) -> (u64, String) {
        let Some(KvCommand::Scan { request_id, prefix }) = command else {
            panic!("request sends KvCommand::Scan");
        };
        (request_id, prefix)
    }

    /// What one frame of the tree did: the actions it set off, and the text it painted where.
    struct Drawn {
        actions: Vec<KeyTreeAction>,
        painted: Vec<(String, egui::Rect)>,
    }

    impl Drawn {
        /// The text the tree painted this frame, in the order it painted it.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// The centre of the `wanted` text: the point to click to hit it.
        fn center(&self, wanted: &str) -> egui::Pos2 {
            self.painted
                .iter()
                .find(|(text, _)| text == wanted)
                .map(|(_, rect)| rect.center())
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
        }

        /// The prefixes this frame asked the Redis thread to scan.
        fn asked(&self) -> Vec<String> {
            self.scans().into_iter().map(|(_, prefix)| prefix).collect()
        }

        /// The scans this frame asked for, as request id and prefix.
        fn scans(&self) -> Vec<(u64, String)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    KeyTreeAction::Send(KvCommand::Scan { request_id, prefix }) => {
                        Some((*request_id, prefix.clone()))
                    }
                    _ => None,
                })
                .collect()
        }

        /// The keys this frame asked the app to open.
        fn opened(&self) -> Vec<&str> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    KeyTreeAction::Open(key) => Some(key.as_str()),
                    KeyTreeAction::Send(_) | KeyTreeAction::OpenTable(_) => None,
                })
                .collect()
        }

        /// The folders this frame asked the app to open as one table.
        fn tables(&self) -> Vec<&str> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    KeyTreeAction::OpenTable(prefix) => Some(prefix.as_str()),
                    KeyTreeAction::Open(_) | KeyTreeAction::Send(_) => None,
                })
                .collect()
        }
    }

    /// One frame of the tree in `ctx`, with `events` as its only input.
    fn frame(tree: &mut KeyTree, ctx: &egui::Context, events: Vec<egui::Event>) -> Drawn {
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

    /// Answers every scan `drawn` asked for with `keys`; `complete` says whether the scan walked
    /// the whole keyspace to get them.
    fn answer(tree: &mut KeyTree, drawn: &Drawn, keys: &[Item], complete: bool) {
        for (request_id, prefix) in drawn.scans() {
            let event = Event::KeysScanned {
                request_id,
                prefix,
                keys: keys.to_vec(),
                complete,
            };
            tree.apply(&event);
        }
    }

    /// A context that draws a branch open the frame it is opened: egui tweens a branch open over
    /// `animation_time`, so a test would have to run frames of advancing time before the row it
    /// wants to click is on screen.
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

    /// A press and a release of the secondary button at `pos`: how a context menu opens.
    fn right_click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        let pressed = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Secondary,
            modifiers: egui::Modifiers::NONE,
        };
        vec![pressed(true), pressed(false)]
    }

    /// A key press.
    fn press(key: egui::Key) -> egui::Event {
        press_with(key, egui::Modifiers::NONE)
    }

    /// A key press with `modifiers` held.
    fn press_with(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// Types `text` one character at a time, the way a keyboard does.
    fn typed(text: &str) -> Vec<egui::Event> {
        text.chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect()
    }

    /// The tree with its root scanned and answered with `keys`, as the frame that lists them.
    fn root_scanned(tree: &mut KeyTree, ctx: &egui::Context, keys: &[Item]) -> Drawn {
        let drawn = frame(tree, ctx, Vec::new());
        answer(tree, &drawn, keys, true);
        frame(tree, ctx, Vec::new())
    }

    /// Clicks the box as it is drawn in `listed`, types `text` and presses Enter: the frame that
    /// asks for its scan.
    fn narrow(tree: &mut KeyTree, ctx: &egui::Context, listed: &Drawn, text: &str) -> Drawn {
        frame(tree, ctx, click_at(listed.center(NARROW)));
        let mut events = typed(text);
        events.push(press(egui::Key::Enter));
        frame(tree, ctx, events)
    }

    // a part of a key before a ':' is a branch, not a leaf: listing it as a key hides every key
    // under it; a folder that counts wrong lies about its keys, and children in the order they
    // came back from the scan make the tree shuffle and a key hunt a search.
    #[test]
    fn children_groups_on_the_colon_with_folders_first() {
        let keys = [
            key("user:9", "string"),
            key("user:3:a", "string"),
            key("order:9", "string"),
            key("user:1", "string"),
            key("user:2:prefs", "hash"),
            key("user:2:cart", "hash"),
        ];
        assert_eq!(
            children(&keys, "user:"),
            vec![
                KeyNode::Folder {
                    name: "2".to_owned(),
                    prefix: "user:2:".to_owned(),
                    count: 2,
                },
                KeyNode::Folder {
                    name: "3".to_owned(),
                    prefix: "user:3:".to_owned(),
                    count: 1,
                },
                KeyNode::Key {
                    name: "1".to_owned(),
                    key: "user:1".to_owned(),
                    kind: "string".to_owned(),
                },
                KeyNode::Key {
                    name: "9".to_owned(),
                    key: "user:9".to_owned(),
                    kind: "string".to_owned(),
                },
            ]
        );
    }

    // the root of the tree lists with an empty prefix, and a key that ends in ':' is a key of its
    // own: dropping either hides keys the user can still open.
    #[test]
    fn children_at_the_root_lists_every_branch_and_a_bare_prefix_is_a_key() {
        let keys = [
            key("user:", "string"),
            key("user:1", "string"),
            key("order:9", "string"),
        ];
        assert_eq!(
            children(&keys, ""),
            vec![
                KeyNode::Folder {
                    name: "order".to_owned(),
                    prefix: "order:".to_owned(),
                    count: 1,
                },
                KeyNode::Folder {
                    name: "user".to_owned(),
                    prefix: "user:".to_owned(),
                    count: 2,
                },
            ]
        );
        assert_eq!(
            children(&keys, "user:"),
            vec![
                KeyNode::Key {
                    name: String::new(),
                    key: "user:".to_owned(),
                    kind: "string".to_owned(),
                },
                KeyNode::Key {
                    name: "1".to_owned(),
                    key: "user:1".to_owned(),
                    kind: "string".to_owned(),
                },
            ]
        );
    }

    // asking again for a prefix that is on its way or already scanned queues a scan per frame and
    // makes the tree flicker as the answers arrive.
    #[test]
    fn a_prefix_is_scanned_once_until_it_is_answered() {
        let mut tree = KeyTree::new();
        let (first, prefix) = scan(tree.request("user:"));
        assert_eq!(prefix, "user:");
        assert!(
            tree.request("user:").is_none(),
            "pending: nothing to ask for again"
        );

        let (second, _) = scan(tree.request("order:"));
        assert_ne!(first, second, "every scan answers under its own id");

        let answer = Event::KeysScanned {
            request_id: first,
            prefix: "user:".to_owned(),
            keys: vec![key("user:1", "string")],
            complete: true,
        };
        assert!(tree.apply(&answer));
        assert!(
            tree.request("user:").is_none(),
            "scanned: nothing to ask for"
        );
        assert!(
            !tree.apply(&answer),
            "the same answer twice comes from a thread that missed the first; storing it again \
             would put that prefix back on its way"
        );
    }

    // The kind of a key comes from the scan that listed it and goes with `reset`: a reopened
    // connection would otherwise answer a key with the kind of the server it replaced.
    #[test]
    fn a_key_has_the_kind_its_scan_reported_until_reset() {
        let mut tree = KeyTree::new();
        let (request_id, _) = scan(tree.request(""));
        assert_eq!(tree.kind_of("config"), None, "nothing scanned yet");
        tree.apply(&Event::KeysScanned {
            request_id,
            prefix: String::new(),
            keys: vec![key("config", "hash")],
            complete: true,
        });
        assert_eq!(tree.kind_of("config"), Some("hash"));

        tree.reset();

        assert_eq!(tree.kind_of("config"), None);
    }

    // an answer under an id the tree does not await for that prefix comes from a dropped request,
    // or is meant for another folder: storing it shows keys under the wrong branch.
    #[test]
    fn an_answer_counts_only_for_the_request_pending_for_that_prefix() {
        let mut tree = KeyTree::new();
        let (request_id, _) = scan(tree.request("user:"));

        let unknown_id = Event::KeysScanned {
            request_id: request_id + 1,
            prefix: "user:".to_owned(),
            keys: vec![key("user:1", "string")],
            complete: true,
        };
        assert!(!tree.apply(&unknown_id));

        let other_prefix = Event::KeysScanned {
            request_id,
            prefix: "order:".to_owned(),
            keys: vec![key("order:9", "string")],
            complete: true,
        };
        assert!(!tree.apply(&other_prefix));

        assert!(!tree.apply(&Event::Disconnected), "not an answer at all");
        assert!(
            tree.request("order:").is_some(),
            "an answer meant for another prefix is not stored under that one"
        );

        let failure = Event::ScanFailed {
            request_id,
            prefix: "user:".to_owned(),
            message: "READONLY You can't read against a replica.".to_owned(),
        };
        assert!(
            tree.apply(&failure),
            "a refused answer stores nothing: what this tree awaits still lands"
        );
        let (retry, _) = scan(tree.request("user:"));
        assert_ne!(retry, request_id, "a failed prefix is asked for again");
    }

    // a complete scan of a parent already holds every key under its children: scanning the child
    // as well costs a round trip per folder and can list a different set of keys per level.
    #[test]
    fn a_folder_inside_a_complete_scan_expands_without_a_scan() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let keys = [key("user:1", "string"), key("user:2:cart", "hash")];
        let drawn = root_scanned(&mut tree, &ctx, &keys);
        assert_eq!(
            drawn.asked(),
            Vec::<&str>::new(),
            "the root lists what it has"
        );
        assert!(drawn.texts().contains(&"user 2"), "{:?}", drawn.texts());

        let drawn = frame(&mut tree, &ctx, click_at(drawn.center("user 2")));
        assert_eq!(drawn.asked(), Vec::<&str>::new(), "opening costs no scan");
        assert!(drawn.texts().contains(&"2 1"), "{:?}", drawn.texts());
    }

    // a scan that stopped at its key limit looks like the whole keyspace: without the note the
    // user concludes a key does not exist, and a folder under such a scan has to be scanned.
    #[test]
    fn an_incomplete_scan_says_more_keys_exist() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &drawn, &[key("user:1", "string")], false);

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&INCOMPLETE), "{:?}", drawn.texts());

        let drawn = frame(&mut tree, &ctx, click_at(drawn.center("user 1")));
        assert_eq!(
            drawn.asked(),
            ["user:"],
            "a folder not covered by a complete scan scans its own prefix"
        );
    }

    // the closest complete scan of a prefix holds its freshest keys: listing a narrowed prefix
    // from a wider scan above it shows keys deleted since and misses the ones its own scan found.
    #[test]
    fn a_prefix_lists_from_the_closest_complete_scan() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        answer(
            &mut tree,
            &drawn,
            &[key("user:1", "string"), key("user:2:cart", "hash")],
            true,
        );

        let drawn = narrow(&mut tree, &ctx, &drawn, "user:");
        assert_eq!(drawn.asked(), ["user:"]);
        answer(
            &mut tree,
            &drawn,
            &[key("user:2:cart", "hash"), key("user:2:prefs", "hash")],
            true,
        );

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"2 2"), "{:?}", drawn.texts());
        assert!(
            !drawn.texts().contains(&"2 1"),
            "the wider scan is not the source: {:?}",
            drawn.texts()
        );
    }

    // a scan that stopped before the keyspace was walked holds no complete list: listing a prefix
    // from it, although a complete scan covers that prefix, hides keys the tree already has.
    #[test]
    fn an_incomplete_scan_lists_no_children() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &drawn, &[key("user:1", "string")], true);

        let drawn = narrow(&mut tree, &ctx, &drawn, "user:");
        answer(&mut tree, &drawn, &[key("user:2:cart", "hash")], false);

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&"string"),
            "the complete scan still lists user:1: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"2 1"),
            "the incomplete scan of the same prefix lists nothing: {:?}",
            drawn.texts()
        );
    }

    // a key row that opens nothing, or opens a truncated name, makes the tree useless: clicking a
    // key is how a key tab starts.
    #[test]
    fn clicking_a_key_opens_it_and_its_type_shows_beside_it() {
        let ctx = egui::Context::default();
        let mut tree = KeyTree::new();
        let drawn = root_scanned(&mut tree, &ctx, &[key("healthbeat", "string")]);
        assert!(drawn.texts().contains(&"string"), "{:?}", drawn.texts());

        let drawn = frame(&mut tree, &ctx, click_at(drawn.center("healthbeat")));
        assert_eq!(drawn.opened(), ["healthbeat"]);
    }

    // a folder of hashes is the one whose fields make columns: offered for a folder that holds a
    // string as well, the table is a column of empty cells, and offered nowhere, it is unreachable.
    #[test]
    fn a_folder_of_hashes_offers_the_table_and_a_folder_with_a_string_in_it_does_not() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(
            &mut tree,
            &asked,
            &[
                key("shop:customer:1", "hash"),
                key("shop:customer:2", "hash"),
                key("shop:config:dark", "string"),
            ],
            true,
        );

        let listed = frame(&mut tree, &ctx, Vec::new());
        assert!(listed.texts().contains(&"shop 3"), "{:?}", listed.texts());
        let listed = frame(&mut tree, &ctx, click_at(listed.center("shop 3")));
        assert!(
            listed.texts().contains(&"customer 2"),
            "{:?}",
            listed.texts()
        );

        frame(&mut tree, &ctx, right_click_at(listed.center("customer 2")));
        let menu = frame(&mut tree, &ctx, Vec::new());
        assert!(
            menu.texts().contains(&table_entry().as_str()),
            "{:?}",
            menu.texts()
        );
        let chosen = frame(&mut tree, &ctx, click_at(menu.center(&table_entry())));
        assert_eq!(chosen.tables(), ["shop:customer:"]);

        frame(&mut tree, &ctx, right_click_at(listed.center("config 1")));
        let menu = frame(&mut tree, &ctx, Vec::new());
        assert!(
            !menu
                .texts()
                .iter()
                .any(|text| text.ends_with(OPEN_AS_TABLE)),
            "a folder holding a string has no fields to lay out as columns: {:?}",
            menu.texts()
        );

        // the folder of both: hashes beside a string, the shape a table of rows and columns cannot
        // show without a column of empty cells
        frame(&mut tree, &ctx, right_click_at(listed.center("shop 3")));
        let menu = frame(&mut tree, &ctx, Vec::new());
        assert!(
            !menu
                .texts()
                .iter()
                .any(|text| text.ends_with(OPEN_AS_TABLE)),
            "a folder with a string among its hashes is not offered: {:?}",
            menu.texts()
        );
    }

    /// The `Open as table` entry as the folder's menu draws it.
    fn table_entry() -> String {
        format!("{} {OPEN_AS_TABLE}", icons::TABLE)
    }

    // Enter in the box has to scan what was typed and move the tree to it: without it a user with
    // 100 000 keys still walks the tree folder by folder. Enter again, or with the box cleared,
    // must not queue a second scan of what the tree already has.
    #[test]
    fn enter_in_the_filter_box_moves_the_tree_to_what_is_typed() {
        let ctx = egui::Context::default();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert_eq!(drawn.asked(), [""], "the root is scanned at first");
        answer(
            &mut tree,
            &drawn,
            &[
                key("user:1", "string"),
                key("user:2:cart", "hash"),
                key("order:9", "string"),
            ],
            true,
        );

        let drawn = frame(&mut tree, &ctx, click_at(drawn.center(NARROW)));
        assert_eq!(
            drawn.asked(),
            Vec::<&str>::new(),
            "a click is not a request"
        );

        let mut events = typed("user:");
        events.push(press(egui::Key::Enter));
        let drawn = frame(&mut tree, &ctx, events);
        assert_eq!(drawn.asked(), ["user:"]);
        answer(
            &mut tree,
            &drawn,
            &[key("user:1", "string"), key("user:2:cart", "hash")],
            true,
        );

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"2 1"), "{:?}", drawn.texts());
        assert!(
            !drawn.texts().contains(&"user 2"),
            "the tree lists the narrowed prefix, not the root it started on: {:?}",
            drawn.texts()
        );

        frame(&mut tree, &ctx, click_at(drawn.center("user:")));
        let again = frame(&mut tree, &ctx, vec![press(egui::Key::Enter)]);
        assert_eq!(
            again.asked(),
            Vec::<&str>::new(),
            "a prefix the tree already has is not scanned again"
        );

        frame(&mut tree, &ctx, click_at(again.center("user:")));
        let events = vec![
            press_with(egui::Key::A, egui::Modifiers::COMMAND),
            press(egui::Key::Backspace),
            press(egui::Key::Enter),
        ];
        let drawn = frame(&mut tree, &ctx, events);
        assert_eq!(
            drawn.asked(),
            Vec::<&str>::new(),
            "a cleared box asks nothing: the root is scanned already"
        );
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&"user 2"),
            "a cleared box takes the tree back to its root: {:?}",
            drawn.texts()
        );
    }

    // a new connection must not inherit the old one's scans or its narrowed prefix: keeping them
    // shows the old server's keys and never asks the new one for its root.
    #[test]
    fn reset_forgets_every_scan_and_the_narrowed_prefix() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &drawn, &[key("user:1", "string")], true);
        let drawn = narrow(&mut tree, &ctx, &drawn, "user:");
        assert_eq!(drawn.asked(), ["user:"]);

        tree.reset();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert_eq!(drawn.asked(), [""], "the root is scanned again");
        assert!(
            drawn.texts().contains(&NARROW),
            "the box is empty again: {:?}",
            drawn.texts()
        );
    }

    /// A mouse wheel over the tree: the scroll area moves its content by `delta`.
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

    /// The frame after the scroll area stopped moving what [`wheel`] started: a wheel leaves
    /// momentum behind and the content keeps moving over the frames that follow it.
    fn scrolled(tree: &mut KeyTree, ctx: &egui::Context, delta: egui::Vec2) -> Drawn {
        let mut drawn = frame(tree, ctx, wheel(delta));
        for _ in 0..8 {
            drawn = frame(tree, ctx, Vec::new());
        }
        drawn
    }

    /// The keys one frame drew, in the order it drew them.
    fn drawn_keys(drawn: &Drawn) -> Vec<u32> {
        drawn
            .texts()
            .iter()
            .filter_map(|text| text.strip_prefix("key"))
            .filter_map(|digits| digits.parse().ok())
            .collect()
    }

    /// Two hundred screens of `keys` through the tree: the ids egui is left holding, against the
    /// ids one screen of them asks for. A row named by the key or the folder it holds grows that
    /// with every row the scroll passes.
    fn focus_over_a_scroll(ctx: &egui::Context, keys: &[Item]) -> (usize, usize) {
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, ctx, Vec::new());
        answer(&mut tree, &asked, keys, true);
        let first: HashSet<egui::accesskit::NodeId> =
            crate::ui::asked_focus(ctx, Vec::new(), |ui| {
                tree.show(ui);
            })
            .into_iter()
            .collect();
        let mut seen = first.clone();
        for _ in 0..200 {
            seen.extend(crate::ui::asked_focus(
                ctx,
                wheel(egui::vec2(0.0, -400.0)),
                |ui| {
                    tree.show(ui);
                },
            ));
            seen.extend(crate::ui::asked_focus(ctx, Vec::new(), |ui| {
                tree.show(ui);
            }));
        }
        (first.len(), seen.len())
    }

    // egui keeps a rect for every focus-interested id it has ever seen, and only prunes that map
    // while the user walks the ui with Tab or the arrows: a tree that names a row by the key it
    // holds leaves one behind for every key it scrolls past, and two hundred screens of these rows
    // would be thousands of ids.
    #[test]
    fn scrolling_a_long_key_list_asks_egui_for_no_new_focus_ids() {
        let ctx = ctx_without_animation();
        ctx.enable_accesskit();
        let keys: Vec<Item> = (0..10_000)
            .map(|number| key(&format!("key{number:04}"), "string"))
            .collect();
        let (first, seen) = focus_over_a_scroll(&ctx, &keys);
        assert!(
            first > 10,
            "the tree draws keys egui can focus: {first} ids on the first screen",
        );
        assert!(
            seen <= first + 16,
            "two hundred screens of a 10 000-key list handed egui {seen} ids, more than the {} of \
             one screen of them",
            first,
        );
    }

    // the folder row is the one whose arrow state names a row of the keyspace: a list of keys
    // without ':' never draws one, so the same scroll through 10 000 folders has to hold its ids
    // bounded as well.
    #[test]
    fn scrolling_a_long_folder_list_asks_egui_for_no_new_focus_ids() {
        let ctx = ctx_without_animation();
        ctx.enable_accesskit();
        let keys: Vec<Item> = (0..10_000)
            .map(|number| key(&format!("folder{number:04}:1"), "string"))
            .collect();
        let (first, seen) = focus_over_a_scroll(&ctx, &keys);
        assert!(
            first > 10,
            "the tree draws folders egui can focus: {first} ids on the first screen",
        );
        assert!(
            seen <= first + 16,
            "two hundred screens of a 10 000-folder list handed egui {seen} ids, more than the {} \
             of one screen of them",
            first,
        );
    }

    // the card's cache: a frame that lists a prefix again takes its children from the map instead
    // of cutting them out of every key again, and a scan answer makes the next frame cut again.
    #[test]
    fn a_listed_prefix_is_cut_once_until_a_scan_answer_changes_it() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &[key("user:1", "string")], true);

        frame(&mut tree, &ctx, Vec::new());
        assert_eq!(tree.cuts, 1, "the root is cut once after its answer");
        frame(&mut tree, &ctx, Vec::new());
        assert_eq!(
            tree.cuts, 1,
            "a frame that lists the root again cuts nothing"
        );

        let listed = frame(&mut tree, &ctx, Vec::new());
        let opened = frame(&mut tree, &ctx, click_at(listed.center("user 1")));
        assert!(opened.texts().contains(&"1"), "{:?}", opened.texts());
        assert_eq!(tree.cuts, 2, "the opened folder is cut once");
        frame(&mut tree, &ctx, Vec::new());
        assert_eq!(tree.cuts, 2, "both levels list from the map now");

        let (request_id, prefix) = scan(tree.request("user:"));
        assert!(tree.apply(&Event::KeysScanned {
            request_id,
            prefix,
            keys: vec![key("user:2:cart", "hash")],
            complete: true,
        }));
        frame(&mut tree, &ctx, Vec::new());
        assert!(tree.cuts > 2, "an answer makes the next frame cut again");
    }

    // a scan answer replaces what a prefix lists: the children kept for it from the answer before
    // would list keys that are gone and hide the keys that came with this one.
    #[test]
    fn a_new_scan_answer_for_a_prefix_replaces_its_cached_children() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &[key("user:1", "string")], true);

        let listed = frame(&mut tree, &ctx, Vec::new());
        let opened = frame(&mut tree, &ctx, click_at(listed.center("user 1")));
        assert!(opened.texts().contains(&"1"), "{:?}", opened.texts());

        let asked = narrow(&mut tree, &ctx, &opened, "user:");
        assert_eq!(asked.asked(), ["user:"]);
        answer(&mut tree, &asked, &[key("user:2:cart", "hash")], true);

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"2 1"), "{:?}", drawn.texts());
        assert!(
            !drawn.texts().contains(&"1"),
            "the key of the answer this one replaces is gone: {:?}",
            drawn.texts()
        );
    }

    // rows outside the viewport keep the space of a row without being drawn: without that space
    // the keys at the bottom of a long list never come on screen, and a wrong space lands them
    // somewhere else.
    #[test]
    fn scrolling_down_a_long_list_of_keys_reaches_its_last_row() {
        let ctx = ctx_without_animation();
        let keys: Vec<Item> = (0..400)
            .map(|number| key(&format!("key{number:03}"), "string"))
            .collect();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &keys, true);

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"key000"), "{:?}", drawn.texts());
        assert!(
            !drawn.texts().contains(&"key399"),
            "the list is longer than the viewport: {:?}",
            drawn.texts()
        );

        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -300.0));
        let shown = drawn_keys(&drawn);
        assert!(
            shown.len() > 1 && shown.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "halfway down the rows on screen follow each other, no gap and none twice: {shown:?}"
        );
        assert!(
            shown[0] > 0 && shown[shown.len() - 1] < 399,
            "the view sits in the middle of the list: {shown:?}"
        );

        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -10_000.0));
        assert!(
            drawn.texts().contains(&"key399"),
            "the last key is at the bottom of the space the list kept: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().contains(&"key000"),
            "the top of the list is out of view now: {:?}",
            drawn.texts()
        );
    }

    // a key row stays one row high: a long name that wraps or widens the row, or a missing type,
    // makes the rows a frame skips differ from the rows it drew and lands the keys wrong.
    #[test]
    fn long_and_typeless_keys_keep_the_rows_of_a_long_list_in_place() {
        let ctx = ctx_without_animation();
        let keys: Vec<Item> = (0..400)
            .map(|number| {
                let long = if number % 7 == 0 {
                    "x".repeat(400)
                } else {
                    String::new()
                };
                let kind = if number % 5 == 0 { "" } else { "string" };
                key(&format!("key{number:03}{long}"), kind)
            })
            .collect();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &keys, true);

        let numbers = |drawn: &Drawn| -> Vec<u32> {
            drawn
                .texts()
                .iter()
                .filter_map(|text| text.strip_prefix("key"))
                .filter_map(|rest| rest.get(..3)?.parse().ok())
                .collect()
        };

        frame(&mut tree, &ctx, Vec::new());
        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -300.0));
        let shown = numbers(&drawn);
        assert!(
            shown.len() > 1 && shown.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "halfway down the rows on screen follow each other: {shown:?}"
        );
        assert!(shown[0] > 0, "the view left the top: {shown:?}");

        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -10_000.0));
        let shown = numbers(&drawn);
        assert_eq!(
            shown.last(),
            Some(&399),
            "the last key is reachable: {shown:?}"
        );
        assert!(
            shown.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "the rows at the bottom follow each other: {shown:?}"
        );
    }

    // a closed folder is one row like a key: drawing all the folders of a long list, also the ones
    // out of view, is the frame cost this tree does not pay, and a folder row counted at the wrong
    // height lands the last one somewhere else.
    #[test]
    fn scrolling_down_a_long_list_of_folders_reaches_its_last_one() {
        let ctx = ctx_without_animation();
        let keys: Vec<Item> = (0..400)
            .map(|number| key(&format!("fold{number:03}:1"), "string"))
            .collect();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &keys, true);

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"fold000 1"), "{:?}", drawn.texts());
        assert!(
            !drawn.texts().contains(&"fold399 1"),
            "the folders out of view are not drawn: {:?}",
            drawn.texts()
        );

        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -10_000.0));
        assert!(
            drawn.texts().contains(&"fold399 1"),
            "the last folder is at the bottom of the space the list kept: {:?}",
            drawn.texts()
        );
    }

    // an open folder is drawn even when its own row is out of view: what hangs under it has no
    // height to count. A frame that skips it loses its children and the space they take.
    #[test]
    fn an_open_folder_out_of_view_keeps_its_children() {
        let ctx = ctx_without_animation();
        let mut keys: Vec<Item> = (0..400)
            .map(|number| key(&format!("fold{number:03}:1"), "string"))
            .collect();
        keys.extend((0..50).map(|number| key(&format!("fold002:{number}"), "string")));
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &keys, true);

        let listed = frame(&mut tree, &ctx, Vec::new());
        assert!(
            listed.texts().contains(&"fold002 51"),
            "{:?}",
            listed.texts()
        );
        let opened = frame(&mut tree, &ctx, click_at(listed.center("fold002 51")));
        assert!(opened.texts().contains(&"0"), "{:?}", opened.texts());
        assert!(
            !opened.texts().iter().any(|text| text.starts_with("fold3")),
            "the folders under it are out of view: {:?}",
            opened.texts()
        );

        let drawn = scrolled(&mut tree, &ctx, egui::vec2(0.0, -600.0));
        let children = drawn
            .texts()
            .iter()
            .filter(|text| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit()))
            .count();
        assert!(
            children > 5,
            "the open folder is still drawn, so its children are: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().iter().any(|text| text.starts_with("fold")),
            "its children, not the folders below it: {:?}",
            drawn.texts()
        );
    }

    // the state behind a folder's arrow lives on the slot its row is drawn in, so the tween egui
    // runs on that id starts where that slot stood: a scroll that draws a closed folder into a slot
    // an open one held may not spend a fifth of a second showing the open one's children under it.
    // Every other test of this tree draws without a tween, so none of them sees this.
    #[test]
    fn a_scroll_into_an_open_folders_slot_shows_no_stray_children() {
        let ctx = egui::Context::default();
        let keys: Vec<Item> = (0..400)
            .map(|number| key(&format!("fold{number:03}:child{number:03}"), "string"))
            .collect();
        let mut tree = KeyTree::new();
        let asked = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &asked, &keys, true);

        // egui tweens a branch over a fifth of a second and moves its own clock every frame: a few
        // frames and a click has landed and its branch has finished moving.
        let settle = |tree: &mut KeyTree, ctx: &egui::Context| {
            let mut drawn = frame(tree, ctx, Vec::new());
            for _ in 0..14 {
                drawn = frame(tree, ctx, Vec::new());
            }
            drawn
        };
        let click = |tree: &mut KeyTree, ctx: &egui::Context, label: &str| {
            let at = settle(tree, ctx).center(label);
            frame(tree, ctx, click_at(at));
        };

        // one folder open in the middle of the screen, another opened and closed lower down: the
        // second keeps the children it scanned, and the scroll that draws it into the first one's
        // slot is where a tween left there would show them.
        click(&mut tree, &ctx, "fold010 1");
        let opened = settle(&mut tree, &ctx);
        assert!(
            opened.texts().contains(&"child010"),
            "the opened folder shows its child: {:?}",
            opened.texts()
        );
        click(&mut tree, &ctx, "fold015 1");
        click(&mut tree, &ctx, "fold015 1");
        let closed = settle(&mut tree, &ctx);
        assert!(
            !closed.texts().contains(&"child015"),
            "the second folder is closed again: {:?}",
            closed.texts()
        );

        frame(&mut tree, &ctx, wheel(egui::vec2(0.0, -480.0)));
        // the frame right after that scroll: a tween started on a slot the scroll took over is
        // still running here, and this is where it draws the wrong row's children.
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let strays: Vec<&str> = drawn
            .texts()
            .iter()
            .filter(|text| text.starts_with("child") && **text != "child010")
            .copied()
            .collect();
        assert!(
            strays.is_empty(),
            "the folder the scroll drew into the open one's slot stays closed: {strays:?}",
        );
    }

    // a folder whose scan failed has to say so, and clicking it has to ask again: without the
    // retry one dropped reply leaves that branch dead for the rest of the session.
    #[test]
    fn a_failed_folder_says_so_and_asks_again_when_clicked() {
        let ctx = ctx_without_animation();
        let mut tree = KeyTree::new();
        let drawn = frame(&mut tree, &ctx, Vec::new());
        answer(&mut tree, &drawn, &[key("user:1", "string")], false);

        let listed = frame(&mut tree, &ctx, Vec::new());
        let drawn = frame(&mut tree, &ctx, click_at(listed.center("user 1")));
        let asked = drawn.scans();
        assert_eq!(asked.len(), 1, "the folder scans its own prefix");
        let (request_id, prefix) = asked[0].clone();
        let message = "READONLY You can't read against a replica.";
        assert!(tree.apply(&Event::ScanFailed {
            request_id,
            prefix,
            message: message.to_owned(),
        }));

        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&message), "{:?}", drawn.texts());

        let drawn = frame(&mut tree, &ctx, click_at(drawn.center("user 1")));
        let asked = drawn.scans();
        assert_eq!(asked.len(), 1, "clicking the failed folder asks again");
        assert_eq!(asked[0].1, "user:");
        assert_ne!(asked[0].0, request_id, "under a new request id");
    }
}
