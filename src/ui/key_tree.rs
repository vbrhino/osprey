//! The key tree of an open Redis connection: its keys grouped into folders on ':', every folder
//! loaded with a SCAN of its own when it is opened.

use std::collections::{BTreeMap, HashMap};

use crate::db::catalog::Item;
use crate::db::protocol::Event;
use crate::kv::protocol::KvCommand;

/// Hint in the box that narrows the tree to one prefix.
const NARROW: &str = "narrow the prefix";

/// Shown under a folder whose scan stopped before the keyspace was walked.
const INCOMPLETE: &str = "more keys exist — narrow the prefix";

/// Shown where a scan this frame asked for has not come back yet.
const LOADING: &str = "loading…";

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
}

/// What one prefix of the tree knows.
enum Loaded {
    /// Asked for under this request id, its answer not seen yet.
    Loading(u64),
    /// The keys the scan returned, and whether it walked the whole keyspace to get them.
    Ready {
        keys: Vec<Item>,
        complete: bool,
    },
    /// The scan failed and the folder shows that; collapsing and expanding it asks again.
    Failed(String),
}

/// The key tree of one open connection: every prefix scanned on first expand and kept until
/// [`KeyTree::reset`].
pub struct KeyTree {
    /// What each prefix the tree asked for knows, including the request pending for it.
    scans: HashMap<String, Loaded>,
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
}

impl KeyTree {
    /// A tree with nothing scanned yet.
    pub fn new() -> Self {
        Self {
            scans: HashMap::new(),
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

    /// Forgets every scan and every pending request: the tree starts over with a new connection.
    pub fn reset(&mut self) {
        self.scans.clear();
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
            } => self.store(
                prefix,
                *request_id,
                || Loaded::Ready {
                    keys: keys.clone(),
                    complete: *complete,
                },
            ),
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
            if let Some(command) = self.request(&prefix) {
                actions.push(KeyTreeAction::Send(command));
            }
        }

        // The tree is drawn over an immutable view of what is known, so a folder can open a folder
        // of its own; what it still needs is asked for once the frame is over.
        let mut wanted = Vec::new();
        let mut frame = Frame {
            wanted: &mut wanted,
            actions: &mut actions,
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| show_level(ui, &self.scans, &self.root, &mut frame));
        for prefix in wanted {
            if let Some(command) = self.request(&prefix) {
                actions.push(KeyTreeAction::Send(command));
            }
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
            for node in children(keys, prefix) {
                show_node(ui, scans, node, frame);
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

/// One row of the tree: a folder opens into its own children, a key shows its type and a click on
/// its name opens the key.
fn show_node(
    ui: &mut egui::Ui,
    scans: &HashMap<String, Loaded>,
    node: KeyNode,
    frame: &mut Frame<'_>,
) {
    match node {
        KeyNode::Folder { name, prefix, count } => {
            let response = egui::CollapsingHeader::new(folder_label(ui, &name, count))
                .id_salt(("keys", &prefix))
                .show(ui, |ui| show_level(ui, scans, &prefix, frame));
            if response.header_response.changed()
                && matches!(scans.get(&prefix), Some(Loaded::Failed(_)))
            {
                frame.wanted.push(prefix);
            }
        }
        KeyNode::Key { name, key, kind } => {
            ui.horizontal(|ui| {
                let response = ui.add(egui::Label::new(name).sense(egui::Sense::click()));
                if response.clicked() {
                    frame.actions.push(KeyTreeAction::Open(key));
                }
                if !kind.is_empty() {
                    ui.weak(kind);
                }
            });
        }
    }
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
