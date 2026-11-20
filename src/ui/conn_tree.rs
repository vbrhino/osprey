//! The connections panel: saved profiles by folder, and below every open one its object tree.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::db::catalog::ObjectKind;
use crate::store::profiles::{Kind, Profile};
use crate::ui::explorer::{Explorer, StickyPath, branch_row_height};
use crate::ui::icons;
use crate::ui::link::Link;
use crate::ui::palette;
use crate::ui::profiles::{folder_label, list_order, profile_color};
use crate::ui::theme;
use crate::ui::tree::{Tree, TreeAsk, TreeCtx, TreeLook};
use egui::collapsing_header::CollapsingState;

/// Hint of the box that narrows the panel down to the profiles it names.
const FILTER_HINT: &str = "filter connections";

/// Panel button that asks for a connection in no folder in particular.
const NEW_CONNECTION: &str = "New connection";

/// Folder menu entry that asks for a connection in that folder.
const NEW_IN_FOLDER: &str = "New connection here";

/// Profile menu entry that opens a query tab on it.
const NEW_QUERY: &str = "New query";

/// Profile menu entry that opens a connection with it.
const CONNECT: &str = "Connect";

/// Profile menu entry that closes the connection it has open.
const DISCONNECT: &str = "Disconnect";

/// Profile menu entry that opens its form.
const EDIT: &str = "Edit";

/// Profile menu entry that saves a copy of it.
const DUPLICATE: &str = "Duplicate";

/// Profile menu entry that removes it.
const DELETE: &str = "Delete";

/// Folder and profile menu entry that opens the export dialog with them picked.
pub(crate) const EXPORT: &str = "Export…";

/// Radius of the dot a profile carries its colour in.
const DOT_RADIUS: f32 = 4.0;

/// How far the edge hints reach into the panel, and how tall their fade is.
const HINT_HEIGHT: f32 = 20.0;

/// How far the pinned path sits from the left edge of the strip it is drawn on.
const PATH_INSET: f32 = 8.0;

/// Where a click on the pinned path asked the panel to scroll, kept between frames because the
/// scroll area that can take it is already closed when the click lands.
const SCROLLED_TO: &str = "sticky path scroll";

/// What the speed search overlay says when the query hits nothing among the databases that are
/// loaded: the search that reaches the rest is the one it names.
const NO_MATCH: &str = "no match in loaded databases — Ctrl+Shift+F searches all";

/// How far the speed search overlay stands above the bottom edge of the panel.
const OVERLAY_INSET: f32 = 8.0;

/// The keys that move the current hit of the speed search, most specific first: `consume_key`
/// ignores a Shift it was not told about, so the Shift pairs are asked before the plain ones.
const MOVES: [(egui::Modifiers, egui::Key, i8); 6] = [
    (egui::Modifiers::SHIFT, egui::Key::Enter, -1),
    (egui::Modifiers::SHIFT, egui::Key::F3, -1),
    (egui::Modifiers::NONE, egui::Key::Enter, 1),
    (egui::Modifiers::NONE, egui::Key::F3, 1),
    (egui::Modifiers::NONE, egui::Key::ArrowDown, 1),
    (egui::Modifiers::NONE, egui::Key::ArrowUp, -1),
];

/// What the connections panel asks the app to do.
pub enum TreeAction {
    /// Open a connection with this profile.
    Connect(i64),
    /// Close the connection this profile has open.
    Disconnect(i64),
    /// A query tab on this profile; connecting it first is the app's job.
    NewQuery(i64),
    /// A new profile in `folder`, no folder for the panel's own button.
    New {
        /// The folder the new profile belongs in.
        folder: String,
    },
    /// Edit this profile.
    Edit(i64),
    /// Save a copy of this profile.
    Duplicate(i64),
    /// Remove this profile.
    Delete(i64),
    /// Open the export dialog with these profiles picked.
    Export(Vec<i64>),
    /// What the tree of this profile's connection asked for.
    Tree {
        /// The profile whose connection the tree belongs to.
        profile_id: i64,
        /// What its tree asked for.
        ask: TreeAsk,
    },
}

/// What the connections panel is given to draw one frame: the saved profiles it lists, the
/// connections open under them, and what the app keeps around them.
pub struct Ctx<'a> {
    /// The saved connections, as the store holds them.
    pub profiles: &'a [Profile],
    /// How often the app read those profiles back: the panel lists them again when this changes.
    pub revision: u64,
    /// The open connections, each with the tree of its own connection.
    pub links: &'a mut [Link],
    /// The panel's filter box, kept by the app so it survives the frames the panel is closed.
    pub filter: &'a mut String,
    /// Why the connection of a profile could not be opened, shown under its row.
    pub failed: &'a HashMap<i64, String>,
    /// The connection the tab on screen runs on: what speed search searches when the user clicked no
    /// profile row.
    pub active: Option<i64>,
}

/// The saved profiles by folder, kept between frames, and below every open one the object tree of
/// its connection.
#[derive(Default)]
pub struct Panel {
    /// The folders and profiles the panel draws, as of the frame that last asked for them.
    listing: Listing,
    /// Whether the plain keys of a frame go to the speed search: set by a click in the panel, cleared
    /// by a click outside it.
    tree_active: bool,
    /// The profile whose row was clicked last in the panel: the connection speed search searches.
    scope: Option<i64>,
    /// The speed search of the object tree: what has been typed, what it hits, and which hit the tree
    /// shows.
    search: SpeedSearch,
}

impl Panel {
    /// One frame of the panel in `ui`: what it asks the app to do about the connections it shows.
    /// `look` is how the app wants every object tree drawn: view, lit kinds and the moment of the
    /// frame.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        ctx: Ctx<'_>,
        look: &mut TreeLook<'_>,
    ) -> Vec<TreeAction> {
        let Ctx {
            profiles,
            revision,
            links,
            filter,
            failed,
            active,
        } = ctx;
        self.listing.refresh(profiles, filter, revision);
        // Where this frame's click lands decides what speed search does with the next keys, and the
        // keys themselves are taken before the tree is drawn: the frame that asks the tree to show a
        // hit is the frame that shows it.
        let panel = ui.max_rect();
        let pressed = pressed(ui);
        let scope = speed_scope(links, self.scope.or(active));
        let keys = self.take_keys(ui, scope.is_some());
        if let Some(id) = scope
            && let Some(link) = links.iter_mut().find(|link| link_profile(link) == Some(id))
        {
            let Link { session, tree, .. } = link;
            let current = session
                .context
                .as_ref()
                .map(|context| context.database.as_str());
            if let Some(explorer) = tree.explorer_mut() {
                if keys.query_changed {
                    self.search.rank(explorer, current);
                }
                if keys.query_changed || keys.hit_changed {
                    self.search.show(explorer);
                }
            }
        }

        let folders = &self.listing.folders;
        // The connections whose row carries a tree of its own, and so a height of its own.
        let open: HashSet<i64> = links.iter().filter_map(link_profile).collect();
        let mut actions = Vec::new();

        ui.horizontal(|ui| {
            if ui.button(NEW_CONNECTION).clicked() {
                actions.push(TreeAction::New {
                    folder: String::new(),
                });
            }
            ui.add(
                egui::TextEdit::singleline(filter)
                    .hint_text(FILTER_HINT)
                    .desired_width(f32::INFINITY),
            );
        });

        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        // Every profile row, and the area it takes: where a click in the panel puts speed search.
        let mut branches: Vec<(i64, egui::Rect)> = Vec::new();
        let scrolled = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // A click on the pinned path is applied here, where the panel's scroll area can still
                // take it; the frame that drew the path had already closed it.
                let pending = ui
                    .ctx()
                    .data_mut(|data| data.remove_temp::<ScrolledTo>(egui::Id::unique(SCROLLED_TO)));
                if let Some(ScrolledTo(Some(rect))) = pending {
                    // The jump a click on the path asks for: the header it names lands at the top of the
                    // panel the frame after the click, without a glide over the rows in between.
                    ui.scroll_to_rect_animation(
                        rect,
                        Some(egui::Align::TOP),
                        egui::style::ScrollAnimation::none(),
                    );
                }
                for folder in folders {
                    // The folder a new connection in it belongs in: the empty one for the folderless.
                    let of = folder
                        .members
                        .first()
                        .map_or("", |member| profiles[member.at].folder.as_str());
                    let response = egui::CollapsingHeader::new(folder.header.as_str())
                        .id_salt(("folder", folder.header.as_str()))
                        .default_open(true)
                        .show(ui, |ui| {
                            show_members(
                                ui,
                                &folder.members,
                                profiles,
                                &open,
                                failed,
                                |ui, id, profile| {
                                    let branch =
                                        show_profile(ui, id, profile, links, look, &mut actions);
                                    // only the frame that was clicked wants to know where the rows
                                    // of a profile sit
                                    if pressed.is_some() {
                                        branches.push((id, branch));
                                    }
                                    // Why a connection the user asked for did not open, under the row
                                    // that asked for it.
                                    if let Some(message) = failed.get(&id) {
                                        let color = ui.visuals().error_fg_color;
                                        ui.colored_label(color, message);
                                    }
                                },
                            );
                        });
                    response.header_response.context_menu(|ui| {
                        if ui.button(NEW_IN_FOLDER).clicked() {
                            actions.push(TreeAction::New {
                                folder: of.to_owned(),
                            });
                            ui.close();
                        }
                        if ui.button(EXPORT).clicked() {
                            let ids = folder.members.iter().map(|member| member.id).collect();
                            actions.push(TreeAction::Export(ids));
                            ui.close();
                        }
                    });
                }
            });
        edge_hints(ui, &scrolled);
        // the pinned path is the user's to switch off
        if look.sticky_path {
            sticky_path(ui, &scrolled, &pinned_paths(links));
        }

        // A click in the panel hands its keys to the speed search and says which connection they
        // search; a click anywhere else takes them back.
        if let Some(pos) = pressed {
            self.tree_active = panel.contains(pos);
            self.scope = branches
                .iter()
                .find(|(_, rect)| rect.contains(pos))
                .map(|(id, _)| *id);
        }
        if !self.search.query.is_empty() {
            speed_overlay(ui, &self.search);
        }

        actions
    }

    /// The keys this frame gives the speed search, applied to it: while the panel is tree-active, no
    /// edit has the keyboard and an object tree is in scope, typed text builds the query, Backspace
    /// shortens it, Enter, F3 and Down move to the next hit, Shift+Enter, Shift+F3 and Up to the one
    /// before it, and Esc ends the search.
    fn take_keys(&mut self, ui: &egui::Ui, searching: bool) -> SpeedKeys {
        let mut keys = SpeedKeys::default();
        if !searching || !self.tree_active || ui.ctx().text_edit_focused() {
            return keys;
        }
        ui.input_mut(|input| {
            let typed: String = input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Text(text) if !text.chars().any(char::is_control) => {
                        Some(text.as_str())
                    }
                    _ => None,
                })
                .collect();
            if !typed.is_empty() {
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Text(_)));
                self.search.query.push_str(&typed);
                keys.query_changed = true;
            }
            if self.search.query.is_empty() {
                return;
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                self.search.query.clear();
                keys.query_changed = true;
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::Backspace) {
                self.search.query.pop();
                keys.query_changed = true;
            }
            for (modifiers, key, step) in MOVES {
                if input.consume_key(modifiers, key) {
                    self.search.step(step);
                    keys.hit_changed = true;
                    break;
                }
            }
        });
        if self.search.query.is_empty() {
            self.search.hits.clear();
            self.search.at = 0;
        }
        keys
    }
}

/// What the keys of one frame did to the speed search: whether its hits are no longer the ones the
/// query hits, and whether the tree has to move to another hit.
#[derive(Default)]
struct SpeedKeys {
    /// The query changed.
    query_changed: bool,
    /// The current hit moved.
    hit_changed: bool,
}

/// The speed search of the object tree: what has been typed, the objects it hits, and which of them
/// the tree shows.
#[derive(Default)]
struct SpeedSearch {
    /// What has been typed so far; empty while no search runs.
    query: String,
    /// The objects the query hits, best first.
    hits: Vec<Hit>,
    /// Which hit the tree shows.
    at: usize,
    /// How often the hits were ranked: a frame that only scrolls, or only moves between hits, ranks
    /// nothing.
    ranks: u64,
}

/// One object the speed search can land on: where the tree keeps it, and the part of its name the
/// query hits.
struct Hit {
    /// Database the object lives in, as the tree names it.
    database: String,
    /// Schema the object lives in.
    schema: String,
    /// Which kind of object it is: the tree only lists a kind whose chip is lit.
    kind: ObjectKind,
    /// The object to show.
    name: String,
    /// The part of its name the query hits.
    matched: Option<Range<usize>>,
}

impl SpeedSearch {
    /// The hits of `query` among the objects `explorer` has listed, best first: the database
    /// `current` queries run in before the others, each of them ranked by [`palette::rank`]. An empty
    /// query hits nothing, and a search costs one ranking however many frames it is drawn in.
    fn rank(&mut self, explorer: &Explorer, current: Option<&str>) {
        self.hits.clear();
        self.at = 0;
        if self.query.is_empty() {
            return;
        }
        self.ranks += 1;
        for (database, objects) in explorer.loaded_objects(current) {
            for object in palette::rank(&self.query, objects, usize::MAX) {
                self.hits.push(Hit {
                    database: database.to_owned(),
                    schema: object.schema.clone(),
                    kind: object.kind,
                    name: object.name.clone(),
                    matched: palette::matched_span(&self.query, &object.schema, &object.name),
                });
            }
        }
    }

    /// Moves the current hit `by` places, wrapping: the hit after the last one is the first.
    fn step(&mut self, by: i8) {
        if self.hits.is_empty() {
            return;
        }
        self.at = (self.at as isize + by as isize).rem_euclid(self.hits.len() as isize) as usize;
    }

    /// Asks the tree to show the current hit, or to stop lighting one while the query hits nothing.
    fn show(&self, explorer: &mut Explorer) {
        match self.hits.get(self.at) {
            Some(hit) => explorer.reveal(
                &hit.database,
                &hit.schema,
                hit.kind,
                &hit.name,
                hit.matched.clone(),
            ),
            None => explorer.clear_reveal(),
        }
    }
}

/// Where the primary button was pressed this frame, if it was: the point that decides whether the
/// panel is tree-active and which connection speed search searches.
fn pressed(ui: &egui::Ui) -> Option<egui::Pos2> {
    ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::PointerButton {
                pos,
                pressed: true,
                button: egui::PointerButton::Primary,
                ..
            } => Some(*pos),
            _ => None,
        })
    })
}

/// The connection speed search searches: `wanted`, when it is open and browses an object tree.
fn speed_scope(links: &[Link], wanted: Option<i64>) -> Option<i64> {
    links
        .iter()
        .find(|link| {
            wanted.is_some_and(|id| link_profile(link) == Some(id))
                && matches!(link.tree, Tree::Objects(_))
        })
        .and_then(link_profile)
}

/// The overlay at the bottom of the panel: what has been typed and which hit of how many the tree
/// shows; a query hitting nothing in what is loaded says so, and names the search that reaches the
/// databases that are not.
fn speed_overlay(ui: &egui::Ui, search: &SpeedSearch) {
    let panel = ui.max_rect();
    egui::Area::new(ui.make_persistent_id("speed search"))
        .fixed_pos(egui::pos2(panel.center().x, panel.bottom() - OVERLAY_INSET))
        .pivot(egui::Align2::CENTER_BOTTOM)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(icons::MAGNIFYING_GLASS);
                    if search.hits.is_empty() {
                        ui.label(NO_MATCH);
                    } else {
                        ui.label(search.query.as_str());
                        ui.weak(format!("{} / {}", search.at + 1, search.hits.len()));
                    }
                });
            });
        });
}

/// The folders and profiles the panel draws, as of the frame that last asked for them.
#[derive(Default)]
struct Listing {
    /// The filter box the listing was cut with.
    filter: String,
    /// The saved profiles the listing was built from: how many of them, and which revision.
    count: usize,
    revision: u64,
    /// The folders in the order the panel draws them, each with the profiles it holds.
    folders: Vec<Folder>,
    /// How often the listing was built: the frames that changed nothing did not build it.
    builds: u64,
}

/// One folder of the listing: the header it is drawn under, and the saved profiles it holds.
struct Folder {
    /// The header the folder is drawn under: its name behind the folder glyph.
    header: String,
    /// Its saved profiles in the order the panel draws them.
    members: Vec<Member>,
}

/// One saved profile of the listing: its store id, and where it sits in the saved profiles the
/// listing was built from.
struct Member {
    /// The store id of the profile.
    id: i64,
    /// Its place in the saved profiles the listing was built from.
    at: usize,
}

impl Listing {
    /// The listing to draw: the one already here while the saved profiles and the filter are what
    /// it was built from, a new one the frame after any of them changes.
    fn refresh(&mut self, profiles: &[Profile], filter: &str, revision: u64) {
        if self.filter == filter && self.revision == revision && self.count == profiles.len() {
            return;
        }
        let mut order: Vec<usize> = (0..profiles.len()).collect();
        order.sort_by(|a, b| list_order(&profiles[*a], &profiles[*b]));

        let mut folders: Vec<Folder> = Vec::new();
        for at in order {
            let profile = &profiles[at];
            // A profile the store has no row for is not listed, and a folder whose profiles all
            // miss the filter is left out.
            let Some(id) = profile.id else { continue };
            if !named(&profile.name, filter) {
                continue;
            }
            let header = format!("{} {}", icons::FOLDER, folder_label(profile));
            match folders.last_mut() {
                Some(folder) if folder.header == header => folder.members.push(Member { id, at }),
                _ => folders.push(Folder {
                    header,
                    members: vec![Member { id, at }],
                }),
            }
        }

        self.builds += 1;
        self.filter = filter.to_owned();
        self.count = profiles.len();
        self.revision = revision;
        self.folders = folders;
    }
}

/// The profiles of one folder: the rows the panel's viewport shows are laid out, the rows above it
/// and below it become the space they would take. A profile whose connection is open, or that
/// carries the reason a connection did not open, is drawn whole: what hangs under such a row is
/// not a row of the panel's fixed height.
fn show_members(
    ui: &mut egui::Ui,
    members: &[Member],
    profiles: &[Profile],
    open: &HashSet<i64>,
    failed: &HashMap<i64, String>,
    mut draw: impl FnMut(&mut egui::Ui, i64, &Profile),
) {
    let row = branch_row_height(ui);
    let view = ui.clip_rect();
    let whole = |member: &Member| open.contains(&member.id) || failed.contains_key(&member.id);

    let mut at = 0;
    while at < members.len() {
        if whole(&members[at]) {
            let member = &members[at];
            draw(ui, member.id, &profiles[member.at]);
            at += 1;
            continue;
        }
        // The run of rows of one height each that starts here.
        let end = members[at..]
            .iter()
            .position(&whole)
            .map_or(members.len(), |run| at + run);

        let above = view.min.y - ui.cursor().min.y;
        let mut space = 0.0;
        let mut next = at;
        while next < end && space + row <= above {
            space += row;
            next += 1;
        }
        ui.add_space(space);
        while next < end && ui.cursor().min.y <= view.max.y {
            let member = &members[next];
            draw(ui, member.id, &profiles[member.at]);
            next += 1;
        }
        ui.add_space((end - next) as f32 * row);
        at = end;
    }
}

/// The header paths every object tree in the panel laid out this frame: a tree that drew nothing
/// this frame has none, since its paths were taken with the frame before.
fn pinned_paths(links: &mut [Link]) -> Vec<StickyPath> {
    links
        .iter_mut()
        .filter_map(|link| link.tree.explorer_mut())
        .flat_map(|explorer| explorer.take_sticky_paths())
        .collect()
}

/// The path of the deepest header the list has scrolled past, drawn on a strip over the top of the
/// scroll area, so a long list never loses its bearings; clicking a part of it scrolls back to the
/// header that part names.
fn sticky_path(
    ui: &mut egui::Ui,
    scrolled: &egui::scroll_area::ScrollAreaOutput<()>,
    paths: &[StickyPath],
) {
    let view = scrolled.inner_rect;
    let Some(path) = paths
        .iter()
        .filter(|path| path.rect().max.y <= view.min.y)
        .max_by(|a, b| a.rect().max.y.total_cmp(&b.rect().max.y))
    else {
        return;
    };

    let height = branch_row_height(ui);
    let strip = egui::Rect::from_min_size(view.min, egui::vec2(view.width(), height));
    let painter = ui.painter();
    painter.rect_filled(strip, 0, ui.visuals().panel_fill);
    painter.line_segment(
        [strip.left_bottom(), strip.right_bottom()],
        egui::Stroke::new(1.0, ui.visuals().window_stroke.color),
    );

    let mut scrolled_to = None;
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt("sticky path")
            .max_rect(strip)
            .layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            let body = ui.text_style_height(&egui::TextStyle::Body);
            ui.add_space(((height - body).max(0.0) / 2.0).round());
            ui.horizontal(|ui| {
                ui.add_space(PATH_INSET);
                for (at, part) in path.levels.iter().enumerate() {
                    if at > 0 {
                        ui.weak(icons::CARET_RIGHT);
                    }
                    let response = theme::clickable(
                        ui.add(
                            egui::Label::new(part.label.clone())
                                .truncate()
                                .selectable(false)
                                .sense(egui::Sense::click()),
                        ),
                    );
                    if response.clicked() {
                        scrolled_to = Some(part.rect);
                    }
                }
            });
        },
    );
    if let Some(rect) = scrolled_to {
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique(SCROLLED_TO), ScrolledTo(Some(rect)));
        });
    }
}

/// Where a click on the pinned path asked the panel to scroll, for the frame that shows the scroll
/// area again.
#[derive(Clone, Default)]
struct ScrolledTo(Option<egui::Rect>);

/// A fade and a caret on the top edge of the scroll area when it is scrolled down, and on the
/// bottom edge while content continues below.
fn edge_hints(ui: &egui::Ui, scrolled: &egui::scroll_area::ScrollAreaOutput<()>) {
    let view = scrolled.inner_rect;
    let hidden_below = scrolled.content_size.y - scrolled.state.clamped_offset().y - view.height();
    if scrolled.state.clamped_offset().y > 0.5 {
        edge_hint(ui, view, true);
    }
    if hidden_below > 0.5 {
        edge_hint(ui, view, false);
    }
}

/// One edge hint: a fade from the panel colour and a caret, on the top or the bottom of `view`.
fn edge_hint(ui: &egui::Ui, view: egui::Rect, top: bool) {
    let painter = ui.painter().with_clip_rect(view);
    let solid = ui.visuals().panel_fill;
    let clear = solid.gamma_multiply(0.0);
    let height = HINT_HEIGHT.min(view.height());
    let (band, caret, edge, from, to) = if top {
        let band = egui::Rect::from_min_size(view.min, egui::vec2(view.width(), height));
        (band, icons::CARET_UP, band.center_top(), solid, clear)
    } else {
        let band = egui::Rect::from_min_max(egui::pos2(view.min.x, view.max.y - height), view.max);
        (band, icons::CARET_DOWN, band.center_bottom(), clear, solid)
    };
    let mut fade = egui::Mesh::default();
    fade.colored_vertex(band.left_top(), from);
    fade.colored_vertex(band.right_top(), from);
    fade.colored_vertex(band.right_bottom(), to);
    fade.colored_vertex(band.left_bottom(), to);
    fade.add_triangle(0, 1, 2);
    fade.add_triangle(0, 2, 3);
    painter.add(fade);
    let anchor = if top {
        egui::Align2::CENTER_TOP
    } else {
        egui::Align2::CENTER_BOTTOM
    };
    painter.text(
        edge,
        anchor,
        caret,
        egui::TextStyle::Body.resolve(ui.style()),
        ui.visuals().weak_text_color(),
    );
}

/// One profile: its colour, kind, name, environment, lock and plugs; expanded, the object tree of
/// a SQL connection or the key tree of a Redis one. Returns the area its rows take, which is where a
/// click in the panel puts speed search.
fn show_profile(
    ui: &mut egui::Ui,
    id: i64,
    profile: &Profile,
    links: &mut [Link],
    look: &mut TreeLook<'_>,
    actions: &mut Vec<TreeAction>,
) -> egui::Rect {
    let open = links.iter().any(|link| link_profile(link) == Some(id));
    let row = ui.make_persistent_id(("profile", id));

    let mut state = CollapsingState::load_with_default_open(ui.ctx(), row, open);
    if connection_arrived(ui, row, open) {
        state.set_open(true);
    }

    let header = state.show_header(ui, |ui| {
        colour_dot(ui, profile_color(profile));
        kind_glyph(ui, profile.kind);
        let name = theme::clickable(
            ui.add(
                egui::Label::new(&profile.name)
                    .selectable(false)
                    .sense(egui::Sense::click()),
            ),
        );
        theme::pill(ui, profile.environment.label(), profile_color(profile));
        if profile.cfg.read_only {
            theme::glyph(ui, icons::LOCK, "Read only");
        }
        let (plugs, state) = if open {
            (icons::PLUGS_CONNECTED, "Connected")
        } else {
            (icons::PLUGS, "Not connected")
        };
        theme::glyph(ui, plugs, state);
        name
    });

    let (arrow, header, body) = header.body(|ui| {
        let Some(link) = links.iter_mut().find(|link| link_profile(link) == Some(id)) else {
            return;
        };
        let Link {
            tree,
            session,
            favorites,
            recents,
            schema_marks,
            confirm_writes,
            ..
        } = link;
        // The database this connection runs its queries in, borrowed off the link the row already
        // holds: the frame copies nothing of it.
        let current = session
            .context
            .as_ref()
            .map(|context| context.database.as_str());
        let mut ctx = TreeCtx {
            current_db: current,
            favorites,
            recents,
            now_ms: look.now_ms,
            schema_marks,
            confirm_writes,
            view: look.view,
            row_counts: look.row_counts,
            recent: look.recent,
            kinds: &mut *look.kinds,
        };
        actions.extend(
            tree.show(ui, &mut ctx)
                .into_iter()
                .map(|ask| TreeAction::Tree {
                    profile_id: id,
                    ask,
                }),
        );
    });
    // the arrow of a closed profile connects it like its name does, so it asks for the hand too
    let arrow = theme::clickable(arrow);

    if header.inner.double_clicked() {
        actions.push(TreeAction::NewQuery(id));
    } else if !open && (header.inner.clicked() || arrow.clicked()) {
        actions.push(TreeAction::Connect(id));
    }

    header
        .response
        .container_context_menu(|ui| profile_menu(ui, id, open, actions));

    header
        .response
        .rect
        .union(body.map_or(egui::Rect::NOTHING, |body| body.response.rect))
}

/// What a profile offers in its context menu: a query on it, its connection, and its entry in the
/// store.
fn profile_menu(ui: &mut egui::Ui, id: i64, open: bool, actions: &mut Vec<TreeAction>) {
    if ui.button(NEW_QUERY).clicked() {
        actions.push(TreeAction::NewQuery(id));
        ui.close();
    }
    let (entry, asked) = if open {
        (DISCONNECT, TreeAction::Disconnect(id))
    } else {
        (CONNECT, TreeAction::Connect(id))
    };
    if ui.button(entry).clicked() {
        actions.push(asked);
        ui.close();
    }
    if ui.button(EDIT).clicked() {
        actions.push(TreeAction::Edit(id));
        ui.close();
    }
    if ui.button(DUPLICATE).clicked() {
        actions.push(TreeAction::Duplicate(id));
        ui.close();
    }
    if ui.button(EXPORT).clicked() {
        actions.push(TreeAction::Export(vec![id]));
        ui.close();
    }
    if ui.button(DELETE).clicked() {
        actions.push(TreeAction::Delete(id));
        ui.close();
    }
}

/// The dot a profile's colour is carried in, in front of its name.
fn colour_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(2.0 * DOT_RADIUS, 2.0 * DOT_RADIUS),
        egui::Sense::hover(),
    );
    ui.painter().circle_filled(rect.center(), DOT_RADIUS, color);
}

/// The glyph a profile row carries for the kind of datasource it points at, named after the kind.
fn kind_glyph(ui: &mut egui::Ui, kind: Kind) {
    theme::glyph(ui, icons::kind_icon(kind), kind.display());
}

/// The profile a connection was made from, None for a connection the store has no profile for.
fn link_profile(link: &Link) -> Option<i64> {
    link.profile.id
}

/// Does `name` hold `filter` somewhere, ignoring case? An empty filter names every profile.
fn named(name: &str, filter: &str) -> bool {
    filter.is_empty()
        || name
            .char_indices()
            .any(|(start, _)| starts_with(&name[start..], filter))
}

/// Does `name` start with `filter`, ignoring case?
fn starts_with(name: &str, filter: &str) -> bool {
    let mut letters = name.chars().flat_map(char::to_lowercase);
    filter
        .chars()
        .flat_map(char::to_lowercase)
        .all(|letter| letters.next() == Some(letter))
}

/// Whether this is the frame the connection of a profile arrived: then its branch opens itself,
/// while a branch the user collapsed since stays collapsed.
fn connection_arrived(ui: &egui::Ui, row: egui::Id, open: bool) -> bool {
    let was_open = ui.ctx().data_mut(|data| {
        let was_open = data.get_temp::<bool>(row).unwrap_or(open);
        data.insert_temp(row, open);
        was_open
    });
    open && !was_open
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64};
    use std::sync::mpsc;

    use super::*;
    use crate::conn::config::{ConnConfig, DbKey};
    use crate::db::catalog::{DbObject, Item, Node, ObjectKind};
    use crate::db::protocol::{Command, Event};
    use crate::db::worker::WorkerHandle;
    use crate::es::protocol::EsCommand;
    use crate::kv::protocol::KvCommand;
    use crate::store::profiles::{Auth, Environment, Kind};
    use crate::store::settings::{TextSize, TreeView};
    use crate::ui::explorer::ExplorerAction;
    use crate::ui::explorer::GROUPED_KINDS;
    use crate::ui::explorer::name_of;
    use crate::ui::index_tree::IndexTreeAction;
    use crate::ui::key_tree::KeyTreeAction;
    use crate::ui::link::Backend;
    use crate::ui::link::HealthPoll;
    use crate::ui::profiles::environment_color;
    use crate::ui::session::Session;
    use crate::ui::tree::Tree;

    /// A saved profile in `folder`, pointing at a server nobody is on.
    fn profile(id: i64, folder: &str, name: &str, environment: Environment) -> Profile {
        Profile {
            id: Some(id),
            folder: folder.into(),
            name: name.into(),
            environment,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "example.test".into(),
                port: 1433,
                database: None,
                user: "sa".into(),
                password: String::new(),
                trust_cert: true,
                encrypt: true,
                read_only: true,
                auth: Auth::Password,

                ..ConnConfig::default()
            },
            kind: Kind::Mssql,
            color: None,
        }
    }

    /// The open connection of `profile`, on channels nobody answers.
    fn link(profile: &Profile) -> Link {
        let (commands, sent) = mpsc::channel();
        let (events, received) = mpsc::channel();
        drop((sent, events));
        Link {
            profile: profile.clone(),
            backend: Backend::Sql(WorkerHandle {
                commands,
                events: received,
                cancel: Arc::new(AtomicBool::new(false)),
                allowance: Arc::new(AtomicU64::new(u64::MAX)),
            }),
            session: Session::default(),
            tree: Tree::new(Kind::Mssql),
            favorites: BTreeMap::new(),
            recents: BTreeMap::new(),
            schema_marks: BTreeMap::new(),
            confirm_writes: BTreeMap::new(),
            catalog: HashMap::new(),
            catalog_pending: None,
            topic_schemas: BTreeMap::new(),
            override_on: false,
            cancelling: false,
            health: None,
            health_poll: HealthPoll::default(),
            session_set: Default::default(),
        }
    }

    /// The width of the handle of a solid scroll bar.
    const SOLID_BAR_WIDTH: f32 = 6.0;

    /// What one frame of the panel did: what it asked for, and what it painted where.
    struct Drawn {
        actions: Vec<TreeAction>,
        painted: Vec<(String, egui::Rect)>,
        dots: Vec<(egui::Rect, egui::Color32)>,
        bars: Vec<egui::Rect>,
        strips: Vec<egui::Rect>,
        runs: Vec<(egui::Rect, Vec<(String, egui::Color32)>)>,
        /// The rectangles the frame filled, with the colour it filled them in: a revealed row is lit
        /// by one of them.
        bands: Vec<(egui::Rect, egui::Color32)>,
        /// The parts of painted text carried on a background, as the search marks the letters it
        /// hit.
        marks: Vec<(String, egui::Color32)>,
        /// The input events the panel left for the rest of the app: a key the panel has no use for
        /// stays where the next widget can take it.
        left: Vec<egui::Event>,
    }

    impl Drawn {
        /// Every text the panel painted this frame.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// Where this frame drew `wanted`: the object tree draws a kind glyph in front of the names
        /// of its rows, and a test names a row by its name.
        fn rect(&self, wanted: &str) -> egui::Rect {
            self.painted
                .iter()
                .find(|(text, _)| text == wanted || name_of(text) == wanted)
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
        }

        /// Where this frame drew `wanted` at or below `top`, if it drew it there at all: a header
        /// row that scrolled out of view is still painted, clipped, above the panel, and the pinned
        /// path draws the same label as the row it names.
        fn below(&self, wanted: &str, top: f32) -> Option<egui::Rect> {
            self.painted
                .iter()
                .filter(|(text, _)| text == wanted || name_of(text) == wanted)
                .map(|(_, rect)| *rect)
                .find(|rect| rect.min.y >= top - 1.0)
        }

        /// Where this frame drew `wanted` at or below `top`.
        fn rect_below(&self, wanted: &str, top: f32) -> egui::Rect {
            self.below(wanted, top)
                .unwrap_or_else(|| panic!("{wanted} is drawn below {top}: {:?}", self.texts()))
        }

        /// The centre of the `wanted` text: the point to click to hit it.
        fn center(&self, wanted: &str) -> egui::Pos2 {
            self.rect(wanted).center()
        }

        /// The point that hits the arrow in front of the row named `wanted`: the arrow owns the
        /// indent before the row's colour dot, and nothing else in the row.
        fn arrow_of(&self, ctx: &egui::Context, wanted: &str) -> egui::Pos2 {
            let name = self.rect(wanted);
            let dot = self.dot_on_row(name.center().y);
            let spacing = ctx.global_style();
            egui::pos2(
                dot.left() - spacing.spacing.item_spacing.x - spacing.spacing.indent / 2.0,
                name.center().y,
            )
        }

        /// The colour dot drawn on the row whose centre sits at `y`.
        fn dot_on_row(&self, y: f32) -> egui::Rect {
            self.dots
                .iter()
                .find(|(dot, _)| (dot.center().y - y).abs() < 2.0)
                .map(|(dot, _)| *dot)
                .unwrap_or_else(|| panic!("the row at y {y} carries a colour dot"))
        }

        /// The parts of the text this frame painted at `rect`, each in the colour it is painted in.
        fn runs_at(&self, rect: egui::Rect) -> &[(String, egui::Color32)] {
            self.runs
                .iter()
                .find(|(at, _)| *at == rect)
                .map(|(_, runs)| runs.as_slice())
                .unwrap_or_else(|| panic!("{rect:?} is painted in parts"))
        }

        /// Whether this frame lit a band over `at` in `fill`: the reveal paints the whole width of
        /// the row it shows.
        fn lit_at(&self, at: egui::Pos2, fill: egui::Color32) -> bool {
            self.bands
                .iter()
                .any(|(rect, got)| rect.contains(at) && *got == fill)
        }

        /// Whether this frame carried `part` on a background: the letters a search hits.
        fn marked(&self, part: &str, background: egui::Color32) -> bool {
            self.marks
                .iter()
                .any(|(text, got)| text == part && *got == background)
        }

        /// The profiles a frame asked a connection for.
        fn connects(&self) -> Vec<i64> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TreeAction::Connect(id) => Some(*id),
                    _ => None,
                })
                .collect()
        }

        /// The profiles a frame asked a query tab for.
        fn queries(&self) -> Vec<i64> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TreeAction::NewQuery(id) => Some(*id),
                    _ => None,
                })
                .collect()
        }

        /// The folders a frame asked a new connection for.
        fn news(&self) -> Vec<String> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TreeAction::New { folder } => Some(folder.clone()),
                    _ => None,
                })
                .collect()
        }

        /// What a frame asked of an object tree: the profile it came from and what that tree asked.
        fn explorer_asks(&self) -> Vec<(i64, Node)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TreeAction::Tree {
                        profile_id,
                        ask: TreeAsk::Objects(ExplorerAction::Send(Command::Explore { node, .. })),
                    } => Some((*profile_id, node.clone())),
                    _ => None,
                })
                .collect()
        }

        /// The profiles a frame asked a single profile action for.
        fn profile_actions(&self) -> Vec<(TreeActionKind, i64)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    TreeAction::Connect(id) => Some((TreeActionKind::Connect, *id)),
                    TreeAction::Disconnect(id) => Some((TreeActionKind::Disconnect, *id)),
                    TreeAction::NewQuery(id) => Some((TreeActionKind::NewQuery, *id)),
                    TreeAction::Edit(id) => Some((TreeActionKind::Edit, *id)),
                    TreeAction::Duplicate(id) => Some((TreeActionKind::Duplicate, *id)),
                    TreeAction::Delete(id) => Some((TreeActionKind::Delete, *id)),
                    _ => None,
                })
                .collect()
        }
    }

    /// Which store or connection action a frame asked for, so a test can name it without needing
    /// `Debug` on the action itself.
    #[derive(PartialEq, Eq, Debug)]
    enum TreeActionKind {
        Connect,
        Disconnect,
        NewQuery,
        Edit,
        Duplicate,
        Delete,
    }

    /// One frame of the panel in `ctx`, with `events` as its only input.
    fn frame(
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_in(
            egui::vec2(400.0, 600.0),
            profiles,
            links,
            filter,
            ctx,
            events,
        )
    }

    /// `frame_at` in a window of `size` at the frame time egui assumes when a test gives it none.
    fn frame_in(
        size: egui::Vec2,
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_at(size, 1.0 / 60.0, profiles, links, filter, ctx, events)
    }

    /// How the app draws the tree: the switches of the Preferences menu a frame draws with.
    #[derive(Clone, Copy)]
    struct Switches {
        sticky_path: bool,
        row_counts: bool,
        recent: bool,
    }

    impl Switches {
        /// The app before the user touched the Preferences menu: everything the tree has on.
        const ON: Switches = Switches {
            sticky_path: true,
            row_counts: true,
            recent: true,
        };
    }

    /// How one frame of the panel is drawn: the window it is drawn in, how far the clock moved
    /// since the frame before, the switches the tree draws with, and the revision of the saved
    /// profiles the frame lists.
    #[derive(Clone, Copy)]
    struct At {
        size: egui::Vec2,
        dt: f32,
        switches: Switches,
        revision: u64,
    }

    /// The panel one test frame draws: the panel itself, and the saved profiles, connections and
    /// connect failures the app hands it.
    struct Pane<'a> {
        panel: &'a mut Panel,
        profiles: &'a [Profile],
        links: &'a mut [Link],
        filter: &'a mut String,
        failed: &'a HashMap<i64, String>,
        active: Option<i64>,
    }

    /// One frame of `pane` in `at`, with `events` as its only input.
    fn frame_pane(
        at: At,
        pane: &mut Pane<'_>,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let At {
            size,
            dt,
            switches,
            revision,
        } = at;
        let mut actions = Vec::new();
        let mut left = Vec::new();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                predicted_dt: dt,
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                let mut kinds = GROUPED_KINDS;
                let mut look = TreeLook {
                    view: TreeView::Grouped,
                    sticky_path: switches.sticky_path,
                    row_counts: switches.row_counts,
                    recent: switches.recent,
                    kinds: &mut kinds,
                    now_ms: 0,
                };
                actions = pane.panel.show(
                    ui,
                    Ctx {
                        profiles: pane.profiles,
                        revision,
                        links: &mut *pane.links,
                        filter: &mut *pane.filter,
                        failed: pane.failed,
                        active: pane.active,
                    },
                    &mut look,
                );
                left = ui.input(|input| input.events.clone());
            },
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
        let dots = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Circle(circle) => Some((
                    egui::Rect::from_center_size(
                        circle.center,
                        egui::vec2(2.0 * circle.radius, 2.0 * circle.radius),
                    )
                    .expand(circle.stroke.width),
                    circle.fill,
                )),
                _ => None,
            })
            .collect();
        let bars = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill.a() > 0 && (rect.rect.width() - SOLID_BAR_WIDTH).abs() < 0.5 =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect();
        let strips = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill.a() > 0
                        && rect.corner_radius == egui::CornerRadius::ZERO
                        && rect.rect.width() > 100.0 =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect();
        let runs = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if clipped.shape.visual_bounding_rect().is_finite() => {
                    let job = &text.galley.job;
                    let runs = job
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
                    Some((clipped.shape.visual_bounding_rect(), runs))
                }
                _ => None,
            })
            .collect();
        let bands = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill.a() > 0 => Some((rect.rect, rect.fill)),
                _ => None,
            })
            .collect();
        let marks = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(&text.galley.job),
                _ => None,
            })
            .flat_map(|job| {
                job.sections.iter().filter_map(|section| {
                    (section.format.background != egui::Color32::TRANSPARENT).then_some((
                        job.text[section.byte_range.start.0..section.byte_range.end.0].to_owned(),
                        section.format.background,
                    ))
                })
            })
            .collect();
        output.drop_without_applying_deltas();
        Drawn {
            actions,
            painted,
            dots,
            bars,
            strips,
            runs,
            bands,
            marks,
            left,
        }
    }

    /// `frame_pane` on `profiles` with `links` open and no connection failing; `panel` is the panel
    /// the frame belongs to, so it keeps its listing over the frames of one test.
    fn frame_switched(
        at: At,
        panel: &mut Panel,
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let failed = HashMap::new();
        frame_pane(
            at,
            &mut Pane {
                panel,
                profiles,
                links,
                filter,
                failed: &failed,
                active: None,
            },
            ctx,
            events,
        )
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

    /// One frame of the panel in a window of `size` that advanced `dt` seconds: egui's scroll
    /// physics read a frame time, and without one a wheel notch keeps its momentum for hundreds of
    /// frames.
    fn frame_at(
        size: egui::Vec2,
        dt: f32,
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_switched(
            At {
                size,
                dt,
                switches: Switches::ON,
                revision: 0,
            },
            &mut Panel::default(),
            profiles,
            links,
            filter,
            ctx,
            events,
        )
    }

    /// A context that draws a branch open the frame it is opened: egui tweens a branch open over
    /// `animation_time`, so a test would have to run frames of advancing time before the row it
    /// wants to click is on screen.
    fn ctx_without_animation() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.global_style_mut(|style| style.animation_time = 0.0);
        ctx
    }

    /// Click the box hinted `hint` and type `text` into it.
    fn type_in(
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        hint: &str,
        text: &str,
    ) {
        let drawn = frame(profiles, links, filter, ctx, Vec::new());
        frame(profiles, links, filter, ctx, click_at(drawn.center(hint)));
        let typed = text
            .chars()
            .map(|letter| egui::Event::Text(letter.to_string()));
        frame(profiles, links, filter, ctx, typed.collect());
    }

    /// Right-click the row named `row` and press its menu entry `entry`: the frame that answers.
    fn menu(
        profiles: &[Profile],
        links: &mut [Link],
        filter: &mut String,
        ctx: &egui::Context,
        row: &str,
        entry: &str,
    ) -> Drawn {
        let drawn = frame(profiles, links, filter, ctx, Vec::new());
        frame(
            profiles,
            links,
            filter,
            ctx,
            right_click_at(drawn.center(row)),
        );
        let drawn = frame(profiles, links, filter, ctx, Vec::new());
        frame(profiles, links, filter, ctx, click_at(drawn.center(entry)))
    }

    /// The panel opened on `profiles`, with `links` open, at the frame that draws them.
    fn panel(profiles: &[Profile], links: &mut [Link], ctx: &egui::Context) -> Drawn {
        let mut filter = String::new();
        frame(profiles, links, &mut filter, ctx, Vec::new())
    }

    /// `count` saved profiles in one folder, named `prefix 0000`, `prefix 0001`, …: a folder long
    /// enough to run past the panel, whose rows a test can pick out by name.
    fn seeds(from: i64, count: i64, folder: &str, prefix: &str) -> Vec<Profile> {
        (from..from + count)
            .map(|at| profile(at, folder, &format!("{prefix} {at:04}"), Environment::Test))
            .collect()
    }

    /// The rows a frame painted under `prefix`, by their number in `seeds` and where they were
    /// painted, top of the panel first.
    fn painted_rows(drawn: &Drawn, prefix: &str) -> Vec<(i64, f32)> {
        let mut rows = drawn
            .painted
            .iter()
            .filter_map(|(text, rect)| {
                let at = text.strip_prefix(&format!("{prefix} "))?.parse().ok()?;
                Some((at, rect.min.y))
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));
        rows
    }

    /// How far the panel's list is scrolled: egui's own idea of where the frame stands.
    fn scrolled(ctx: &egui::Context) -> f32 {
        ctx.data(|data| {
            data.iter_temp_by_type::<egui::scroll_area::State>()
                .map(|state| state.clamped_offset().y)
                .fold(0.0, f32::max)
        })
    }

    /// How many widgets the frame just drawn laid out, over every layer.
    fn laid_out(ctx: &egui::Context) -> usize {
        ctx.viewport(|state| {
            state
                .prev_pass
                .widgets
                .layers()
                .map(|(_, rects)| rects.len())
                .sum::<usize>()
        })
    }

    // The panel is built from this list: a filter that leaves a folder with nothing in it paints a
    // header over an empty branch, a case-sensitive one hides "orders" from someone typing
    // "Orders", one that only looks at the start of a name hides "orders dev" from "dev", and an
    // unsorted one splits a folder in two pieces.
    #[test]
    fn the_panel_groups_saved_profiles_by_folder_and_filters_their_names() {
        let profiles = [
            profile(1, "ops", "cache", Environment::Production),
            profile(2, "clients", "orders tst", Environment::Test),
            profile(3, "clients", "orders dev", Environment::Dev),
            profile(4, "clients", "billing", Environment::Dev),
        ];
        let ctx = ctx_without_animation();

        let folders = |filter: &str| {
            let mut filter = filter.to_owned();
            let mut links: [Link; 0] = [];
            let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
            // what the panel painted, in the order it painted it: a folder header and the names of
            // the profiles under it
            let mut rows = drawn
                .painted
                .iter()
                .filter(|(text, _)| {
                    text.starts_with(icons::FOLDER)
                        || profiles.iter().any(|profile| text == &profile.name)
                })
                .collect::<Vec<_>>();
            rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
            let mut lines: Vec<String> = Vec::new();
            for (text, _) in rows {
                match text.strip_prefix(icons::FOLDER) {
                    Some(folder) => lines.push(format!("{}:", folder.trim())),
                    None => {
                        if let Some(line) = lines.last_mut() {
                            line.push(' ');
                            line.push_str(text);
                        }
                    }
                }
            }
            lines
        };

        assert_eq!(
            folders(""),
            ["clients: billing orders dev orders tst", "ops: cache",]
        );
        assert_eq!(folders("ORDER"), ["clients: orders dev orders tst"]);
        assert_eq!(folders("rders"), ["clients: orders dev orders tst"]);
        assert_eq!(folders("dev"), ["clients: orders dev"]);
        assert_eq!(folders("cache"), ["ops: cache"]);
        assert!(folders("nothing").is_empty());
        assert!(
            folders("orders dev and more").is_empty(),
            "a filter longer than the name matches nothing"
        );
    }

    // Every action the panel asks for names a profile by id: a profile the store has no row for
    // yet would be listed with menu entries that point at nothing.
    #[test]
    fn a_profile_the_store_has_no_row_for_is_not_listed() {
        let draft = Profile {
            id: None,
            ..profile(1, "clients", "draft", Environment::Local)
        };
        let profiles = [draft];
        let mut links: [Link; 0] = [];
        let drawn = panel(&profiles, &mut links, &egui::Context::default());
        assert!(
            !drawn.texts().contains(&"draft"),
            "a profile with no store row is not listed: {:?}",
            drawn.texts()
        );
    }

    // an action leaking every frame, e.g. a click guard dropped, opens a connection or a tab per
    // frame in front of the user.
    #[test]
    fn a_frame_without_a_press_asks_for_nothing() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];

        let drawn = panel(&profiles, &mut [], &ctx);
        assert!(drawn.actions.is_empty());
    }

    // the row is the way into a connection from the panel: a name that senses no click, or an
    // arrow that never asks, leaves a closed profile to its context menu alone.
    #[test]
    fn a_click_on_a_closed_profile_asks_to_connect_it() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Production)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        let name = drawn.center("example");
        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, click_at(name));
        assert_eq!(drawn.connects(), [1], "a click on the name");

        let arrow = drawn.arrow_of(&ctx, "example");
        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, click_at(arrow));
        assert_eq!(drawn.connects(), [1], "a click on the arrow");
        assert!(drawn.queries().is_empty(), "a single click opens no tab");
    }

    // a click on a profile that is already connected only selects it: without the guard on the open
    // state, clicking to collapse an open tree sends a reconnect for a server that is already there.
    #[test]
    fn a_click_on_an_open_profile_asks_for_nothing() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut links = [link(&profiles[0])];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut links, &ctx);
        let name = drawn.center("example");
        let arrow = drawn.arrow_of(&ctx, "example");

        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, click_at(name));
        assert!(drawn.connects().is_empty(), "the name of an open profile");

        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, click_at(arrow));
        assert!(drawn.connects().is_empty(), "the arrow of an open profile");
    }

    // a double-click is the fast way to a query on a server, open or not: a row that answers the
    // second click with a connect, or that never sees the double at all, leaves the user one click
    // short of a tab.
    #[test]
    fn a_double_click_on_a_profile_asks_for_a_query_on_it() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut links = [link(&profiles[0])];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut links, &ctx);
        let name = drawn.center("example");
        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, click_at(name));
        assert!(drawn.queries().is_empty(), "the first click opens nothing");

        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, click_at(name));
        assert_eq!(drawn.queries(), [1]);
        assert!(
            drawn.connects().is_empty(),
            "the double-click asks for no connect"
        );

        // a context of its own: egui counts clicks over the frames of one context, so the pair of
        // clicks above would make the pair below a third click and no double at all.
        let fresh = ctx_without_animation();
        let closed = [profile(3, "clients", "gamma", Environment::Local)];
        let drawn = panel(&closed, &mut [], &fresh);
        let name = drawn.center("gamma");
        let drawn = frame(&closed, &mut [], &mut filter, &fresh, click_at(name));
        assert_eq!(
            drawn.connects(),
            [3],
            "the first click of the pair connects it"
        );

        let drawn = frame(&closed, &mut [], &mut filter, &fresh, click_at(name));
        assert_eq!(drawn.queries(), [3], "the second asks for a query on it");
        assert!(
            drawn.connects().is_empty(),
            "a closed profile is not asked for twice"
        );
    }

    // the object tree of a connection hangs under its own profile: an action wrapped with the id of
    // another connection sends its commands to the wrong server.
    #[test]
    fn an_open_profile_shows_its_tree_and_wraps_every_action_with_its_id() {
        let ctx = ctx_without_animation();
        let first = profile(1, "clients", "alpha", Environment::Acceptance);
        let second = profile(2, "clients", "beta", Environment::Acceptance);
        let profiles = [first.clone(), second.clone()];
        let mut links = [link(&first), link(&second)];

        let drawn = panel(&profiles, &mut links, &ctx);

        assert_eq!(
            drawn.explorer_asks(),
            [(1, Node::Databases), (2, Node::Databases)],
            "each tree lists its own databases as its first level"
        );
    }

    // a connection that arrives while its profile is drawn closed opens its own branch: without
    // it, the object tree the user just connected for stays hidden behind a click.
    #[test]
    fn a_connection_that_arrives_opens_its_profile() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        assert!(drawn.explorer_asks().is_empty(), "closed: no tree");

        let mut links = [link(&profiles[0])];
        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
        assert_eq!(
            drawn.explorer_asks(),
            [(1, Node::Databases)],
            "the branch opened itself and its tree lists its databases"
        );
    }

    // a branch the user collapsed stays collapsed: one that forces itself open every frame it is
    // connected takes the tree away from a user who is done looking at it.
    #[test]
    fn a_branch_the_user_collapses_stays_collapsed() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut filter = String::new();

        panel(&profiles, &mut [], &ctx);
        let mut links = [link(&profiles[0])];
        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
        let arrow = drawn.arrow_of(&ctx, "example");

        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, click_at(arrow));
        assert!(drawn.connects().is_empty(), "collapsing connects nothing");

        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
        assert!(
            drawn.explorer_asks().is_empty(),
            "the collapse stays: no tree, no ask"
        );
    }

    // the menu is where a connection is closed and a profile edited, copied or removed: a menu
    // hung on the wrong response never opens on a right click, and one that always offers Connect
    // leaves an open connection no way to close.
    #[test]
    fn right_clicking_a_profile_offers_its_actions() {
        let ctx = ctx_without_animation();
        let closed = profile(1, "clients", "alpha", Environment::Acceptance);
        let open = profile(2, "clients", "beta", Environment::Test);
        let profiles = [closed.clone(), open.clone()];
        let mut links = [link(&open)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut links, &ctx);
        frame(
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            right_click_at(drawn.center("alpha")),
        );
        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
        for entry in [NEW_QUERY, CONNECT, EDIT, DUPLICATE, DELETE] {
            assert!(
                drawn.texts().contains(&entry),
                "{entry}: {:?}",
                drawn.texts()
            );
        }
        assert!(
            !drawn.texts().contains(&DISCONNECT),
            "a closed profile offers no disconnect"
        );

        let drawn = frame(
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            click_at(drawn.center(DELETE)),
        );
        assert_eq!(drawn.profile_actions(), [(TreeActionKind::Delete, 1)]);

        let drawn = panel(&profiles, &mut links, &ctx);
        frame(
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            right_click_at(drawn.center("beta")),
        );
        let drawn = frame(&profiles, &mut links, &mut filter, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&DISCONNECT) && !drawn.texts().contains(&CONNECT),
            "an open profile is closed from its menu: {:?}",
            drawn.texts()
        );
        let drawn = frame(
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            click_at(drawn.center(DISCONNECT)),
        );
        assert_eq!(drawn.profile_actions(), [(TreeActionKind::Disconnect, 2)]);
    }

    // every entry has to answer with its own action: one arm wired to the wrong variant copies a
    // profile the user meant to edit, or opens a tab where a connection was asked for.
    #[test]
    fn each_menu_entry_asks_its_own_action() {
        let ctx = ctx_without_animation();
        let closed = profile(1, "clients", "alpha", Environment::Acceptance);
        let open = profile(2, "clients", "beta", Environment::Acceptance);
        let profiles = [closed, open.clone()];
        let mut links = [link(&open)];
        let mut filter = String::new();

        for (entry, asked) in [
            (NEW_QUERY, TreeActionKind::NewQuery),
            (CONNECT, TreeActionKind::Connect),
            (EDIT, TreeActionKind::Edit),
            (DUPLICATE, TreeActionKind::Duplicate),
            (DELETE, TreeActionKind::Delete),
        ] {
            let drawn = menu(&profiles, &mut links, &mut filter, &ctx, "alpha", entry);
            assert_eq!(drawn.profile_actions(), [(asked, 1)], "{entry}");
        }

        let drawn = menu(&profiles, &mut links, &mut filter, &ctx, "beta", DISCONNECT);
        assert_eq!(drawn.profile_actions(), [(TreeActionKind::Disconnect, 2)]);
    }

    // a folder knows which folder a new connection belongs in: a menu that never opens, or one
    // that asks without the folder, drops every new profile out of the folder it was made from.
    #[test]
    fn a_folder_menu_asks_for_a_connection_in_that_folder() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        let folder = format!("{} clients", icons::FOLDER);
        frame(
            &profiles,
            &mut [],
            &mut filter,
            &ctx,
            right_click_at(drawn.center(&folder)),
        );
        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&NEW_IN_FOLDER),
            "{NEW_IN_FOLDER}: {:?}",
            drawn.texts()
        );

        let drawn = frame(
            &profiles,
            &mut [],
            &mut filter,
            &ctx,
            click_at(drawn.center(NEW_IN_FOLDER)),
        );
        assert_eq!(drawn.news(), ["clients".to_owned()]);

        let drawn = frame(
            &profiles,
            &mut [],
            &mut filter,
            &ctx,
            click_at(drawn.center(NEW_CONNECTION)),
        );
        assert_eq!(drawn.news(), [String::new()]);
    }

    // the folderless profiles are labelled "(no folder)" but a new connection beside them belongs
    // in no folder: asking for a folder named after the label invents a folder the form never shows.
    #[test]
    fn the_folderless_menu_asks_for_a_connection_in_no_folder() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "", "example", Environment::Acceptance)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        let header = format!("{} (no folder)", icons::FOLDER);
        frame(
            &profiles,
            &mut [],
            &mut filter,
            &ctx,
            right_click_at(drawn.center(&header)),
        );
        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, Vec::new());
        let drawn = frame(
            &profiles,
            &mut [],
            &mut filter,
            &ctx,
            click_at(drawn.center(NEW_IN_FOLDER)),
        );
        assert_eq!(drawn.news(), [String::new()]);
    }

    // the folders are how a long list of connections is put away: a header that never collapses
    // leaves every folder open at once, and one that starts closed hides the connections under it.
    #[test]
    fn a_folder_hides_its_profiles_when_collapsed() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        let header = drawn.center(&format!("{} clients", icons::FOLDER));

        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, click_at(header));
        assert!(
            !drawn.texts().contains(&"example"),
            "the header closed the folder: {:?}",
            drawn.texts()
        );

        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, click_at(header));
        assert!(drawn.texts().contains(&"example"), "and opened it again");
    }

    // the box feeds the list below it: text typed into a filter the panel never reads leaves
    // every profile on screen while the user believes the list is narrowed down.
    #[test]
    fn the_filter_box_narrows_the_panel_to_the_profiles_it_names() {
        let ctx = ctx_without_animation();
        let profiles = [
            profile(1, "clients", "alpha", Environment::Acceptance),
            profile(2, "clients", "beta", Environment::Test),
        ];
        let mut filter = String::new();

        type_in(&profiles, &mut [], &mut filter, &ctx, FILTER_HINT, "beta");

        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, Vec::new());
        assert_eq!(filter, "beta", "the panel keeps what is typed");
        assert!(drawn.texts().contains(&"beta"));
        assert!(!drawn.texts().contains(&"alpha"), "{:?}", drawn.texts());
    }

    // a frame that changes nothing may not sort the saved profiles and group them by folder again:
    // with a thousand of them that is what makes every frame of the window heavy.
    #[test]
    fn the_listing_is_built_again_only_when_the_filter_or_the_profiles_change() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "alpha", Environment::Test)];
        let edited = [profile(1, "clients", "alpha two", Environment::Test)];
        let mut links: [Link; 0] = [];
        let mut filter = String::new();
        let mut panel = Panel::default();
        let at = At {
            size: egui::vec2(400.0, 600.0),
            dt: 1.0 / 60.0,
            switches: Switches::ON,
            revision: 0,
        };

        for _ in 0..10 {
            frame_switched(
                at,
                &mut panel,
                &profiles,
                &mut links,
                &mut filter,
                &ctx,
                Vec::new(),
            );
        }
        assert_eq!(panel.listing.builds, 1, "ten idle frames build it once");

        filter = "alpha".to_owned();
        for _ in 0..4 {
            frame_switched(
                at,
                &mut panel,
                &profiles,
                &mut links,
                &mut filter,
                &ctx,
                Vec::new(),
            );
        }
        assert_eq!(
            panel.listing.builds, 2,
            "a filter typed in builds it once more"
        );

        // the app read the profiles back after an edit, so it lists them on a revision of its own
        let at = At { revision: 1, ..at };
        let drawn = frame_switched(
            at,
            &mut panel,
            &edited,
            &mut links,
            &mut filter,
            &ctx,
            Vec::new(),
        );
        assert_eq!(
            panel.listing.builds, 3,
            "an edit to the profiles builds it again"
        );
        assert!(
            drawn.texts().contains(&"alpha two"),
            "and the frame lists what the profiles are now: {:?}",
            drawn.texts()
        );

        // a profile the app gained without a revision of its own: the listing still notices the
        // number of profiles it was handed, so it cannot keep a row that is not there
        let grown = [
            edited[0].clone(),
            profile(2, "clients", "also", Environment::Test),
        ];
        frame_switched(
            at,
            &mut panel,
            &grown,
            &mut links,
            &mut filter,
            &ctx,
            Vec::new(),
        );
        assert_eq!(
            panel.listing.builds, 4,
            "a different number of profiles on the same revision builds it again"
        );
    }

    // a folder longer than the panel: a frame lays out the rows its viewport shows, and the rows it
    // skips still take the space they would take, so scrolling lands where the rows are and reaches
    // the last one.
    #[test]
    fn a_folder_longer_than_the_panel_draws_its_viewport_and_scrolls_to_its_last_profile() {
        let ctx = ctx_without_animation();
        let profiles = seeds(0, 1_000, "clients", "Seed");
        let mut links: [Link; 0] = [];
        let mut filter = String::new();
        let size = egui::vec2(400.0, 800.0);

        let drawn = frame_in(size, &profiles, &mut links, &mut filter, &ctx, Vec::new());
        let rows = painted_rows(&drawn, "Seed");
        let pitch = rows[1].1 - rows[0].1;
        // the rows that could fit the window at all, and the widgets a row is worth at most
        let fits = (size.y / pitch).floor() as usize;
        assert_eq!(rows[0].0, 0, "the panel opens on the top of the folder");
        assert!(
            rows.len() <= fits && laid_out(&ctx) <= 12 * fits,
            "a frame lays out no more than the {fits} rows that fit the panel: {} rows in {} \
             widgets",
            rows.len(),
            laid_out(&ctx)
        );
        let top = drawn.rect(&format!("{} clients", icons::FOLDER)).min.y;

        // mid-scroll: neighbours one pitch apart, starting at the top of the panel, and no more of
        // them than the panel holds
        let drawn = scroll_down(&ctx, &profiles, &mut links, 2, Switches::ON);
        let rows = painted_rows(&drawn, "Seed");
        assert!(
            laid_out(&ctx) <= 12 * fits,
            "a scrolled frame still lays out a viewport, not the folder behind it: {} widgets",
            laid_out(&ctx)
        );
        assert!(
            rows.windows(2).all(|pair| pair[0].0 + 1 == pair[1].0),
            "the rows on screen are neighbours, none skipped or drawn twice: {:?}",
            rows.iter().map(|(at, _)| *at).collect::<Vec<_>>()
        );
        assert!(
            rows.windows(2)
                .all(|pair| (pair[1].1 - pair[0].1 - pitch).abs() < 1.0),
            "and one row pitch apart"
        );
        assert!(
            rows.len() + 3 >= fits && rows.len() <= fits,
            "a screenful of them: {} against the {fits} the panel holds",
            rows.len()
        );
        assert!(
            (rows[0].1 - top).abs() <= pitch,
            "the first row on screen sits at the top of the panel, not a spacer away: {} against \
             the panel top at {top}",
            rows[0].1
        );
        let expected = (scrolled(&ctx) / pitch).floor() as i64;
        assert!(
            rows[0].0 == expected || rows[0].0 == expected + 1,
            "the row at the top of the panel is the row the list is scrolled to: {pitch} px rows \
             scrolled {} px put row {expected} at the top, the panel draws {}",
            scrolled(&ctx),
            rows[0].0
        );
        let last = rows.last().expect("rows painted");
        assert!(
            rows[0].0 > 0 && last.0 < 999,
            "and it is the middle of the folder: {}..{}",
            rows[0].0,
            last.0
        );

        let drawn = scroll_down(&ctx, &profiles, &mut links, 60, Switches::ON);
        assert_eq!(
            painted_rows(&drawn, "Seed").last().expect("rows painted").0,
            999,
            "the last profile sits at the end of a list as long as the space made for it: {:?}",
            drawn.texts()
        );
    }

    // a row that carries more than itself — an open connection with its tree, or the reason one did
    // not open — sits in the middle of a virtualised folder: skipped, drawn twice, or drawn without
    // what hangs under it, and the user loses the tree, the message, or the rows under it.
    #[test]
    fn a_folder_draws_its_open_and_failed_rows_whole_and_keeps_the_rows_around_them_in_order() {
        let ctx = ctx_without_animation();
        let profiles = seeds(0, 300, "clients", "Seed");
        let mut links = [link(&profiles[180])];
        let failed = HashMap::from([(190, "no route to host".to_owned())]);
        let mut filter = String::new();
        let mut panel = Panel::default();
        let at = At {
            size: egui::vec2(400.0, 800.0),
            dt: 0.1,
            switches: Switches::ON,
            revision: 0,
        };
        let mut pane = Pane {
            panel: &mut panel,
            profiles: &profiles,
            links: &mut links,
            filter: &mut filter,
            failed: &failed,
            active: None,
        };

        let drawn = frame_pane(at, &mut pane, &ctx, Vec::new());
        assert!(
            drawn
                .explorer_asks()
                .iter()
                .any(|(profile_id, node)| *profile_id == 180 && *node == Node::Databases),
            "the open profile's tree is drawn and asks its own databases: {:?}",
            drawn.explorer_asks()
        );

        // two notches down: the open profile and the failed one come into the viewport
        let drawn = scroll(&mut pane, &ctx, 2, at);
        let rows = painted_rows(&drawn, "Seed");
        assert!(
            rows.windows(2).all(|pair| pair[0].0 + 1 == pair[1].0),
            "the open and the failed row are neither skipped nor drawn twice: {:?}",
            rows.iter().map(|(at, _)| *at).collect::<Vec<_>>()
        );
        assert!(
            rows.iter().any(|(at, _)| *at == 180) && rows.iter().any(|(at, _)| *at == 190),
            "both are on screen to be checked: {:?}",
            rows.iter().map(|(at, _)| *at).collect::<Vec<_>>()
        );
        assert!(
            drawn.texts().contains(&"no route to host"),
            "the reason a connection did not open is painted under its row: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.texts().contains(&"loading…"),
            "the open profile's tree is drawn under its row, not skipped with it: {:?}",
            drawn.texts()
        );

        let drawn = scroll(&mut pane, &ctx, 60, at);
        assert_eq!(
            painted_rows(&drawn, "Seed").last().expect("rows painted").0,
            299,
            "and the folder still ends where the space made for it ends"
        );
    }

    // two folders longer than the panel: each one's rows are laid out a viewport at a time, and the
    // second folder starts where the space made for the first one ends.
    #[test]
    fn two_long_folders_scroll_their_rows_one_viewport_at_a_time() {
        let ctx = ctx_without_animation();
        let mut profiles = seeds(0, 150, "aardvark", "Alpha");
        profiles.extend(seeds(150, 150, "badger", "Bravo"));
        let mut links: [Link; 0] = [];
        let mut filter = String::new();

        let drawn = frame_in(
            egui::vec2(400.0, 800.0),
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            Vec::new(),
        );
        let alpha = painted_rows(&drawn, "Alpha");
        let pitch = alpha[1].1 - alpha[0].1;
        let fits = (800.0 / pitch).floor() as usize;
        assert!(
            !alpha.is_empty() && painted_rows(&drawn, "Bravo").is_empty(),
            "the panel opens on the first folder: {:?}",
            drawn.texts()
        );
        assert!(
            alpha.len() <= fits,
            "and a viewport of it: {} rows against the {fits} the panel holds",
            alpha.len()
        );

        let drawn = scroll_down(&ctx, &profiles, &mut links, 2, Switches::ON);
        let alpha = painted_rows(&drawn, "Alpha");
        let bravo = painted_rows(&drawn, "Bravo");
        assert!(
            alpha.is_empty() && !bravo.is_empty(),
            "scrolled past the first folder, into the second: {:?}",
            drawn.texts()
        );
        assert!(
            bravo.windows(2).all(|pair| pair[0].0 + 1 == pair[1].0),
            "the second folder's rows on screen are neighbours: {:?}",
            bravo.iter().map(|(at, _)| *at).collect::<Vec<_>>()
        );
        assert!(
            bravo.len() <= fits,
            "and no more of them than the panel holds: {} against {fits}",
            bravo.len()
        );
    }

    // the row says what it is before anything is clicked: plugs that stay closed on an open
    // connection, a missing lock on a read-only one, a row that never names its environment, a kind
    // glyph missing or drawn over the name instead of beside it, or a dot in the environment colour
    // instead of the profile's own hides what the row points at.
    #[test]
    fn a_row_carries_its_colour_its_lock_and_its_plugs() {
        let ctx = ctx_without_animation();
        let mut open = profile(1, "clients", "example", Environment::Production);
        open.color = Some([0x12, 0x34, 0x56]);
        let mut writable = profile(2, "clients", "cache", Environment::Local);
        writable.cfg.read_only = false;
        writable.kind = Kind::Redis;
        let mut search = profile(3, "clients", "search", Environment::Test);
        search.cfg.read_only = false;
        search.kind = Kind::Elastic;
        let mut broker = profile(4, "clients", "broker", Environment::Test);
        broker.cfg.read_only = false;
        broker.kind = Kind::Pulsar;
        let profiles = [open.clone(), writable, search, broker];
        let mut links = [link(&open)];

        let drawn = panel(&profiles, &mut links, &ctx);

        assert!(drawn.texts().contains(&icons::LOCK), "read only");
        assert!(drawn.texts().contains(&icons::PLUGS_CONNECTED), "open");
        assert!(drawn.texts().contains(&icons::PLUGS), "closed");
        assert!(
            drawn.texts().contains(&Environment::Production.label())
                && drawn.texts().contains(&Environment::Local.label()),
            "every row carries its environment pill: {:?}",
            drawn.texts()
        );
        assert_eq!(
            drawn
                .texts()
                .iter()
                .filter(|text| **text == icons::LOCK)
                .count(),
            1,
            "only the read-only profile carries the lock"
        );

        let picked = egui::Color32::from_rgb(0x12, 0x34, 0x56);
        let environment = environment_color(Environment::Local);
        let dots: Vec<egui::Color32> = drawn.dots.iter().map(|(_, color)| *color).collect();
        assert!(dots.contains(&picked), "the picked colour: {dots:?}");
        assert!(
            dots.contains(&environment),
            "the environment colour: {dots:?}"
        );

        for (name, glyph) in [
            ("example", icons::FILE_SQL),
            ("cache", icons::STACK),
            ("search", icons::BINOCULARS),
            ("broker", icons::BROADCAST),
        ] {
            assert_eq!(
                drawn.texts().iter().filter(|text| **text == glyph).count(),
                1,
                "only the {name} row carries {glyph:?}"
            );
            let name = drawn.rect(name);
            let glyph = drawn.rect(glyph);
            assert!(
                (glyph.center().y - name.center().y).abs() < 2.0,
                "{glyph:?} is on the row of {name:?}"
            );
            assert!(
                drawn.dot_on_row(name.center().y).right() <= glyph.left()
                    && glyph.right() <= name.left(),
                "{glyph:?} sits between the colour dot and the name"
            );
        }

        // what the glyph says when the pointer rests on it: the kind, not the glyph.
        ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
        let redis = drawn.center(icons::STACK);
        frame(
            &profiles,
            &mut links,
            &mut String::new(),
            &ctx,
            vec![egui::Event::PointerMoved(redis)],
        );
        let drawn = frame(&profiles, &mut links, &mut String::new(), &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&Kind::Redis.display()),
            "hovering the glyph names its kind: {:?}",
            drawn.texts()
        );
    }

    // a profile that is open in the panel but has no connection yet (connecting, or a connect that
    // failed) shows no tree: drawing one from another link would offer another server's databases.
    #[test]
    fn a_profile_without_a_connection_shows_no_tree() {
        let ctx = ctx_without_animation();
        let profiles = [profile(1, "clients", "example", Environment::Acceptance)];
        let mut filter = String::new();

        let drawn = panel(&profiles, &mut [], &ctx);
        let arrow = drawn.arrow_of(&ctx, "example");
        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, click_at(arrow));
        assert_eq!(drawn.connects(), [1]);

        let drawn = frame(&profiles, &mut [], &mut filter, &ctx, Vec::new());
        assert!(
            drawn.explorer_asks().is_empty(),
            "nothing to show, nothing asked for yet"
        );
        assert!(drawn.actions.is_empty(), "an open branch asks for nothing");
    }

    /// Answers what the trees in `drawn` asked for with `rows` rows named `item-0000`…: one
    /// database and schema for a SQL tree, the keys of the root for Redis, the indices for
    /// Elasticsearch.
    fn answer_asks(links: &mut [Link], drawn: &Drawn, rows: usize) {
        let items: Vec<Item> = (0..rows)
            .map(|row| Item {
                name: format!("item-{row:04}"),
                detail: String::new(),
            })
            .collect();
        let named = |name: &str| {
            vec![Item {
                name: name.to_owned(),
                detail: String::new(),
            }]
        };
        for action in &drawn.actions {
            let TreeAction::Tree { profile_id, ask } = action else {
                continue;
            };
            let Some(link) = links
                .iter_mut()
                .find(|link| link_profile(link) == Some(*profile_id))
            else {
                continue;
            };
            let answer = match ask {
                TreeAsk::Objects(ExplorerAction::Send(Command::Explore { request_id, node })) => {
                    match node {
                        Node::Databases => Event::Explored {
                            request_id: *request_id,
                            node: node.clone(),
                            items: named("Sales"),
                        },
                        Node::Contents { database } => Event::Contents {
                            request_id: *request_id,
                            database: database.clone(),
                            objects: (0..rows)
                                .map(|row| DbObject {
                                    schema: "dbo".to_owned(),
                                    name: format!("item-{row:04}"),
                                    kind: ObjectKind::Table,
                                    rows: None,
                                })
                                .collect(),
                        },
                        Node::Columns { .. } => Event::Explored {
                            request_id: *request_id,
                            node: node.clone(),
                            items: Vec::new(),
                        },
                        Node::Schemas { .. } | Node::Objects { .. } => {
                            panic!("the tree asks {node:?}, its database lists those itself")
                        }
                    }
                }
                TreeAsk::Keys(KeyTreeAction::Send(KvCommand::Scan { request_id, prefix })) => {
                    Event::KeysScanned {
                        request_id: *request_id,
                        prefix: prefix.clone(),
                        keys: items.clone(),
                        complete: true,
                    }
                }
                TreeAsk::Indices(IndexTreeAction::Send(EsCommand::ListIndices { request_id })) => {
                    Event::EsListed {
                        request_id: *request_id,
                        index: None,
                        items: items.clone(),
                    }
                }
                _ => continue,
            };
            link.tree.apply(&answer);
        }
    }

    /// The panel of one open connection of `kind` in an 800 px window, listing `rows` rows; for
    /// SQL, opened down to the objects of `dbo`.
    fn long_panel(
        kind: Kind,
        rows: usize,
        switches: Switches,
    ) -> (egui::Context, [Profile; 1], [Link; 1], Drawn) {
        let ctx = ctx_without_animation();
        let mut one = profile(1, "clients", "alpha", Environment::Test);
        one.kind = kind;
        let profiles = [one.clone()];
        let mut links = [Link {
            tree: Tree::new(kind),
            ..link(&one)
        }];
        let mut filter = String::new();
        let mut panel = Panel::default();
        let at = At {
            size: egui::vec2(400.0, 800.0),
            dt: 1.0 / 60.0,
            switches,
            revision: 0,
        };
        let mut drawn = frame_switched(
            at,
            &mut panel,
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            Vec::new(),
        );
        answer_asks(&mut links, &drawn, rows);
        if kind == Kind::Mssql {
            for header in ["Sales", "dbo"] {
                drawn = frame_switched(
                    at,
                    &mut panel,
                    &profiles,
                    &mut links,
                    &mut filter,
                    &ctx,
                    Vec::new(),
                );
                let pos = drawn.center(header);
                drawn = frame_switched(
                    at,
                    &mut panel,
                    &profiles,
                    &mut links,
                    &mut filter,
                    &ctx,
                    click_at(pos),
                );
                answer_asks(&mut links, &drawn, rows);
            }
        }
        for _ in 0..2 {
            drawn = frame_switched(
                at,
                &mut panel,
                &profiles,
                &mut links,
                &mut filter,
                &ctx,
                Vec::new(),
            );
            answer_asks(&mut links, &drawn, rows);
        }
        drawn = frame_switched(
            at,
            &mut panel,
            &profiles,
            &mut links,
            &mut filter,
            &ctx,
            Vec::new(),
        );
        (ctx, profiles, links, drawn)
    }

    // an object tree that sits in a scroll area of its own is cut at that area's height: the rows
    // must run down to the bottom edge of the panel on every engine, and a list of 100,000 must
    // draw a screenful, not every row.
    #[test]
    fn a_long_tree_fills_the_panel_down_to_its_bottom_edge_and_stays_virtualised() {
        for (kind, rows) in [
            (Kind::Mssql, 200),
            (Kind::Elastic, 5_000),
            (Kind::Redis, 100_000),
        ] {
            let (_ctx, _profiles, _links, drawn) = long_panel(kind, rows, Switches::ON);
            let bottoms: Vec<f32> = drawn
                .painted
                .iter()
                .filter(|(text, _)| text.contains("item-"))
                .map(|(_, rect)| rect.bottom())
                .collect();
            let last = bottoms.iter().copied().fold(0.0, f32::max);
            assert!(
                last > 800.0 - 26.0,
                "{kind:?}: the last row ends at {last}, short of the panel bottom"
            );
            assert!(
                bottoms.len() < 200,
                "{kind:?}: {} rows drawn",
                bottoms.len()
            );
        }
    }

    // the profile row is the connection itself: a `Databases` header under it costs the user a
    // level to look past before the first database, and says what the row above already says.
    #[test]
    fn the_object_tree_starts_with_its_databases_and_no_header_above_them() {
        let (_ctx, _profiles, _links, drawn) = long_panel(Kind::Mssql, 200, Switches::ON);
        let named = |wanted: &str| drawn.texts().iter().any(|text| name_of(text) == wanted);
        assert!(
            named("Sales"),
            "the database is the first level of the tree: {:?}",
            drawn.texts()
        );
        assert!(
            !named("Databases"),
            "with nothing above it: {:?}",
            drawn.texts()
        );
    }

    // a list longer than the panel looks complete when nothing says more follows: the bar must be
    // drawn without a hover, the hint under the list must show while rows continue below, and
    // the hint over it once the list is scrolled down.
    #[test]
    fn a_list_longer_than_the_panel_shows_its_bar_and_hints_where_it_continues() {
        let (ctx, profiles, mut links, drawn) = long_panel(Kind::Mssql, 200, Switches::ON);
        assert!(!drawn.bars.is_empty(), "the scroll bar is drawn unhovered");
        assert!(drawn.texts().contains(&icons::CARET_DOWN), "more below");
        assert!(!drawn.texts().contains(&icons::CARET_UP), "nothing above");

        let size = egui::vec2(400.0, 800.0);
        let mut filter = String::new();
        let at = egui::pos2(100.0, 400.0);
        let mut moved = vec![egui::Event::PointerMoved(at)];
        let mut end = drawn;
        for _ in 0..30 {
            moved.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -2_000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
            end = frame_in(size, &profiles, &mut links, &mut filter, &ctx, moved);
            moved = Vec::new();
        }
        for _ in 0..5 {
            end = frame_in(size, &profiles, &mut links, &mut filter, &ctx, Vec::new());
        }

        assert!(
            !end.texts().contains(&icons::CARET_DOWN),
            "the end is reached"
        );
        assert!(end.texts().contains(&icons::CARET_UP), "scrolled down");
    }

    /// One wheel notch of `delta` points, as the panel's scroll area sees it.
    fn wheel(delta: f32) -> egui::Event {
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// The panel of `pane` scrolled down `notches` notches of 2 000 px in `at`, at the frame that
    /// draws it where it lands.
    fn scroll(pane: &mut Pane<'_>, ctx: &egui::Context, notches: usize, at: At) -> Drawn {
        let over = egui::pos2(100.0, 400.0);
        let mut drawn = frame_pane(at, pane, ctx, Vec::new());
        let mut events = vec![egui::Event::PointerMoved(over)];
        for _ in 0..notches {
            events.push(wheel(-2_000.0));
            drawn = frame_pane(at, pane, ctx, events);
            events = vec![egui::Event::PointerMoved(over)];
        }
        for _ in 0..6 {
            drawn = frame_pane(at, pane, ctx, Vec::new());
        }
        drawn
    }

    /// `scroll` on a panel of its own listing `profiles` with `links` open, in an 800 px window.
    fn scroll_down(
        ctx: &egui::Context,
        profiles: &[Profile],
        links: &mut [Link],
        notches: usize,
        switches: Switches,
    ) -> Drawn {
        let at = At {
            size: egui::vec2(400.0, 800.0),
            dt: 0.1,
            switches,
            revision: 0,
        };
        let mut filter = String::new();
        let failed = HashMap::new();
        scroll(
            &mut Pane {
                panel: &mut Panel::default(),
                profiles,
                links,
                filter: &mut filter,
                failed: &failed,
                active: None,
            },
            ctx,
            notches,
            at,
        )
    }

    /// Answers what the trees in `drawn` asked for with two open databases: `Billing` holds five
    /// tables in `public`, `Payroll` holds `rows` of them in `dbo`.
    fn answer_two_databases(links: &mut [Link], drawn: &Drawn, rows: usize) {
        let item = |name: &str| Item {
            name: name.to_owned(),
            detail: String::new(),
        };
        for action in &drawn.actions {
            let TreeAction::Tree {
                profile_id,
                ask: TreeAsk::Objects(ExplorerAction::Send(Command::Explore { request_id, node })),
            } = action
            else {
                continue;
            };
            let Some(link) = links
                .iter_mut()
                .find(|link| link_profile(link) == Some(*profile_id))
            else {
                continue;
            };
            let answer = match node {
                Node::Databases => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: vec![item("Billing"), item("Payroll")],
                },
                Node::Contents { database } => {
                    let payroll = database == "Payroll";
                    Event::Contents {
                        request_id: *request_id,
                        database: database.clone(),
                        objects: (0..if payroll { rows } else { 5 })
                            .map(|row| DbObject {
                                schema: if payroll { "dbo" } else { "public" }.to_owned(),
                                name: format!("item-{row:04}"),
                                kind: ObjectKind::Table,
                                rows: None,
                            })
                            .collect(),
                    }
                }
                Node::Columns { .. } => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: Vec::new(),
                },
                _ => continue,
            };
            link.tree.apply(&answer);
        }
    }

    // a panel holding two open databases, the second one a long list: the path pinned at the top
    // names the headers the rows on screen sit under, not the first header that scrolled out of
    // view.
    #[test]
    fn the_pinned_path_names_the_headers_above_the_rows_on_screen() {
        let ctx = ctx_without_animation();
        let one = profile(1, "clients", "alpha", Environment::Test);
        let profiles = [one.clone()];
        let mut links = [Link {
            tree: Tree::new(Kind::Mssql),
            ..link(&one)
        }];
        let mut filter = String::new();
        let size = egui::vec2(400.0, 800.0);
        let mut drawn = frame_in(size, &profiles, &mut links, &mut filter, &ctx, Vec::new());
        let top = drawn.rect(&format!("{} clients", icons::FOLDER)).min.y;
        answer_two_databases(&mut links, &drawn, 500);
        for header in ["Billing", "public", "Payroll", "dbo"] {
            drawn = frame_in(size, &profiles, &mut links, &mut filter, &ctx, Vec::new());
            let at = drawn.center(header);
            drawn = frame_in(size, &profiles, &mut links, &mut filter, &ctx, click_at(at));
            answer_two_databases(&mut links, &drawn, 500);
        }

        let drawn = scroll_down(&ctx, &profiles, &mut links, 4, Switches::ON);
        let database = drawn.rect_below("Payroll", top);
        let schema = drawn.rect_below("dbo", top);
        assert!(
            database.max.x <= schema.min.x,
            "the path of the rows on screen reads Payroll, then dbo: {database:?} {schema:?}"
        );
        assert!(
            drawn.below("Billing", top).is_none() && drawn.below("public", top).is_none(),
            "the path names the database the rows on screen sit in, not the first one that              scrolled out of view: {:?}",
            drawn.texts()
        );
    }

    // a 500-table list scrolled into its middle has lost both of its headers: the path of the rows
    // on screen has to be pinned at the top of the panel, in the colours of the rows it names, and
    // only while those headers are out of view.
    #[test]
    fn a_scrolled_tree_pins_the_path_of_the_rows_on_screen() {
        let (ctx, profiles, mut links, drawn) = long_panel(Kind::Mssql, 500, Switches::ON);
        let top = drawn.rect(&format!("{} clients", icons::FOLDER)).min.y;
        let row = drawn.rect("item-0001").min.y - drawn.rect("item-0000").min.y;
        assert!(
            drawn.strips.is_empty(),
            "a list whose headers are on screen pins nothing: {:?}",
            drawn.strips
        );

        let drawn = scroll_down(&ctx, &profiles, &mut links, 2, Switches::ON);
        let database = drawn.rect_below("Sales", top);
        let schema = drawn.rect_below("dbo", top);
        let caret = drawn.rect_below(icons::CARET_RIGHT, top);
        assert!(
            database.max.x <= caret.min.x && caret.max.x <= schema.min.x,
            "the path reads database, caret, schema: {database:?} {caret:?} {schema:?}"
        );
        assert!(
            (database.center().y - schema.center().y).abs() < 2.0
                && (caret.center().y - schema.center().y).abs() < 2.0,
            "the path is one row: {database:?} {caret:?} {schema:?}"
        );

        assert_eq!(drawn.strips.len(), 1, "one strip is pinned over the panel");
        let strip = drawn.strips[0];
        assert!(
            strip.min.y <= top && strip.max.y > top && strip.max.y <= top + row,
            "the strip covers the first row of the panel and no more: {strip:?}, the panel starts \
             at {top} and one row is {row} tall"
        );

        assert_eq!(
            drawn.runs_at(database)[0],
            (
                icons::DATABASE.to_owned(),
                theme::tone_color(theme::Tone::Keyword)
            ),
            "the pinned database carries the colour of its row"
        );
        assert_eq!(
            drawn.runs_at(schema)[0],
            (
                icons::FOLDER_SIMPLE.to_owned(),
                theme::tone_color(theme::Tone::Variable)
            ),
            "the pinned schema carries the colour of its row"
        );
    }

    // the pinned path is the way back to where you were: every part of it scrolls to the header it
    // names, and one part scrolling to another header's row would drop the user somewhere else.
    #[test]
    fn clicking_a_part_of_the_pinned_path_scrolls_to_its_header() {
        let (ctx, profiles, mut links, drawn) = long_panel(Kind::Mssql, 500, Switches::ON);
        let top = drawn.rect(&format!("{} clients", icons::FOLDER)).min.y;
        let size = egui::vec2(400.0, 800.0);
        let mut filter = String::new();

        // clicking the database brings everything under it on screen, so nothing is pinned any
        // more; clicking the schema leaves the database it sits in pinned above it.
        for (wanted, pinned_above) in [("Sales", false), ("dbo", true)] {
            let mut drawn = scroll_down(&ctx, &profiles, &mut links, 2, Switches::ON);
            let pinned = drawn.rect_below(wanted, top);
            drawn = frame_in(
                size,
                &profiles,
                &mut links,
                &mut filter,
                &ctx,
                click_at(pinned.center()),
            );
            for _ in 0..3 {
                drawn = frame_in(size, &profiles, &mut links, &mut filter, &ctx, Vec::new());
            }

            let row = drawn.rect(wanted);
            assert!(
                (row.min.y - top).abs() < 12.0,
                "clicking {wanted} in the pinned path makes its row the first on screen: \
                 {row:?}, the top of the list is at {top}"
            );
            assert_eq!(
                drawn.strips.len(),
                usize::from(pinned_above),
                "clicking {wanted} leaves {pinned_above} path pinned above the rows on screen: {:?}",
                drawn.strips
            );
        }
    }

    // a path the user switched off has to go, strip and all: a band over the top of the list names a
    // header the rows under it are not under, and covers the row it lands on.
    #[test]
    fn switching_off_the_pinned_path_leaves_no_strip_over_the_list() {
        let off = Switches {
            sticky_path: false,
            ..Switches::ON
        };
        let (ctx, profiles, mut links, _) = long_panel(Kind::Mssql, 500, off);
        let drawn = scroll_down(&ctx, &profiles, &mut links, 2, off);
        assert!(
            drawn.strips.is_empty(),
            "the pinned path is switched off, yet a strip is drawn: {:?}",
            drawn.strips
        );
    }

    // a text preset that changes the height of a row without the list counting the rows it makes
    // cuts the last rows off the panel, or leaves a gap under them.
    #[test]
    fn the_last_row_of_a_long_list_ends_where_the_list_does_under_every_text_preset() {
        for size in [TextSize::Compact, TextSize::Normal, TextSize::Big] {
            let (ctx, profiles, mut links, _) = long_panel(Kind::Mssql, 500, Switches::ON);
            ctx.global_style_mut(|style| theme::apply_size(style, size));
            let drawn = scroll_down(&ctx, &profiles, &mut links, 60, Switches::ON);
            let last = drawn.rect("item-0499");
            let pitch = last.center().y - drawn.rect("item-0498").center().y;
            // the scroll bar spans the list: where it ends is where the list ends
            let area = drawn
                .bars
                .iter()
                .fold(0.0f32, |low, bar| low.max(bar.max.y));
            assert!(area > 0.0, "the long list draws its scroll bar");
            assert!(
                last.max.y <= area + 1.0 && area - last.max.y < pitch,
                "{size:?}: scrolled to the end, the last row is the last thing the list draws, no \
                 more than one row ({pitch:.1} px) above its bottom edge: {last:?} against the \
                 list ending at {area}: {:?}",
                drawn.texts()
            );
        }
    }

    /// One object a fixture tree lists: its schema, its name and its kind.
    type Object<'a> = (&'a str, &'a str, ObjectKind);

    /// One database a fixture tree opens: its name and the objects it lists.
    type Database<'a> = (&'a str, &'a [Object<'a>]);

    /// One connection of the speed search fixture: the database its queries run in, and the
    /// databases its object tree is opened down to with the objects they list.
    #[derive(Clone, Copy)]
    struct Held<'a> {
        current: &'a str,
        listed: &'a [Database<'a>],
    }

    /// The panel of `held` open connections, each with its object tree opened down to its objects,
    /// and the tab on screen running on the first of them.
    struct Fixture {
        ctx: egui::Context,
        profiles: Vec<Profile>,
        links: Vec<Link>,
        filter: String,
        panel: Panel,
        at: At,
        active: Option<i64>,
    }

    impl Fixture {
        /// One frame of the fixture with `events` as its only input.
        fn step(&mut self, events: Vec<egui::Event>) -> Drawn {
            let failed = HashMap::new();
            let Fixture {
                ctx,
                profiles,
                links,
                filter,
                panel,
                at,
                active,
            } = self;
            frame_pane(
                *at,
                &mut Pane {
                    panel,
                    profiles,
                    links,
                    filter,
                    failed: &failed,
                    active: *active,
                },
                ctx,
                events,
            )
        }

        /// The frames a reveal needs: one opens the branch it asks for, and egui lands a scroll
        /// target two frames after it is set.
        fn settle(&mut self) -> Drawn {
            self.step(Vec::new());
            self.step(Vec::new());
            self.step(Vec::new())
        }
    }

    /// The fixture of the speed search tests: `held` open connections whose trees are opened down to
    /// the objects they list, the tab on screen on the first of them.
    fn tree(held: &[Held<'_>]) -> (Fixture, Drawn) {
        let profiles: Vec<Profile> = (1..=held.len() as i64)
            .map(|id| profile(id, "clients", &format!("alpha {id}"), Environment::Test))
            .collect();
        let mut links: Vec<Link> = profiles.iter().map(link).collect();
        for (link, held) in links.iter_mut().zip(held) {
            link.session.context = Some(DbKey {
                server_name: "example.test".to_owned(),
                database: held.current.to_owned(),
            });
        }
        let mut board = Fixture {
            ctx: ctx_without_animation(),
            profiles,
            links,
            filter: String::new(),
            panel: Panel::default(),
            at: At {
                size: egui::vec2(400.0, 800.0),
                dt: 1.0 / 60.0,
                switches: Switches::ON,
                revision: 0,
            },
            active: Some(1),
        };
        let mut drawn = board.step(Vec::new());
        answer_held(&mut board.links, &drawn, held);
        for connection in held {
            for database in connection.listed.iter().map(|(name, _)| *name) {
                drawn = board.step(Vec::new());
                let header = drawn.center(database);
                drawn = board.step(click_at(header));
                answer_held(&mut board.links, &drawn, held);
            }
        }
        let drawn = board.settle();
        (board, drawn)
    }

    /// Answers what the trees of the fixture asked for: every connection lists the databases of its
    /// own entry in `held`, and the objects of the database whose contents it asked for.
    fn answer_held(links: &mut [Link], drawn: &Drawn, held: &[Held<'_>]) {
        for action in &drawn.actions {
            let TreeAction::Tree { profile_id, ask } = action else {
                continue;
            };
            let TreeAsk::Objects(ExplorerAction::Send(Command::Explore { request_id, node })) = ask
            else {
                continue;
            };
            let Some(at) = links
                .iter()
                .position(|link| link_profile(link) == Some(*profile_id))
            else {
                continue;
            };
            let answer = match node {
                Node::Databases => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: held[at]
                        .listed
                        .iter()
                        .map(|(name, _)| Item {
                            name: (*name).to_owned(),
                            detail: String::new(),
                        })
                        .collect(),
                },
                Node::Contents { database } => Event::Contents {
                    request_id: *request_id,
                    database: database.clone(),
                    objects: held[at]
                        .listed
                        .iter()
                        .find(|(name, _)| name == database)
                        .map_or_else(Vec::new, |(_, objects)| {
                            objects
                                .iter()
                                .map(|(schema, name, kind)| DbObject {
                                    schema: (*schema).to_owned(),
                                    name: (*name).to_owned(),
                                    kind: *kind,
                                    rows: None,
                                })
                                .collect()
                        }),
                },
                Node::Columns { .. } => Event::Explored {
                    request_id: *request_id,
                    node: node.clone(),
                    items: Vec::new(),
                },
                Node::Schemas { .. } | Node::Objects { .. } => continue,
            };
            links[at].tree.apply(&answer);
        }
    }

    /// The keys of `text` typed as text, the way a keyboard sends them.
    fn typed(text: &str) -> Vec<egui::Event> {
        text.chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect()
    }

    /// A press of `key` with `modifiers`.
    fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]
    }

    /// A press of Backspace, the key that shortens a query.
    fn backspace() -> Vec<egui::Event> {
        key(egui::Key::Backspace, egui::Modifiers::NONE)
    }

    /// The colour a revealed row is lit in the frame that found it: the fixture's frames all stand at
    /// the same moment, so the light has not started fading.
    fn lit_fill(ctx: &egui::Context) -> egui::Color32 {
        ctx.global_style()
            .visuals
            .selection
            .stroke
            .color
            .gamma_multiply(0.35)
    }

    /// The tables of one schema the speed search tests type at: `paa5` hits three of them and misses
    /// GBVPAA01, and the three rank by their name.
    const PAA: [(&str, &str, ObjectKind); 4] = [
        ("dbo", "GBVPAA01", ObjectKind::Table),
        ("dbo", "GBVPAA52", ObjectKind::Table),
        ("dbo", "GBVPAA53", ObjectKind::Table),
        ("dbo", "GBVPAA51", ObjectKind::Table),
    ];

    /// The panel of one open connection whose tree lists `PAA`, tree-active from the click that put
    /// it there: what the speed search tests start from.
    fn paa_panel() -> Fixture {
        let listed = [("Sales", &PAA[..])];
        let (mut tree, _) = tree(&[Held {
            current: "Sales",
            listed: &listed,
        }]);
        tree.step(click_at(egui::pos2(200.0, 600.0)));
        tree
    }

    // typing `paa5` after a click in the panel has to land on GBVPAA51: its row lit, the letters that
    // matched carried on the background that marks a hit, and the overlay counting the hits. A search
    // that lights the first row of the list, marks nothing, or never shows what it found, fails here.
    #[test]
    fn typing_in_the_panel_lights_the_hit_and_marks_the_letters_it_hit() {
        let mut tree = paa_panel();
        tree.step(typed("paa5"));
        let drawn = tree.settle();
        let row = drawn.rect("GBVPAA51");
        assert!(
            drawn.lit_at(row.center(), lit_fill(&tree.ctx)),
            "the hit is lit: {:?}",
            drawn.bands
        );
        assert!(
            drawn.marked("PAA5", theme::bracket_fill()),
            "the letters the query hit are marked: {:?}",
            drawn.marks
        );
        assert!(
            drawn.texts().contains(&"1 / 3"),
            "the overlay counts the hits: {:?}",
            drawn.texts()
        );
    }

    // Enter walks the hits and wraps at both ends, Shift+Enter walks back: with three hits the place
    // the walk lands on tells the two directions apart, so a Shift the moves ignore or a step that
    // counts the same way both ways fails here. Without the wrap the last hit is a dead end.
    #[test]
    fn enter_walks_the_hits_and_wraps_at_both_ends() {
        let mut tree = paa_panel();
        tree.step(typed("paa5"));
        let enter = key(egui::Key::Enter, egui::Modifiers::NONE);
        let back = key(egui::Key::Enter, egui::Modifiers::SHIFT);
        let drawn = tree.settle();
        assert!(
            drawn.lit_at(drawn.rect("GBVPAA51").center(), lit_fill(&tree.ctx)),
            "the first hit is the one the name ranks first"
        );
        for (step, wanted, counter, what) in [
            (
                enter.clone(),
                "GBVPAA52",
                "2 / 3",
                "Enter moves to the next hit",
            ),
            (enter.clone(), "GBVPAA53", "3 / 3", "and on to the last one"),
            (
                enter,
                "GBVPAA51",
                "1 / 3",
                "Enter past the last hit wraps to the first",
            ),
            (
                back.clone(),
                "GBVPAA53",
                "3 / 3",
                "Shift+Enter before the first wraps to the last",
            ),
            (
                back,
                "GBVPAA52",
                "2 / 3",
                "and from the middle it goes back",
            ),
        ] {
            tree.step(step);
            let drawn = tree.settle();
            assert!(
                drawn.texts().contains(&counter)
                    && drawn.lit_at(drawn.rect(wanted).center(), lit_fill(&tree.ctx)),
                "{what}: {:?}",
                drawn.texts()
            );
        }
    }

    // the database the queries run in is searched before the other loaded ones, and a query holding a
    // `.` names the schema as well as the name: typing the schema of a table has to find it, and Enter
    // has to land on the table the user is working in first.
    #[test]
    fn the_current_database_comes_first_and_a_dot_names_the_schema() {
        let listed = [
            ("Sales", &[("pay", "GBVPAA51", ObjectKind::Table)][..]),
            ("Archive", &[("dbo", "GBVPAA52", ObjectKind::Table)][..]),
        ];
        let (mut tree, _) = tree(&[Held {
            current: "Archive",
            listed: &listed,
        }]);
        tree.step(click_at(egui::pos2(200.0, 600.0)));
        tree.step(typed("paa"));
        let drawn = tree.settle();
        assert!(
            drawn.lit_at(drawn.rect("GBVPAA52").center(), lit_fill(&tree.ctx)),
            "the current database is searched first: {:?}",
            drawn.texts()
        );
        tree.step(key(egui::Key::Escape, egui::Modifiers::NONE));
        tree.step(typed("pay.paa"));
        let drawn = tree.settle();
        assert!(
            drawn.texts().contains(&"1 / 1")
                && drawn.lit_at(drawn.rect("GBVPAA51").center(), lit_fill(&tree.ctx)),
            "a query holding a `.` hits the object by its schema: {:?}",
            drawn.texts()
        );
    }

    // the search runs on the connection last clicked in the tree, not on the one the tab on screen
    // runs on: with two connections open, typing after a click in the second one's rows finds objects
    // the user never looked at.
    #[test]
    fn the_search_runs_on_the_connection_last_clicked_in_the_tree() {
        let first = [("First", &[("dbo", "GBVPAA01", ObjectKind::Table)][..])];
        let second = [("Second", &[("dbo", "GBVPAA02", ObjectKind::Table)][..])];
        let (mut tree, _) = tree(&[
            Held {
                current: "First",
                listed: &first,
            },
            Held {
                current: "Second",
                listed: &second,
            },
        ]);
        // the fixture opened the trees by clicking their database rows, last the second connection's
        tree.step(typed("paa"));
        let drawn = tree.settle();
        assert!(
            drawn.texts().contains(&"1 / 1"),
            "only the connection clicked in the tree is searched: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.lit_at(drawn.rect("GBVPAA02").center(), lit_fill(&tree.ctx)),
            "and the hit it finds is the one under that connection: {:?}",
            drawn.texts()
        );
    }

    // a query that stops hitting has to let go of the row it lit before: typing one letter past a hit
    // (`paa5` then `z`) shows what reaches the rest and leaves no row glowing. Esc ends the search
    // outright, overlay and light gone.
    #[test]
    fn a_query_that_stops_hitting_lets_go_of_the_row_and_esc_ends_the_search() {
        let mut tree = paa_panel();
        tree.step(typed("paa5"));
        let drawn = tree.settle();
        assert!(
            drawn.lit_at(drawn.rect("GBVPAA51").center(), lit_fill(&tree.ctx)),
            "the query hits: {:?}",
            drawn.texts()
        );
        tree.step(typed("z"));
        let drawn = tree.settle();
        assert!(
            drawn.texts().contains(&NO_MATCH),
            "a query hitting nothing says what reaches the rest: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.lit_at(drawn.rect("GBVPAA51").center(), lit_fill(&tree.ctx))
                && drawn.marks.is_empty(),
            "and the row the shorter query lit is let go: {:?}",
            drawn.bands
        );
        tree.step(key(egui::Key::Escape, egui::Modifiers::NONE));
        let drawn = tree.settle();
        assert!(
            !drawn.texts().contains(&NO_MATCH) && !drawn.texts().contains(&"paa5z"),
            "Esc ends the search and its overlay: {:?}",
            drawn.texts()
        );
    }

    // Backspace shortens the query and ranks again, and Backspaces down to nothing end the search:
    // from `paa51` one Backspace widens one hit to three, and an empty query leaves no overlay and no
    // lit row behind. A search that keeps its last hit lit after its query is gone lights a row for
    // text the user deleted.
    #[test]
    fn backspace_shortens_the_query_and_an_empty_one_ends_the_search() {
        let mut tree = paa_panel();
        tree.step(typed("paa51"));
        let drawn = tree.settle();
        assert!(
            drawn.texts().contains(&"1 / 1"),
            "the longer query hits one table: {:?}",
            drawn.texts()
        );
        tree.step(backspace());
        let drawn = tree.settle();
        assert!(
            drawn.texts().contains(&"1 / 3"),
            "one Backspace widens the hits: {:?}",
            drawn.texts()
        );
        for _ in 0..4 {
            tree.step(backspace());
        }
        let drawn = tree.settle();
        assert!(
            !drawn.texts().contains(&"1 / 3") && !drawn.texts().contains(&"paa5"),
            "an empty query ends the search: {:?}",
            drawn.texts()
        );
        assert!(
            !drawn.lit_at(drawn.rect("GBVPAA51").center(), lit_fill(&tree.ctx)),
            "and no row stays lit for it"
        );
    }

    // while no search runs the panel leaves Esc and Backspace where the rest of the app can take
    // them; once one runs, the same keys end it and are gone from the input. A panel that ate them
    // always closes nothing and deletes nothing; one that never ate them leaves the query standing.
    #[test]
    fn esc_and_backspace_are_taken_only_while_a_search_runs() {
        let pressed = |event: &egui::Event, which: egui::Key| {
            matches!(
                event,
                egui::Event::Key {
                    key: got,
                    pressed: true,
                    ..
                } if *got == which
            )
        };
        let mut tree = paa_panel();
        for which in [egui::Key::Escape, egui::Key::Backspace] {
            let drawn = tree.step(key(which, egui::Modifiers::NONE));
            assert!(
                drawn.left.iter().any(|event| pressed(event, which)),
                "{which:?} with no query running is left for the rest of the app: {:?}",
                drawn.left
            );
        }
        tree.step(typed("paa5"));
        let drawn = tree.step(key(egui::Key::Backspace, egui::Modifiers::NONE));
        assert!(
            !drawn
                .left
                .iter()
                .any(|event| pressed(event, egui::Key::Backspace)),
            "with a query running Backspace shortens it and is taken: {:?}",
            drawn.left
        );
        let drawn = tree.step(key(egui::Key::Escape, egui::Modifiers::NONE));
        assert!(
            !drawn
                .left
                .iter()
                .any(|event| pressed(event, egui::Key::Escape)),
            "and Esc ends the search and is taken: {:?}",
            drawn.left
        );
    }

    // a click on the panel's empty space picks no connection, and the search then runs on the one the
    // tab on screen uses: with two open, typing after such a click finds the objects of the connection
    // the user is working on, not the first the tree happens to hold.
    #[test]
    fn a_click_on_the_panels_empty_space_searches_the_connection_the_tab_runs_on() {
        let first = [("First", &[("dbo", "GBVPAA01", ObjectKind::Table)][..])];
        let second = [("Second", &[("dbo", "GBVPAA02", ObjectKind::Table)][..])];
        let (mut tree, _) = tree(&[
            Held {
                current: "First",
                listed: &first,
            },
            Held {
                current: "Second",
                listed: &second,
            },
        ]);
        // the fixture's last click was a row of the second connection; this one lands on the empty
        // space under the rows and leaves no connection picked
        tree.step(click_at(egui::pos2(200.0, 700.0)));
        tree.step(typed("paa"));
        let drawn = tree.settle();
        assert!(
            drawn.lit_at(drawn.rect("GBVPAA01").center(), lit_fill(&tree.ctx)),
            "the connection the tab runs on is searched: {:?}",
            drawn.texts()
        );
    }

    // a tree that lists no objects has nothing for the speed search to land on: typing in the panel of
    // a Redis connection starts no search, so no overlay counts hits that tree can never show.
    #[test]
    fn typing_in_a_tree_that_lists_no_objects_starts_no_search() {
        let listed = [("Sales", &PAA[..])];
        let (mut tree, _) = tree(&[Held {
            current: "Sales",
            listed: &listed,
        }]);
        tree.links[0].tree = Tree::new(Kind::Redis);
        tree.step(click_at(egui::pos2(200.0, 600.0)));
        tree.step(typed("paa5"));
        let drawn = tree.settle();
        assert!(
            !drawn.texts().contains(&NO_MATCH)
                && !drawn.texts().iter().any(|text| text.contains(" / ")),
            "typing in a tree without objects starts no search: {:?}",
            drawn.texts()
        );
    }

    // the box that filters an object tree says what typing in the tree does: under the pointer it
    // carries `type to find`. A user who never finds the box has no way to learn the tree answers keys.
    #[test]
    fn the_object_filter_box_hints_at_the_speed_search() {
        let mut tree = paa_panel();
        let box_at = tree.step(Vec::new()).center("filter objects");
        tree.step(vec![egui::Event::PointerMoved(box_at)]);
        // egui shows a tooltip once the pointer has stood still for its delay
        for _ in 0..40 {
            tree.step(Vec::new());
        }
        let drawn = tree.step(Vec::new());
        assert!(
            drawn.texts().contains(&"type to find"),
            "hovering the box says what the tree answers: {:?}",
            drawn.texts()
        );
    }

    // the box that filters the tree takes the typed text itself: with the panel tree-active, typing
    // into it hides the rows it misses and starts no search. A search reading the same keys lights a
    // row the box just hid, and the user sees two answers to one text.
    #[test]
    fn typing_in_the_object_filter_box_filters_rows_and_starts_no_search() {
        let mut tree = paa_panel();
        let box_at = tree.step(Vec::new()).center("filter objects");
        tree.step(click_at(box_at));
        tree.step(typed("paa51"));
        let drawn = tree.settle();
        assert!(
            !drawn.texts().contains(&"1 / 3") && !drawn.texts().contains(&NO_MATCH),
            "the box took the keys, so no search started: {:?}",
            drawn.texts()
        );
        let named = |wanted: &str| drawn.texts().iter().any(|text| name_of(text) == wanted);
        assert!(
            named("GBVPAA51") && !named("GBVPAA52"),
            "and the box filtered the rows: {:?}",
            drawn.texts()
        );
    }

    // a search over ten thousand loaded objects ranks once per keystroke: a frame that only scrolls,
    // or only moves between hits, ranks nothing again, or the panel pays a full ranking every frame.
    #[test]
    fn one_keystroke_ranks_once_however_many_frames_draw_the_search() {
        let names: Vec<String> = (0..10_000).map(|at| format!("t{at:04}")).collect();
        let objects: Vec<(&str, &str, ObjectKind)> = names
            .iter()
            .map(|name| ("dbo", name.as_str(), ObjectKind::Table))
            .collect();
        let listed = [("Sales", &objects[..])];
        let (mut tree, _) = tree(&[Held {
            current: "Sales",
            listed: &listed,
        }]);
        tree.step(click_at(egui::pos2(200.0, 600.0)));
        tree.step(typed("t"));
        tree.step(typed("1"));
        for _ in 0..5 {
            tree.step(Vec::new());
        }
        tree.step(key(egui::Key::Enter, egui::Modifiers::NONE));
        tree.step(key(egui::Key::Enter, egui::Modifiers::SHIFT));
        assert_eq!(
            tree.panel.search.ranks, 2,
            "one ranking per keystroke: the frames that only draw the search, and the ones that only \
             move between its hits, rank nothing"
        );
    }
}
