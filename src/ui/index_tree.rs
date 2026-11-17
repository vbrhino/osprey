//! The index tree of an open Elasticsearch connection: its indices and aliases, each opening into
//! the fields of its mapping. The rows are one flat list, so a frame lays out only the rows its
//! viewport shows.

use std::collections::{HashMap, HashSet};

use crate::db::catalog::Item;
use crate::db::protocol::Event;
use crate::es::protocol::EsCommand;
use crate::ui::icons;
use crate::ui::text_fit::{elide_middle, text_width};
use crate::ui::theme;

/// Hint in the box that narrows the indices.
const FILTER: &str = "filter indices";

/// Shown where an answer is on its way.
const LOADING: &str = "loading…";

/// Shown under an index whose mapping has no fields.
const NO_FIELDS: &str = "no fields";

/// Points a name keeps free beyond its measured width, so a width rounded down never cuts its last glyph.
const NAME_SLACK: f32 = 2.0;

/// What the app should do because of what the user did in the index tree.
pub enum IndexTreeAction {
    /// Send this command to the Elasticsearch thread.
    Send(EsCommand),
    /// Open a tab for this index or alias.
    Open(String),
}

/// What the tree knows of one answer it asked for.
enum Loaded {
    /// Asked for under this request id, its answer not seen yet.
    Loading(u64),
    /// The items the answer brought back.
    Ready(Vec<Item>),
    /// The request failed and the tree shows that; asking again is up to the next request.
    Failed(String),
}

/// One row of the flattened tree.
enum Row<'a> {
    /// An index or alias, open when its fields are listed under it.
    Entry { item: &'a Item, open: bool },
    /// A field of the entry above it.
    Field(&'a Item),
    /// Loading or failure text of the entry above it.
    Note { text: &'a str, error: bool },
}

/// The index tree of one open connection: indices listed on the first request, the fields of an
/// index on its first expand, both kept until [`IndexTree::reset`].
pub struct IndexTree {
    /// The indices and aliases; `None` until the first request.
    indices: Option<Loaded>,
    /// The fields of each index or alias the tree asked for.
    fields: HashMap<String, Loaded>,
    /// The indices and aliases last drawn open.
    open: HashSet<String>,
    next_id: u64,
    /// The filter box: a substring of the names to list, in any case.
    filter: String,
}

impl IndexTree {
    /// A tree with nothing listed yet.
    pub fn new() -> Self {
        Self {
            indices: None,
            fields: HashMap::new(),
            open: HashSet::new(),
            next_id: 0,
            filter: String::new(),
        }
    }

    /// Forgets every answer, every pending request and the filter: the tree starts over with a new
    /// connection.
    pub fn reset(&mut self) {
        self.indices = None;
        self.fields.clear();
        self.open.clear();
        self.filter.clear();
    }

    /// The `ListIndices` when the indices are neither listed nor on their way; a failed listing is
    /// asked for again.
    pub fn request(&mut self) -> Option<EsCommand> {
        if matches!(self.indices, Some(Loaded::Loading(_) | Loaded::Ready(_))) {
            return None;
        }
        let request_id = self.take_id();
        self.indices = Some(Loaded::Loading(request_id));
        Some(EsCommand::ListIndices { request_id })
    }

    /// The loaded fields of `index` (dotted names, type in `detail`); None until their listing
    /// answered.
    pub fn fields(&self, index: &str) -> Option<&[Item]> {
        match self.fields.get(index) {
            Some(Loaded::Ready(items)) => Some(items),
            _ => None,
        }
    }

    /// Stores the answer of an `EsListed` or `EsListFailed` this tree awaits; false, and nothing
    /// stored, when its request id is not the one pending for what it answers.
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::EsListed {
                request_id,
                index,
                items,
            } => self.store(index.as_deref(), *request_id, || {
                Loaded::Ready(sorted(items, index.is_none()))
            }),
            Event::EsListFailed {
                request_id,
                index,
                message,
            } => self.store(index.as_deref(), *request_id, || {
                Loaded::Failed(message.clone())
            }),
            _ => false,
        }
    }

    /// The filter box and the indices under it; returns everything the user set off in this frame.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<IndexTreeAction> {
        let mut actions = Vec::new();
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text(FILTER)
                .desired_width(f32::INFINITY),
        );
        let entries = match &self.indices {
            Some(Loaded::Ready(entries)) => entries,
            Some(Loaded::Failed(message)) => {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, message);
                return actions;
            }
            Some(Loaded::Loading(_)) | None => {
                ui.weak(LOADING);
                return actions;
            }
        };

        let rows = self.rows(entries);
        let row_height = ui.text_style_height(&egui::TextStyle::Body);
        let mut toggled = None;
        let mut opened = None;
        let pitch = row_height + ui.spacing().item_spacing.y;
        let view = ui.clip_rect();
        let first =
            (((view.min.y - ui.cursor().min.y) / pitch).floor().max(0.0) as usize).min(rows.len());
        let last = (((view.max.y - ui.cursor().min.y) / pitch).ceil().max(0.0) as usize + 1)
            .clamp(first, rows.len());
        ui.add_space(first as f32 * pitch);
        for row in &rows[first..last] {
            show_row(ui, row, row_height, &mut toggled, &mut opened);
        }
        ui.add_space((rows.len() - last) as f32 * pitch);
        drop(rows);

        if let Some(name) = toggled
            && !self.open.remove(&name)
        {
            actions.extend(self.expand(name).map(IndexTreeAction::Send));
        }
        actions.extend(opened.map(IndexTreeAction::Open));
        actions
    }

    /// Opens `name` and returns the `ListFields` it needs, when its fields are neither listed nor on
    /// their way; failed fields are asked for again.
    fn expand(&mut self, name: String) -> Option<EsCommand> {
        self.open.insert(name.clone());
        if matches!(
            self.fields.get(&name),
            Some(Loaded::Loading(_) | Loaded::Ready(_))
        ) {
            return None;
        }
        let request_id = self.take_id();
        self.fields
            .insert(name.clone(), Loaded::Loading(request_id));
        Some(EsCommand::ListFields {
            request_id,
            index: name,
        })
    }

    /// The rows of the tree: the entries that match the filter, each followed by its fields while
    /// open.
    fn rows<'a>(&'a self, entries: &'a [Item]) -> Vec<Row<'a>> {
        let needle = self.filter.to_lowercase();
        let mut rows = Vec::new();
        for item in entries
            .iter()
            .filter(|item| needle.is_empty() || item.name.to_lowercase().contains(&needle))
        {
            let open = self.open.contains(&item.name);
            rows.push(Row::Entry { item, open });
            if !open {
                continue;
            }
            match self.fields.get(&item.name) {
                Some(Loaded::Ready(fields)) if fields.is_empty() => rows.push(Row::Note {
                    text: NO_FIELDS,
                    error: false,
                }),
                Some(Loaded::Ready(fields)) => rows.extend(fields.iter().map(Row::Field)),
                Some(Loaded::Failed(message)) => rows.push(Row::Note {
                    text: message,
                    error: true,
                }),
                Some(Loaded::Loading(_)) | None => rows.push(Row::Note {
                    text: LOADING,
                    error: false,
                }),
            }
        }
        rows
    }

    /// Stores `loaded` for `index` (`None` for the indices), and only when `request_id` is the one
    /// pending for it.
    fn store(
        &mut self,
        index: Option<&str>,
        request_id: u64,
        loaded: impl FnOnce() -> Loaded,
    ) -> bool {
        let pending = match index {
            None => self.indices.as_ref(),
            Some(name) => self.fields.get(name),
        };
        let awaited = matches!(pending, Some(Loaded::Loading(id)) if *id == request_id);
        if awaited {
            match index {
                None => self.indices = Some(loaded()),
                Some(name) => {
                    self.fields.insert(name.to_owned(), loaded());
                }
            }
        }
        awaited
    }

    /// The next request id.
    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

impl Default for IndexTree {
    fn default() -> Self {
        Self::new()
    }
}

/// `items` by name; fields keep the order of the mapping.
fn sorted(items: &[Item], by_name: bool) -> Vec<Item> {
    let mut items = items.to_vec();
    if by_name {
        items.sort_by(|a, b| a.name.cmp(&b.name));
    }
    items
}

/// One row, always one text line high: the rows a frame skips take that height.
fn show_row(
    ui: &mut egui::Ui,
    row: &Row<'_>,
    height: f32,
    toggled: &mut Option<String>,
    opened: &mut Option<String>,
) {
    match row {
        Row::Entry { item, open } => {
            ui.horizontal(|ui| {
                let response = if *open {
                    theme::icon_label(ui, icons::CARET_DOWN, "Collapse")
                } else {
                    theme::icon_label(ui, icons::CARET_RIGHT, "Expand")
                };
                if response.clicked() {
                    *toggled = Some(item.name.clone());
                }
                let icon = if item.detail.starts_with("alias") {
                    icons::LIST
                } else {
                    icons::TABLE
                };
                let clicked = name_and_detail(
                    ui,
                    height,
                    &format!("{icon} {}", item.name),
                    &item.name,
                    &item.detail,
                );
                if clicked {
                    *opened = Some(item.name.clone());
                }
            });
        }
        Row::Field(field) => {
            ui.horizontal(|ui| {
                ui.add_space(ui.spacing().indent);
                name_and_detail(ui, height, &field.name, &field.name, &field.detail);
            });
        }
        Row::Note { text, error } => {
            ui.horizontal(|ui| {
                ui.add_space(ui.spacing().indent);
                if *error {
                    let color = ui.visuals().error_fg_color;
                    ui.add(egui::Label::new(egui::RichText::new(*text).color(color)).truncate());
                } else {
                    ui.add(egui::Label::new(egui::RichText::new(*text).weak()).truncate());
                }
            });
        }
    }
}

/// A name with the room it needs, cut in the middle where the row is too narrow, and the detail in
/// weak text behind it, cut first; true when the name was clicked. `full` is what the name shows on hover.
fn name_and_detail(ui: &mut egui::Ui, height: f32, name: &str, full: &str, detail: &str) -> bool {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let room = ui.available_width();
    let name_width = if detail.is_empty() {
        room
    } else {
        (text_width(ui, &font, name) + NAME_SLACK).min(room)
    };
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        egui::vec2(name_width, height),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            let shown = elide_middle(name, name_width - NAME_SLACK, |text| {
                text_width(ui, &font, text)
            });
            let response = ui.add(
                egui::Label::new(shown.as_ref())
                    .truncate()
                    .sense(egui::Sense::click()),
            );
            clicked = response.on_hover_text(full).clicked();
        },
    );
    if !detail.is_empty() && ui.available_width() > NAME_SLACK {
        ui.add(egui::Label::new(egui::RichText::new(detail).weak()).truncate());
    }
    clicked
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

    /// An index, alias or field with its detail.
    fn item(name: &str, detail: &str) -> Item {
        Item {
            name: name.to_owned(),
            detail: detail.to_owned(),
        }
    }

    /// The request id of a `ListIndices`.
    fn list_id(command: Option<EsCommand>) -> u64 {
        let Some(EsCommand::ListIndices { request_id }) = command else {
            panic!("request sends EsCommand::ListIndices");
        };
        request_id
    }

    /// The indices answer to request `request_id`.
    fn indices_answer(request_id: u64, items: &[Item]) -> Event {
        Event::EsListed {
            request_id,
            index: None,
            items: items.to_vec(),
        }
    }

    /// What one frame of the tree did: the actions it set off, and the text it painted where.
    struct Drawn {
        actions: Vec<IndexTreeAction>,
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

        /// The fields this frame asked for, as request id and index.
        fn field_requests(&self) -> Vec<(u64, String)> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    IndexTreeAction::Send(EsCommand::ListFields { request_id, index }) => {
                        Some((*request_id, index.clone()))
                    }
                    _ => None,
                })
                .collect()
        }

        /// The names this frame asked the app to open.
        fn opened(&self) -> Vec<&str> {
            self.actions
                .iter()
                .filter_map(|action| match action {
                    IndexTreeAction::Open(name) => Some(name.as_str()),
                    IndexTreeAction::Send(_) => None,
                })
                .collect()
        }
    }

    /// One frame of the tree in `ctx`, with `events` as its only input.
    fn frame(tree: &mut IndexTree, ctx: &egui::Context, events: Vec<egui::Event>) -> Drawn {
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

    /// A tree whose indices were requested and answered with `items`, drawn once.
    fn listed(items: &[Item]) -> (IndexTree, egui::Context, Drawn) {
        let ctx = ctx_without_animation();
        let mut tree = IndexTree::new();
        let id = list_id(tree.request());
        assert!(tree.apply(&indices_answer(id, items)));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        (tree, ctx, drawn)
    }

    // names that share a long prefix are told apart only when the cut keeps their ends.
    #[test]
    fn names_sharing_a_prefix_differ_in_a_narrow_tree() {
        let prefix = "calendar-timespend-command-connect_acl";
        let ctx = ctx_without_animation();
        let mut tree = IndexTree::new();
        let id = list_id(tree.request());
        let first = format!("{prefix}-backsync-link");
        let second = format!("{prefix}-backsync-assigned-schedules");
        assert!(tree.apply(&indices_answer(id, &[item(&first, ""), item(&second, "")])));
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(200.0, 400.0),
                )),
                focused: true,
                ..Default::default()
            },
            |ui| {
                in_panel_scroll(ui, |ui| tree.show(ui));
            },
        );
        let names: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .filter(|text| text.contains("calendar") && text.contains('…'))
            .collect();
        output.drop_without_applying_deltas();
        assert_eq!(names.len(), 2, "{names:?}");
        assert_ne!(names[0], names[1]);
        assert!(names.iter().any(|name| name.ends_with("-link")));
        assert!(names.iter().any(|name| name.ends_with("-schedules")));
    }

    // a cut name is readable only through its hover text: it must be the bare name, without the row's icon.
    #[test]
    fn hovering_a_row_shows_the_full_name() {
        let (mut tree, ctx, drawn) = listed(&[item("shop-orders-2026", "index · 12 docs · green")]);
        ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
        let name = drawn
            .painted
            .iter()
            .find(|(text, _)| text.ends_with("shop-orders-2026"))
            .map(|(_, rect)| rect.center())
            .expect("the row is drawn");
        let mut hovered = Vec::new();
        for step in 1..9 {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 400.0),
                    )),
                    time: Some(f64::from(step) * 0.5),
                    focused: true,
                    events: vec![egui::Event::PointerMoved(name)],
                    ..Default::default()
                },
                |ui| {
                    in_panel_scroll(ui, |ui| tree.show(ui));
                },
            );
            hovered = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            output.drop_without_applying_deltas();
        }
        assert!(
            hovered.iter().any(|text| text == "shop-orders-2026"),
            "tooltip: {hovered:?}"
        );
    }

    // A caret named by its glyph is read out as a private-use character, and one that keeps the
    // name of the other state tells a screen reader the wrong thing about the row.
    #[test]
    fn the_caret_is_named_by_what_a_click_does() {
        use egui_kittest::kittest::Queryable;
        let mut tree = IndexTree::new();
        let id = list_id(tree.request());
        assert!(tree.apply(&indices_answer(id, &[item("a", "index")])));
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(|ctx| {
                crate::ui::theme::install(ctx);
                ctx.global_style_mut(|style| style.animation_time = 0.0);
            })
            .build_ui_state(
                |ui, tree: &mut IndexTree| {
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

    // asking again while the listing is on its way or stored queues a request per frame; an answer
    // for another request or for a mapping is not the listing, and a failed listing must be
    // asked for again or the tree stays dead.
    #[test]
    fn the_indices_are_requested_once_and_only_their_own_answer_counts() {
        let mut tree = IndexTree::new();
        let first = list_id(tree.request());
        assert!(tree.request().is_none(), "pending: nothing to ask again");

        assert!(
            !tree.apply(&indices_answer(first + 1, &[])),
            "an id nobody awaits"
        );
        assert!(
            !tree.apply(&Event::EsListed {
                request_id: first,
                index: Some("logs".to_owned()),
                items: Vec::new(),
            }),
            "the fields of an index are not the listing"
        );
        assert!(!tree.apply(&Event::Disconnected), "not an answer at all");

        assert!(tree.apply(&Event::EsListFailed {
            request_id: first,
            index: None,
            message: "401 Unauthorized".to_owned(),
        }));
        let second = list_id(tree.request());
        assert_ne!(
            second, first,
            "a failed listing is asked for under a new id"
        );

        assert!(tree.apply(&indices_answer(second, &[item("logs", "index")])));
        assert!(tree.request().is_none(), "listed: nothing to ask for");
        assert!(
            !tree.apply(&indices_answer(second, &[])),
            "the same answer twice is not stored again"
        );
    }

    // rows in the order the cluster answered make the tree shuffle; a filter that is
    // case-sensitive hides the index the user types in lower case; the detail is the only place
    // that says what a row is.
    #[test]
    fn indices_and_aliases_list_sorted_with_detail_and_the_filter_ignores_case() {
        let (mut tree, ctx, drawn) = listed(&[
            item("orders", "alias → orders-2026"),
            item("Logs", "index · 12 docs · green"),
            item("metrics", "index · 3 docs · yellow"),
        ]);
        let names: Vec<&str> = drawn
            .texts()
            .into_iter()
            .filter(|text| text.contains(icons::TABLE) || text.contains(icons::LIST))
            .collect();
        assert_eq!(
            names,
            [
                format!("{} Logs", icons::TABLE),
                format!("{} metrics", icons::TABLE),
                format!("{} orders", icons::LIST),
            ]
        );
        assert!(drawn.texts().contains(&"index · 12 docs · green"));
        assert!(drawn.texts().contains(&"alias → orders-2026"));

        frame(&mut tree, &ctx, click_at(drawn.center(FILTER)));
        frame(&mut tree, &ctx, typed("LOG"));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let kept = format!("{} Logs", icons::TABLE);
        assert!(
            drawn.texts().contains(&kept.as_str()),
            "{:?}",
            drawn.texts()
        );
        assert!(
            !drawn.texts().iter().any(|text| text.contains("metrics")),
            "{:?}",
            drawn.texts()
        );
    }

    // expanding is where the mapping is fetched: a request per frame or per collapse floods the
    // cluster, a request per cluster instead of per index shows one index's fields under another.
    #[test]
    fn expanding_an_index_requests_its_fields_once_and_lists_them() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index"), item("b", "index")]);
        let first = frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_RIGHT)[0]),
        );
        let asked = first.field_requests();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].1, "a");

        let again = frame(&mut tree, &ctx, Vec::new());
        assert!(
            again.field_requests().is_empty(),
            "pending: no second request"
        );
        assert!(again.texts().contains(&LOADING));

        assert!(tree.apply(&Event::EsListed {
            request_id: asked[0].0,
            index: Some("a".to_owned()),
            items: vec![item("user.name", "keyword"), item("age", "long")],
        }));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let texts = drawn.texts();
        let at = |wanted: &str| texts.iter().position(|text| *text == wanted);
        assert!(at("user.name") < at("keyword"), "{texts:?}");
        assert!(at("keyword") < at("age"), "mapping order kept: {texts:?}");
        assert!(texts.contains(&"long"), "{texts:?}");

        frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_DOWN)[0]),
        );
        let collapsed = frame(&mut tree, &ctx, Vec::new());
        assert!(!collapsed.texts().contains(&"user.name"));
        let reopened = frame(
            &mut tree,
            &ctx,
            click_at(collapsed.centers(icons::CARET_RIGHT)[0]),
        );
        assert!(reopened.field_requests().is_empty(), "fields are kept");
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&"user.name"));
    }

    // a failed mapping that shows nothing leaves the user guessing, and one that is never asked
    // for again is dead until the connection is: the next expand retries.
    #[test]
    fn failed_fields_show_their_message_and_the_next_expand_asks_again() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index")]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let (request_id, _) = opened.field_requests()[0].clone();
        let message = "index_not_found_exception";
        assert!(tree.apply(&Event::EsListFailed {
            request_id,
            index: Some("a".to_owned()),
            message: message.to_owned(),
        }));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&message), "{:?}", drawn.texts());

        frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_DOWN)));
        let closed = frame(&mut tree, &ctx, Vec::new());
        let reopened = frame(&mut tree, &ctx, click_at(closed.center(icons::CARET_RIGHT)));
        let retry = reopened.field_requests();
        assert_eq!(retry.len(), 1, "expanding a failed index asks again");
        assert_ne!(retry[0].0, request_id);
    }

    // clicking the name is how a query tab starts, for an index and an alias alike; it must not
    // be the expand click.
    #[test]
    fn clicking_a_name_opens_it_without_expanding() {
        let (mut tree, ctx, drawn) =
            listed(&[item("logs", "index"), item("recent", "alias → logs")]);
        let alias = format!("{} recent", icons::LIST);
        let drawn = frame(&mut tree, &ctx, click_at(drawn.center(&alias)));
        assert_eq!(drawn.opened(), ["recent"]);
        assert!(drawn.field_requests().is_empty());

        let index = format!("{} logs", icons::TABLE);
        let drawn = frame(&mut tree, &ctx, click_at(drawn.center(&index)));
        assert_eq!(drawn.opened(), ["logs"]);
    }

    // a new connection must start collapsed, unfiltered and with its own fields: a reset that
    // keeps the open set, the fields or the filter shows the old cluster's state on the new one.
    #[test]
    fn reset_forgets_the_open_rows_the_fields_and_the_filter() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index"), item("b", "index")]);
        frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        frame(&mut tree, &ctx, click_at(drawn.center(FILTER)));
        frame(&mut tree, &ctx, typed("a"));

        tree.reset();
        let id = list_id(tree.request());
        assert!(tree.apply(&indices_answer(
            id,
            &[item("a", "index"), item("b", "index")]
        )));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn
                .texts()
                .contains(&format!("{} b", icons::TABLE).as_str()),
            "the filter is gone: {:?}",
            drawn.texts()
        );
        let opened = frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_RIGHT)[0]),
        );
        assert_eq!(
            opened.field_requests().len(),
            1,
            "a was collapsed and its fields forgotten"
        );
    }

    // one pending id per index: a shared id, or an answer stored under the wrong index, shows
    // one index's fields under another; an answer nobody awaits is not stored.
    #[test]
    fn field_answers_count_only_for_the_request_pending_for_their_index() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index"), item("b", "index")]);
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
        let (id_a, id_b) = (first.field_requests()[0].0, second.field_requests()[0].0);
        assert_ne!(id_a, id_b);

        let fields = |request_id, index: &str| Event::EsListed {
            request_id,
            index: Some(index.to_owned()),
            items: vec![item("field", "keyword")],
        };
        assert!(!tree.apply(&fields(id_b, "a")), "b's id is not a's");
        assert!(!tree.apply(&fields(id_a + 100, "a")), "an id nobody awaits");
        assert!(!tree.apply(&fields(id_a, "c")), "an index never requested");
        assert!(!tree.apply(&Event::EsListFailed {
            request_id: id_b,
            index: Some("a".to_owned()),
            message: "wrong".to_owned(),
        }));
        assert!(!tree.apply(&Event::EsListFailed {
            request_id: 99,
            index: None,
            message: "wrong".to_owned(),
        }));

        assert!(tree.apply(&fields(id_a, "a")));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        let fields_drawn = drawn
            .texts()
            .iter()
            .filter(|text| **text == "field")
            .count();
        assert_eq!(fields_drawn, 1, "only a is answered: {:?}", drawn.texts());
        assert!(drawn.texts().contains(&LOADING), "b still loads");
    }

    // fields() answering from a pending or failed listing, or under another index's name, hands the
    // filter bar fields that are not the index's.
    #[test]
    fn fields_are_known_only_after_their_own_listing_answered() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index"), item("b", "index")]);
        let opened = frame(
            &mut tree,
            &ctx,
            click_at(drawn.centers(icons::CARET_RIGHT)[0]),
        );
        assert!(tree.fields("a").is_none(), "still loading");

        let (request_id, _) = opened.field_requests()[0];
        assert!(tree.apply(&Event::EsListed {
            request_id,
            index: Some("a".to_owned()),
            items: vec![item("customer.name", "text")],
        }));
        let fields = tree.fields("a").expect("a is answered");
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].name, "customer.name");
        assert_eq!(fields[0].detail, "text");
        assert!(tree.fields("b").is_none(), "b was never asked");
    }

    // a stale failure must not replace a stored listing, and a failed listing shows its message
    // instead of the list.
    #[test]
    fn a_failed_listing_shows_its_message_and_a_stale_failure_changes_nothing() {
        let ctx = ctx_without_animation();
        let mut tree = IndexTree::new();
        let id = list_id(tree.request());
        let failure = |request_id| Event::EsListFailed {
            request_id,
            index: None,
            message: "connection refused".to_owned(),
        };
        assert!(!tree.apply(&failure(id + 1)));
        assert!(tree.apply(&failure(id)));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn.texts().contains(&"connection refused"),
            "{:?}",
            drawn.texts()
        );

        let id = list_id(tree.request());
        assert!(tree.apply(&indices_answer(id, &[item("a", "index")])));
        assert!(
            !tree.apply(&failure(id)),
            "a stored listing is not failed afterwards"
        );
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(
            drawn
                .texts()
                .contains(&format!("{} a", icons::TABLE).as_str())
        );
    }

    // an index without fields must say so: an empty expanded row looks like a hang.
    #[test]
    fn an_index_without_fields_says_so() {
        let (mut tree, ctx, drawn) = listed(&[item("a", "index")]);
        let opened = frame(&mut tree, &ctx, click_at(drawn.center(icons::CARET_RIGHT)));
        assert!(tree.apply(&Event::EsListed {
            request_id: opened.field_requests()[0].0,
            index: Some("a".to_owned()),
            items: Vec::new(),
        }));
        let drawn = frame(&mut tree, &ctx, Vec::new());
        assert!(drawn.texts().contains(&NO_FIELDS), "{:?}", drawn.texts());
        assert!(!drawn.texts().contains(&LOADING));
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

    /// The ids of the widgets a frame of the tree asked egui for focus with.
    fn asked_focus(
        tree: &mut IndexTree,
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
    // while the user walks the ui with Tab or the arrows: a tree that names a row by the index it
    // holds leaves one behind for every index it scrolls past, and two hundred screens of these
    // rows would be thousands of ids.
    #[test]
    fn scrolling_a_long_index_list_asks_egui_for_no_new_focus_ids() {
        let items: Vec<Item> = (0..10_000)
            .map(|number| item(&format!("index{number:04}"), "index"))
            .collect();
        let (mut tree, ctx, _) = listed(&items);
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
            "the tree draws indices egui can focus: {} ids on the first screen",
            first.len(),
        );
        assert!(
            seen.len() <= first.len() + 16,
            "two hundred screens of a 10 000-index list handed egui {} ids, more than the {} of one screen of them",
            seen.len(),
            first.len(),
        );
    }

    // a long list draws only its viewport and still reaches its last row: rows outside the
    // viewport must keep their space.
    #[test]
    fn a_long_list_draws_its_viewport_and_scrolls_to_the_last_row() {
        let items: Vec<Item> = (0..2000)
            .map(|number| item(&format!("index{number:04}"), "index"))
            .collect();
        let (mut tree, ctx, drawn) = listed(&items);
        let last = format!("{} index1999", icons::TABLE);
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
    }
}
