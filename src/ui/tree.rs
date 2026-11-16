//! The tree of one connection: exactly the one its engine browses its data in.

use std::collections::BTreeMap;

use crate::db::protocol::Event;
use crate::engine::{Kind, TreeKind};
use crate::store::favorites::{SchemaMark, TableRef};
use crate::store::recents::RecentObject;
use crate::store::settings::TreeView;
use crate::ui::explorer::{Explorer, ExplorerAction, KindChips};
use crate::ui::index_tree::{IndexTree, IndexTreeAction};
use crate::ui::key_tree::{KeyTree, KeyTreeAction};
use crate::ui::topic_tree::{TopicTree, TopicTreeAction};

/// What the app decides about every object tree it draws: which of the two views it draws, which
/// kinds the grouped view's chip row lights, the switches of the Preferences menu, and the moment
/// the frame is drawn, which is what a recent row counts its age from.
pub struct TreeLook<'a> {
    /// Which view every object tree draws.
    pub view: TreeView,
    /// Whether the path of the header the tree scrolled past is pinned at the top of the panel.
    pub sticky_path: bool,
    /// Whether a table row says how many rows its table holds.
    pub row_counts: bool,
    /// Whether the objects opened last get a `Recent` branch of their own.
    pub recent: bool,
    /// Which kinds the grouped view's chip row lights.
    pub kinds: &'a mut KindChips,
    /// The moment the frame is drawn, in unix milliseconds.
    pub now_ms: i64,
}

/// What a frame of a tree reads from the app.
pub struct TreeCtx<'a> {
    /// The database queries of this connection run in, drawn bold in an object tree; for a Pulsar
    /// connection it is the tenant and namespace the profile browses, which is where its topic tree
    /// roots.
    pub current_db: Option<&'a str>,
    /// The starred tables per database.
    pub favorites: &'a BTreeMap<String, Vec<TableRef>>,
    /// The tables and views opened last per database, newest first.
    pub recents: &'a BTreeMap<String, Vec<RecentObject>>,
    /// The moment the frame is drawn, in unix milliseconds: what the age of a recent row counts from.
    pub now_ms: i64,
    /// The marked schemas per database.
    pub schema_marks: &'a BTreeMap<String, BTreeMap<String, SchemaMark>>,
    /// Per database, whether writes need a confirmation.
    pub confirm_writes: &'a BTreeMap<String, bool>,
    /// Which view the app draws every object tree in.
    pub view: TreeView,
    /// Whether a table row says how many rows its table holds.
    pub row_counts: bool,
    /// Whether the objects opened last get a `Recent` branch of their own.
    pub recent: bool,
    /// Which kinds the grouped view's chip row lights; the tree lights kinds in it.
    pub kinds: &'a mut KindChips,
}

/// What a tree asks the app to do, in the vocabulary of its own engine.
pub enum TreeAsk {
    /// Asked by the object tree.
    Objects(ExplorerAction),
    /// Asked by the key tree.
    Keys(KeyTreeAction),
    /// Asked by the index tree.
    Indices(IndexTreeAction),
    /// Asked by the topic tree.
    Topics(TopicTreeAction),
}

/// The tree a link holds.
pub enum Tree {
    /// Databases, schemas and objects of a SQL server.
    Objects(Explorer),
    /// The keys of a Redis server.
    Keys(KeyTree),
    /// The indices of an Elasticsearch cluster.
    Indices(IndexTree),
    /// The tenants, namespaces and topics of a Pulsar broker.
    Topics(TopicTree),
}

impl Tree {
    /// An empty tree of the kind `kind` browses in.
    pub fn new(kind: Kind) -> Self {
        match kind.tree() {
            TreeKind::Objects => Tree::Objects(Explorer::new()),
            TreeKind::Keys => Tree::Keys(KeyTree::new()),
            TreeKind::Indices => Tree::Indices(IndexTree::new()),
            TreeKind::Topics => Tree::Topics(TopicTree::new()),
        }
    }

    /// Forgets everything listed, so the next frame asks again.
    pub fn reset(&mut self) {
        match self {
            Tree::Objects(tree) => tree.reset(),
            Tree::Keys(tree) => tree.reset(),
            Tree::Indices(tree) => tree.reset(),
            Tree::Topics(tree) => tree.reset(),
        }
    }

    /// Takes in a server answer; true when this tree asked for it.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match self {
            Tree::Objects(tree) => tree.apply(ev),
            Tree::Keys(tree) => tree.apply(ev),
            Tree::Indices(tree) => tree.apply(ev),
            Tree::Topics(tree) => tree.apply(ev),
        }
    }

    /// The databases an object tree has listed; empty on an engine without them.
    pub fn databases(&self) -> Vec<String> {
        match self {
            Tree::Objects(tree) => tree.databases(),
            _ => Vec::new(),
        }
    }

    /// Draws the tree and returns everything the user set off in this frame.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &mut TreeCtx<'_>) -> Vec<TreeAsk> {
        match self {
            Tree::Objects(tree) => tree
                .show(ui, ctx)
                .into_iter()
                .map(TreeAsk::Objects)
                .collect(),
            Tree::Keys(tree) => tree.show(ui).into_iter().map(TreeAsk::Keys).collect(),
            Tree::Topics(tree) => {
                let scope = ctx.current_db.unwrap_or_default();
                let mut asks: Vec<TreeAsk> = tree
                    .request(scope)
                    .map(|command| TreeAsk::Topics(TopicTreeAction::Send(command)))
                    .into_iter()
                    .collect();
                asks.extend(tree.show(ui).into_iter().map(TreeAsk::Topics));
                asks
            }
            Tree::Indices(tree) => {
                let mut asks: Vec<TreeAsk> = tree
                    .request()
                    .map(|command| TreeAsk::Indices(IndexTreeAction::Send(command)))
                    .into_iter()
                    .collect();
                asks.extend(tree.show(ui).into_iter().map(TreeAsk::Indices));
                asks
            }
        }
    }

    /// The object tree, None on an engine that browses another way.
    pub fn explorer_mut(&mut self) -> Option<&mut Explorer> {
        match self {
            Tree::Objects(tree) => Some(tree),
            _ => None,
        }
    }

    /// The key tree, None on an engine that browses another way.
    pub fn keys_mut(&mut self) -> Option<&mut KeyTree> {
        match self {
            Tree::Keys(tree) => Some(tree),
            _ => None,
        }
    }

    /// The index tree, None on an engine that browses another way.
    pub fn indices_mut(&mut self) -> Option<&mut IndexTree> {
        match self {
            Tree::Indices(tree) => Some(tree),
            _ => None,
        }
    }

    /// The topic tree, None on an engine that browses another way.
    pub fn topics_mut(&mut self) -> Option<&mut TopicTree> {
        match self {
            Tree::Topics(tree) => Some(tree),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tree;
    use crate::engine::Kind;

    // A fourth engine, or a swapped arm, must not hand a link another engine's tree: Redis would
    // hold an Explorer again.
    #[test]
    fn each_engine_holds_only_its_own_tree() {
        for kind in Kind::ALL {
            let mut tree = Tree::new(kind);
            let held = (
                tree.explorer_mut().is_some(),
                tree.keys_mut().is_some(),
                tree.indices_mut().is_some(),
                tree.topics_mut().is_some(),
            );
            let expected = match kind {
                Kind::Mssql => (true, false, false, false),
                Kind::Redis => (false, true, false, false),
                Kind::Elastic => (false, false, true, false),
                Kind::Pulsar => (false, false, false, true),
            };
            assert_eq!(held, expected, "{kind:?}");
        }
    }
}
