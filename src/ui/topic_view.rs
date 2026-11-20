//! The page a Pulsar topic opens as: its figures in a row on top, and below them its subscriptions,
//! its messages, or the schema its payloads are read with.

use egui::{Color32, Frame, Label, Margin, Rect, RichText, Stroke, TextEdit, Ui};

use crate::engine::health::bytes;
use crate::pulsar::messages::{self, Ask, MAX_MESSAGES, Message};
use crate::pulsar::schema::{Payload, Schema};
use crate::pulsar::tree::{Subscription, TopicStats};
use crate::ui::explorer::branch_row_height;
use crate::ui::icons;
use crate::ui::tabs::TopicTab;
use crate::ui::theme;
use crate::ui::value_view;

/// What the page says where the broker gave no figure for it.
pub const NOT_SHOWN: &str = "n/a";

/// Shown on the Overview tab of a topic whose stats answer named no subscription.
const NO_SUBSCRIPTIONS: &str = "no subscriptions";

/// Corner radius of a header pill: a lozenge, half the height the pill draws at.
const PILL_RADIUS: u8 = 9;
/// Air between a pill's text and its edge.
const PILL_MARGIN_X: i8 = 8;
const PILL_MARGIN_Y: i8 = 2;

/// Width of the bar that sets a subscription's backlog against the largest one on the page.
const BAR_WIDTH: f32 = 90.0;

/// Shown on the Messages tab before it has read any message.
const NO_MESSAGES: &str = "no messages read";

/// Shown on the Messages tab while its read is still bringing messages.
const READING: &str = "reading messages…";

/// Shown on the Messages tab when the grep leaves no message of the list.
const NO_MATCH: &str = "no message holds";

/// Shown on the Schema tab while the topic's schema is on its way.
const READING_SCHEMA: &str = "schema…";

/// Shown on the Schema tab of a topic the broker holds no schema for.
const NO_SCHEMA: &str = "no schema";

/// Bytes of a schema definition the page lays out; it names the rest instead, so a definition of a
/// megabyte does not cost every frame its text.
const DEFINITION_BYTES: usize = 1 << 16;

/// Shown where a message's payload is when the list holds no message picked.
const NO_MESSAGE: &str = "no message picked";

/// The label of the Messages tab's read button for the newest messages.
const LATEST: &str = "Latest";
/// The label of the Messages tab's read button for the oldest messages.
const EARLIEST: &str = "Earliest";
/// The label of the Messages tab's read button for the messages from the typed time on.
const FROM: &str = "From";
/// What the Messages tab calls the field it greps the payloads with.
const GREP: &str = "grep";

/// Width of the Messages tab's columns: publish time, key, size, and the message id weak.
const TIME_WIDTH: f32 = 150.0;
const KEY_WIDTH: f32 = 130.0;
const SIZE_WIDTH: f32 = 80.0;
const ID_WIDTH: f32 = 90.0;

/// Width of the fields of the Messages tab's controls.
const TIME_FIELD_WIDTH: f32 = 150.0;
const GREP_FIELD_WIDTH: f32 = 150.0;

/// The shape the Messages tab's `From` field takes, and the shorter one that still names a minute.
/// How the page writes a moment: the message list, the `From` field and the tab's default time.
pub const MOMENT: &str = "%Y-%m-%d %H:%M:%S";
const MINUTE: &str = "%Y-%m-%d %H:%M";

/// The sub-tabs of a topic page, in the order they are drawn.
const PAGES: [(&str, TopicPage); 3] = [
    ("Overview", TopicPage::Overview),
    ("Messages", TopicPage::Messages),
    ("Schema", TopicPage::Schema),
];

/// Which part of a topic page hangs below its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TopicPage {
    /// The topic's subscriptions, with their backlog and consumers.
    #[default]
    Overview,
    /// The topic's messages.
    Messages,
    /// The topic's schema.
    Schema,
}

/// What one frame of a topic page asks the app to do of the broker.
#[derive(Clone, Debug, PartialEq)]
pub enum TopicAction {
    /// Read the topic's messages as the page asks for them.
    Read(Ask),
    /// Stop the message read that is on its way.
    Stop,
}

/// The topic page: its header, its sub-tabs, and the body of the one on screen. `reading` says
/// whether the tab's query is still going, which is what the Messages tab offers Stop for; what the
/// frame asks the broker for comes back as actions.
pub fn show(ui: &mut Ui, tab: &mut TopicTab, reading: bool) -> Vec<TopicAction> {
    show_header(ui, &tab.topic, tab.stats.as_ref());
    ui.horizontal(|ui| {
        for (label, page) in PAGES {
            if ui.selectable_label(tab.page == page, label).clicked() {
                tab.page = page;
            }
        }
    });
    ui.separator();
    let mut actions = Vec::new();
    match tab.page {
        TopicPage::Overview => match tab.stats.as_ref() {
            Some(stats) => show_overview(ui, stats),
            None => {
                ui.spinner();
            }
        },
        TopicPage::Messages => show_messages(ui, tab, reading, &mut actions),
        TopicPage::Schema => show_schema(ui, &tab.schema),
    }
    actions
}

/// The Schema body: what the broker says of the topic's schema — its kind, its version and its
/// definition on lines — or why the page does not know them.
fn show_schema(ui: &mut Ui, schema: &Schema) {
    match schema {
        Schema::Waiting => {
            ui.weak(READING_SCHEMA);
        }
        Schema::Absent => {
            ui.weak(NO_SCHEMA);
        }
        Schema::Failed(why) => {
            ui.colored_label(ui.visuals().error_fg_color, why);
        }
        Schema::Held(held) => {
            egui::Grid::new("topic schema")
                .striped(true)
                .show(ui, |ui| {
                    for (name, value) in [
                        ("type", held.kind.label()),
                        ("version", held.version.to_string()),
                    ] {
                        ui.weak(name);
                        ui.label(value);
                        ui.end_row();
                    }
                });
            ui.separator();
            show_definition(ui, &held.definition);
        }
    }
}

/// The definition of the topic's schema, in the font it was written in; a definition over
/// [`DEFINITION_BYTES`] is drawn to that byte and the rest is named.
fn show_definition(ui: &mut Ui, definition: &str) {
    let mut end = DEFINITION_BYTES.min(definition.len());
    // a byte of the form `10xxxxxx` continues the character before it: the cut backs off to where a
    // character begins, so the text it keeps is whole characters to the last one
    while end > 0 && !definition.is_char_boundary(end) {
        end -= 1;
    }
    if end < definition.len() {
        ui.weak(format!(
            "first {} of {}",
            bytes(end as u64),
            bytes(definition.len() as u64)
        ));
    }
    egui::ScrollArea::vertical()
        .id_salt("topic schema definition")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(&definition[..end]).monospace())
                    .wrap()
                    .selectable(false),
            );
        });
}

/// The row above the page: the topic the broker answered, then pills for what its stats say of it.
/// Nothing here asks the broker anything, so the row costs one stats read per open or refresh and
/// nothing per frame.
fn show_header(ui: &mut Ui, topic: &str, stats: Option<&TopicStats>) {
    let tone = theme::tone_color(theme::Tone::Keyword);
    let edge = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.horizontal(|ui| {
        ui.colored_label(tone, icons::BROADCAST);
        ui.label(RichText::new(topic).strong());
        let Some(stats) = stats else {
            ui.add(egui::Spinner::new());
            return;
        };
        if let Some(partitions) = partitions_text(stats.partitions) {
            pill(ui, &partitions, edge);
        }
        pill(ui, &rate_text(stats.rate_in, "in"), edge);
        pill(ui, &rate_text(stats.rate_out, "out"), edge);
        pill(ui, &storage_text(stats.storage), edge);
        pill(ui, stats.schema.as_deref().unwrap_or(NOT_SHOWN), edge);
    });
}

/// What the header says about a topic split over `partitions`: `3 partitions`, `1 partition`, and
/// nothing at all for a topic the broker keeps whole.
pub fn partitions_text(partitions: u64) -> Option<String> {
    match partitions {
        0 => None,
        1 => Some("1 partition".to_owned()),
        parts => Some(format!("{parts} partitions")),
    }
}

/// What a rate of `rate` messages per second is called on the page, in the direction it goes.
pub fn rate_text(rate: f64, direction: &str) -> String {
    let whole = (rate * 10.0).round() / 10.0;
    let text = if whole.fract() == 0.0 {
        format!("{:.0}", whole)
    } else {
        format!("{whole:.1}")
    };
    format!("{text} msg/s {direction}")
}

/// What the page says about a topic holding `storage` bytes of ledgers.
pub fn storage_text(storage: u64) -> String {
    bytes(storage)
}

/// What the status line says about the figures of `stats`: the clock time the broker answered.
pub fn stats_time(stats: &TopicStats) -> String {
    chrono::DateTime::from_timestamp_millis(stats.read_at).map_or_else(
        || format!("stats {NOT_SHOWN}"),
        |then| {
            format!(
                "stats at {}",
                then.with_timezone(&chrono::Local).format("%H:%M:%S")
            )
        },
    )
}

/// The Overview body: one row per subscription — its name, its type, its consumers, its backlog
/// with a bar of its share of the largest backlog on the page, and its rate out.
fn show_overview(ui: &mut Ui, stats: &TopicStats) {
    if stats.subscriptions.is_empty() {
        ui.weak(NO_SUBSCRIPTIONS);
        return;
    }
    let largest = stats
        .subscriptions
        .iter()
        .map(|held| held.backlog)
        .max()
        .unwrap_or_default();
    egui::Grid::new("topic subscriptions")
        .striped(true)
        .show(ui, |ui| {
            for header in [
                "subscription",
                "type",
                "consumers",
                "backlog",
                "",
                "rate out",
            ] {
                ui.weak(header);
            }
            ui.end_row();
            for subscription in &stats.subscriptions {
                let warning = warns(subscription);
                let color = if warning {
                    ui.visuals().warn_fg_color
                } else {
                    ui.visuals().strong_text_color()
                };
                if warning {
                    ui.colored_label(ui.visuals().warn_fg_color, icons::WARNING);
                } else {
                    ui.label("");
                }
                ui.label(RichText::new(&subscription.name).color(color));
                ui.label(if subscription.kind.is_empty() {
                    NOT_SHOWN
                } else {
                    subscription.kind.as_str()
                });
                ui.label(subscription.consumers.to_string());
                ui.label(RichText::new(subscription.backlog.to_string()).color(color));
                backlog_bar(ui, subscription.backlog, largest, warning);
                ui.label(rate_text(subscription.rate_out, "out"));
                ui.end_row();
            }
        });
}

/// Whether a subscription is drawn as a warning: messages wait for it and nothing reads them.
pub fn warns(subscription: &Subscription) -> bool {
    subscription.backlog > 0 && subscription.consumers == 0
}

/// The bar of a subscription row: filled to its share of the largest backlog on the page, so the
/// rows say which subscription is falling behind without reading their numbers.
fn backlog_bar(ui: &mut Ui, backlog: u64, largest: u64, warning: bool) {
    let height = ui.text_style_height(&egui::TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(BAR_WIDTH, height), egui::Sense::hover());
    let edge = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if backlog == 0 {
        return;
    }
    let share = if largest == 0 {
        1.0
    } else {
        (backlog as f64 / largest as f64) as f32
    };
    let fill = if warning {
        ui.visuals().warn_fg_color
    } else {
        theme::tone_color(theme::Tone::Number)
    };
    ui.painter().rect_filled(
        Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * share.min(1.0), rect.height()),
        ),
        0.0,
        fill,
    );
}

/// The Messages body: the controls of the read, the messages it brought, and beside them the
/// payload of the one picked and the headers the broker answered it with.
fn show_messages(ui: &mut Ui, tab: &mut TopicTab, reading: bool, actions: &mut Vec<TopicAction>) {
    show_controls(ui, tab, reading, actions);
    if tab.messages.is_empty() {
        ui.weak(if reading { READING } else { NO_MESSAGES });
        return;
    }
    let kept = tab.filter.rows(&tab.messages, &tab.grep);
    if kept.is_empty() {
        ui.weak(format!("{NO_MATCH} {}", tab.grep));
        return;
    }
    // The pane shows a message the list holds: a pick the grep filtered out is replaced by the first
    // row that survived it, so the payload beside the list is one the user can also see above it.
    let first = kept[0];
    if !tab.selected.is_some_and(|picked| kept.contains(&picked)) {
        tab.selected = Some(first);
    }
    ui.columns(2, |columns| {
        show_list(&mut columns[0], &tab.messages, kept, &mut tab.selected);
        show_payload(
            &mut columns[1],
            &mut tab.decoded,
            &tab.schema,
            &tab.messages,
            tab.selected,
        );
    });
}

/// The controls of the Messages tab: how many messages the read asks for, from where, what the list
/// greps their payloads for, and Stop while a read is on its way. A `From` field that is no time
/// says so and asks the broker for nothing.
fn show_controls(ui: &mut Ui, tab: &mut TopicTab, reading: bool, actions: &mut Vec<TopicAction>) {
    let mut refused = None;
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut tab.count)
                .range(1..=MAX_MESSAGES)
                .suffix(" messages"),
        );
        if ui.button(LATEST).clicked() {
            actions.push(TopicAction::Read(Ask::Latest(tab.count)));
        }
        if ui.button(EARLIEST).clicked() {
            actions.push(TopicAction::Read(Ask::Earliest(tab.count)));
        }
        ui.add(
            TextEdit::singleline(&mut tab.from)
                .desired_width(TIME_FIELD_WIDTH)
                .hint_text("YYYY-MM-DD HH:MM:SS"),
        );
        if ui.button(FROM).clicked() {
            match time_ms(&tab.from) {
                Some(at) => actions.push(TopicAction::Read(Ask::From {
                    at,
                    count: tab.count,
                })),
                None => refused = Some(format!("{} is no time", tab.from)),
            }
        }
        ui.separator();
        ui.label(GREP);
        ui.add(
            TextEdit::singleline(&mut tab.grep)
                .desired_width(GREP_FIELD_WIDTH)
                .hint_text("payload"),
        );
        if reading && theme::icon_button(ui, icons::STOP, "stop this read").clicked() {
            actions.push(TopicAction::Stop);
        }
    });
    if let Some(refused) = refused {
        ui.colored_label(ui.visuals().error_fg_color, refused);
    }
}

/// The messages a read brought, one row each, in the order that read lists them: the rows outside
/// the viewport are the space they would take, so a thousand of them cost what is on screen.
fn show_list(ui: &mut Ui, messages: &[Message], kept: &[usize], picked: &mut Option<usize>) {
    let height = branch_row_height(ui);
    egui::ScrollArea::vertical()
        .id_salt("topic messages")
        .auto_shrink([false, false])
        .show_rows(ui, height, kept.len(), |ui, rows| {
            for row in rows {
                let index = kept[row];
                if show_row(ui, &messages[index], index, *picked == Some(index), height) {
                    *picked = Some(index);
                }
            }
        });
}

/// One row of the message list: when it was published, its key, its size, and where the broker
/// keeps it weak behind them; true when the row was clicked. The row is one fixed height, which is
/// what the virtualised list counts on.
fn show_row(ui: &mut Ui, message: &Message, index: usize, selected: bool, height: f32) -> bool {
    let rect = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), height));
    if selected {
        ui.painter().rect_filled(
            rect,
            0.0,
            ui.visuals().selection.bg_fill.gamma_multiply(0.35),
        );
    }
    ui.horizontal(|ui| {
        let when = publish_text(message.published_at);
        let size = bytes(message.size);
        for (text, width, weak) in [
            (when.as_str(), TIME_WIDTH, false),
            (message.key.as_str(), KEY_WIDTH, false),
            (size.as_str(), SIZE_WIDTH, false),
            (message.id.as_str(), ID_WIDTH, true),
        ] {
            let text = if weak {
                RichText::new(text).weak()
            } else {
                RichText::new(text)
            };
            ui.add_sized([width, height], Label::new(text).truncate());
        }
    });
    theme::clickable(ui.interact(
        rect,
        ui.scope_id().with(("topic message", index)),
        egui::Sense::click(),
    ))
    .clicked()
}

/// The payload of the picked message in the shape it has — read by the topic's schema when the
/// schema says how, and otherwise a JSON tree, text or a hex dump — and the broker's `X-Pulsar-*`
/// headers of it under that. A payload the walk cut short says how much of it the broker holds.
fn show_payload(
    ui: &mut Ui,
    decoded: &mut Decoded,
    schema: &Schema,
    messages: &[Message],
    picked: Option<usize>,
) {
    let Some(index) = picked.filter(|index| *index < messages.len()) else {
        ui.weak(NO_MESSAGE);
        return;
    };
    let message = &messages[index];
    // The pane's value is kept under where the broker keeps the message, not under its row in the
    // list: a read streams its messages in, rows shift, and two payloads of the same length are not
    // the same message.
    let (ledger, entry) = match messages::header_position(&message.id) {
        Some(at) => (at.ledger as usize, at.entry as usize),
        None => (index, 0),
    };
    let read = decoded.of(message, schema);
    // A payload the schema does not fit is shown as the bytes the broker holds, with the reason weak
    // above them; one it reads is shown as the JSON it read.
    let source = match read {
        Payload::Decoded(json) => json.as_bytes(),
        Payload::Held | Payload::Corrupt(_) => message.payload.as_slice(),
    };
    let value = value_view::cached(ui, (ledger, entry, 0), source);
    if let Payload::Corrupt(why) = read {
        ui.weak(why);
    }
    ui.label(RichText::new(value.label()).strong());
    if (message.size as usize) > message.payload.len() {
        ui.weak(format!(
            "payload cut at {} of {}",
            bytes(message.payload.len() as u64),
            bytes(message.size)
        ));
    }
    value_view::show(ui, &value);
    ui.separator();
    ui.weak("properties");
    for (name, held) in &message.properties {
        ui.add(Label::new(RichText::new(format!("{name}={held}")).monospace()).truncate());
    }
}

/// The payload the value pane shows, read by the topic's schema once for the message it was read
/// from: a payload of a megabyte decoded again on every frame the pane is drawn would cost the pane
/// its frame time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decoded {
    /// The message the reading below is of, by the id the broker answered it with.
    id: String,
    /// The version of the schema it was read with; None while no schema is known for the topic.
    version: Option<i64>,
    /// Its payload as that schema reads it.
    read: Payload,
}

impl Decoded {
    /// The pane's reading of `message`'s payload: read once, and again only when the pane moves to
    /// another message or the topic's schema turned up since it was read.
    pub fn of(&mut self, message: &Message, schema: &Schema) -> &Payload {
        let Schema::Held(held) = schema else {
            if self.id != message.id || self.version.is_some() || self.read != Payload::Held {
                *self = Self {
                    id: message.id.clone(),
                    version: None,
                    read: Payload::Held,
                };
            }
            return &self.read;
        };
        if self.id != message.id || self.version != Some(held.version) {
            *self = Self {
                id: message.id.clone(),
                version: Some(held.version),
                read: held.payload(&message.payload),
            };
        }
        &self.read
    }
}

/// What the message list says of a message published at `at` milliseconds since the epoch: its local
/// date and time, and `n/a` for a moment the page cannot place.
pub fn publish_text(at: i64) -> String {
    chrono::DateTime::from_timestamp_millis(at).map_or_else(
        || NOT_SHOWN.to_owned(),
        |at| at.with_timezone(&chrono::Local).format(MOMENT).to_string(),
    )
}

/// The milliseconds since the epoch the `From` field's time names, in the zone the app runs in; a
/// time that names no moment, or names one twice across a change of zone, is no time at all.
pub fn time_ms(text: &str) -> Option<i64> {
    let text = text.trim();
    let at = chrono::NaiveDateTime::parse_from_str(text, MOMENT)
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(text, MINUTE))
        .ok()?;
    chrono::TimeZone::from_local_datetime(&chrono::Local, &at)
        .single()
        .map(|at| at.timestamp_millis())
}

/// One pill of the header row: `text` in a frame outlined in `color`.
fn pill(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(PILL_RADIUS)
        .inner_margin(Margin::symmetric(PILL_MARGIN_X, PILL_MARGIN_Y))
        .show(ui, |ui| {
            ui.label(text);
        });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::pulsar::messages::{DEFAULT_MESSAGES, Filter};
    use crate::pulsar::schema::{TopicSchema, answer};

    use super::*;

    /// The text a page drew, in the order it drew it.
    fn painted(tab: &TopicTab) -> Vec<String> {
        let mut tab = tab.clone();
        frame(&egui::Context::default(), &mut tab, false, Vec::new()).texts()
    }

    /// What one frame of a page did: the actions it asked the app for, and the text it painted
    /// where.
    struct Drawn {
        actions: Vec<TopicAction>,
        painted: Vec<(String, egui::Rect)>,
    }

    impl Drawn {
        /// The text the page painted, in the order it painted it.
        fn texts(&self) -> Vec<String> {
            self.painted.iter().map(|(text, _)| text.clone()).collect()
        }

        /// True when some text the page painted is `wanted`.
        fn has(&self, wanted: &str) -> bool {
            self.painted.iter().any(|(text, _)| text == wanted)
        }

        /// The centre of `wanted`: a click there lands on what painted it.
        fn at(&self, wanted: &str) -> egui::Pos2 {
            self.painted
                .iter()
                .find(|(text, _)| text == wanted)
                .unwrap_or_else(|| panic!("{wanted} is drawn: {:?}", self.texts()))
                .1
                .center()
        }
    }

    /// One frame of `tab` with `reading` as the state of its query and `events` as its only input.
    fn frame(
        ctx: &egui::Context,
        tab: &mut TopicTab,
        reading: bool,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let mut actions = Vec::new();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                actions = show(ui, tab, reading);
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
        output.drop_without_applying_deltas();
        Drawn { actions, painted }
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

    /// The widths of the backlog bars a page painted, in the order it painted them.
    fn bars(tab: &TopicTab) -> Vec<f32> {
        let fill = theme::tone_color(theme::Tone::Number);
        let ctx = egui::Context::default();
        let mut tab = tab.clone();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &mut tab, false);
        });
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.width()),
                _ => None,
            })
            .collect()
    }

    /// A page of one topic with `subscriptions`, its figures otherwise answered.
    fn page(subscriptions: Vec<Subscription>) -> TopicTab {
        TopicTab {
            topic: "public/default/orders".to_owned(),
            partitioned: true,
            page: TopicPage::default(),
            stats: Some(TopicStats {
                topic: "public/default/orders".to_owned(),
                partitions: 3,
                rate_in: 2.5,
                rate_out: 1.5,
                storage: 4096,
                backlog: subscriptions.iter().map(|held| held.backlog).sum(),
                schema: Some("AVRO".to_owned()),
                subscriptions,
                read_at: 1_700_000_000_000,
            }),
            ask: Ask::default(),
            count: DEFAULT_MESSAGES,
            from: "2026-11-17 07:00:00".to_owned(),
            grep: String::new(),
            messages: Vec::new(),
            selected: None,
            filter: Filter::default(),
            schema: Schema::default(),
            decoded: Decoded::default(),
        }
    }

    /// The Messages tab of the same topic, holding `messages` with the first of them picked.
    fn messages_page(messages: Vec<Message>) -> TopicTab {
        TopicTab {
            page: TopicPage::Messages,
            selected: (!messages.is_empty()).then_some(0),
            messages,
            ..page(Vec::new())
        }
    }

    /// The message the broker keeps at `id`: published at `at`, keyed by its number, holding
    /// `agreement` in its payload and answered with the headers of itself.
    fn held(id: &str, at: i64, agreement: &str) -> Message {
        Message {
            id: id.to_owned(),
            published_at: at,
            key: format!("key-{}", id.trim_start_matches("247:")),
            size: 28,
            payload: format!("{{\"agreement\":\"{agreement}\"}}").into_bytes(),
            properties: vec![
                ("x-pulsar-message-id".to_owned(), id.to_owned()),
                (
                    "x-pulsar-producer-name".to_owned(),
                    format!("producer-{id}"),
                ),
            ],
        }
    }

    /// The definition of a record of a long, a string and a nullable string, as a broker answers it.
    const AGREEMENT: &str = r#"{"type":"record","name":"Agreement","fields":[{"name":"id","type":"long"},{"name":"kind","type":"string"},{"name":"note","type":["null","string"]}]}"#;

    /// The topic's Avro schema, out of the answer a broker gives for it.
    fn avro_schema() -> TopicSchema {
        answer(
            "public/default/orders",
            &json!({"version": 3, "type": "AVRO", "data": AGREEMENT}),
        )
        .expect("an answer with a kind")
    }

    /// That record as Avro binary: `42` as a zigzag long, `agreement` as a length and its bytes, and
    /// the null branch of the `["null","string"]` union — written out here, so the reader the app
    /// makes of the schema is not what the test trusts.
    fn record() -> Vec<u8> {
        let mut bytes = vec![0x54, 0x12];
        bytes.extend_from_slice(b"agreement");
        bytes.push(0x00);
        bytes
    }

    /// A subscription of `name` waiting on `backlog` messages for `consumers` consumers.
    fn subscription(name: &str, kind: &str, consumers: u64, backlog: u64) -> Subscription {
        Subscription {
            name: name.to_owned(),
            kind: kind.to_owned(),
            consumers,
            backlog,
            rate_out: 0.0,
        }
    }

    // The header is what a user reads first: every figure the broker summed has to be in it, and a
    // topic the broker keeps whole has no partition count to claim.
    #[test]
    fn the_header_shows_every_figure_the_stats_answer_gave() {
        let tab = page(vec![subscription("s1", "Exclusive", 0, 5)]);
        let drawn = painted(&tab);
        for wanted in [
            "public/default/orders",
            "3 partitions",
            "2.5 msg/s in",
            "1.5 msg/s out",
            "4,0 KB",
            "AVRO",
        ] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not in the header: {drawn:?}"
            );
        }

        let whole = TopicTab {
            stats: Some(TopicStats {
                partitions: 0,
                schema: None,
                ..TopicStats::default()
            }),
            ..page(Vec::new())
        };
        let drawn = painted(&whole);
        assert!(
            !drawn.iter().any(|text| text.contains("partition")),
            "a whole topic claims no partition count: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|text| text == NOT_SHOWN),
            "a topic with no schema known says so: {drawn:?}"
        );
    }

    // A rate of nothing reads `0 msg/s`, not `0.0 msg/s`, and a rate the broker rounds to a whole
    // number keeps its decimals out of the pill.
    #[test]
    fn a_rate_says_how_many_and_which_way() {
        assert_eq!(rate_text(0.0, "in"), "0 msg/s in");
        assert_eq!(rate_text(2.54, "out"), "2.5 msg/s out");
        assert_eq!(rate_text(12.0, "in"), "12 msg/s in");
        assert_eq!(partitions_text(1), Some("1 partition".to_owned()));
        assert_eq!(partitions_text(3), Some("3 partitions".to_owned()));
        assert_eq!(partitions_text(0), None);
        assert_eq!(storage_text(512), "512 B");
    }

    // The backlog bar is drawn against the largest backlog on the page: one drawn against the row
    // it sits in makes every bar the same length, and one drawn against the topic's total hides
    // which subscription is the one falling behind.
    #[test]
    fn the_backlog_bar_is_the_shares_of_the_largest_backlog() {
        let tab = page(vec![
            subscription("s1", "Shared", 1, 10),
            subscription("s2", "Shared", 1, 5),
            subscription("idle", "Shared", 1, 0),
        ]);
        let bars = bars(&tab);
        assert_eq!(
            bars.len(),
            2,
            "a backlog of nothing fills nothing: {bars:?}"
        );
        assert!(
            bars.iter().any(|width| (*width - BAR_WIDTH).abs() < 0.5),
            "the largest backlog fills the bar: {bars:?}"
        );
        assert!(
            bars.iter()
                .any(|width| (*width - BAR_WIDTH / 2.0).abs() < 0.5),
            "half the largest backlog fills half the bar: {bars:?}"
        );
    }

    // A subscription with messages waiting and no consumer is the one a developer needs to see:
    // it carries the warning mark, and a subscription that is only slow does not.
    #[test]
    fn a_backlog_nobody_reads_is_marked_and_a_read_backlog_is_not() {
        let stuck = page(vec![
            subscription("s1", "Exclusive", 0, 5),
            subscription("s2", "Shared", 2, 5),
        ]);
        let drawn = painted(&stuck);
        assert_eq!(
            drawn.iter().filter(|text| **text == icons::WARNING).count(),
            1,
            "only the consumer-less subscription is marked: {drawn:?}"
        );
        for wanted in ["s1", "Exclusive", "0", "5"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not in the row: {drawn:?}"
            );
        }

        assert!(warns(&subscription("s1", "Exclusive", 0, 5)));
        assert!(!warns(&subscription("s1", "Exclusive", 1, 5)));
        assert!(!warns(&subscription("s1", "Exclusive", 0, 0)));
    }

    // A topic nobody has subscribed to has no rows to draw, and a page whose figures have not come
    // in yet has nothing to draw: neither may leave an empty panel that reads as a topic with a
    // subscription of nothing.
    #[test]
    fn no_subscriptions_and_no_figures_yet_say_what_they_are() {
        let empty = painted(&page(Vec::new()));
        assert!(
            empty.iter().any(|text| text == NO_SUBSCRIPTIONS),
            "{empty:?}"
        );

        let waiting = TopicTab {
            stats: None,
            ..page(Vec::new())
        };
        let drawn = painted(&waiting);
        assert!(
            !drawn.iter().any(|text| text == NO_SUBSCRIPTIONS),
            "no figures yet is not no subscriptions: {drawn:?}"
        );
    }

    // The sub-tabs are the page's shape: all three are drawn, and the Overview body is the one on
    // screen until another is chosen.
    #[test]
    fn the_sub_tabs_are_drawn_and_the_page_starts_on_overview() {
        let tab = page(vec![subscription("s1", "Exclusive", 0, 5)]);
        let drawn = painted(&tab);
        for wanted in ["Overview", "Messages", "Schema", "s1"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not drawn: {drawn:?}"
            );
        }
        assert_eq!(tab.page, TopicPage::Overview);
    }

    // The status line says when the figures were read: a timestamp the page cannot place says so
    // rather than a time of nothing.
    #[test]
    fn the_status_says_when_the_stats_were_read() {
        let stats = TopicStats {
            read_at: 1_700_000_000_000,
            ..TopicStats::default()
        };
        let text = stats_time(&stats);
        assert!(text.starts_with("stats at "), "{text}");
        assert!(
            text[9..]
                .chars()
                .all(|digit| digit.is_ascii_digit() || digit == ':'),
            "{text}: a clock time"
        );
        assert_eq!(
            stats_time(&TopicStats {
                read_at: i64::MAX,
                ..TopicStats::default()
            }),
            format!("stats {NOT_SHOWN}")
        );
    }

    // The row of a message is what tells one of a thousand from the next, and the pane beside the
    // list shows the payload of the one picked: a row without its time, key, size or id is a list of
    // messages that all read the same, and a pane that keeps the message picked before shows a
    // payload the user is not looking at.
    #[test]
    fn a_message_row_names_the_message_and_the_picked_one_shows_its_payload() {
        let ctx = egui::Context::default();
        let newest = held("247:4", 1_700_000_001_000, "agreement-42");
        let older = held("247:3", 1_700_000_000_000, "agreement-7");
        let mut tab = messages_page(vec![newest.clone(), older]);
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        for wanted in [
            &publish_text(newest.published_at),
            "key-4",
            "28 B",
            "247:4",
            "json · 28 B",
            "x-pulsar-producer-name=producer-247:4",
        ] {
            assert!(
                drawn.has(wanted),
                "{wanted} is not drawn: {:?}",
                drawn.texts()
            );
        }
        assert!(
            !drawn.has("x-pulsar-producer-name=producer-247:3"),
            "the pane shows the picked message: {:?}",
            drawn.texts()
        );

        let drawn = frame(&ctx, &mut tab, false, click_at(drawn.at("key-3")));
        assert_eq!(
            tab.selected,
            Some(1),
            "the row of the older message was clicked"
        );
        assert!(
            drawn.has("x-pulsar-producer-name=producer-247:3"),
            "the pane followed the click: {:?}",
            drawn.texts()
        );
    }

    // Grep is what finds the one message of an agreement in a window of five hundred: the list keeps
    // the messages whose payload holds it, and a grep that holds nothing says so rather than drawing
    // an empty list that reads as a topic without messages.
    #[test]
    fn a_grep_keeps_the_messages_whose_payload_holds_it() {
        let ctx = egui::Context::default();
        let mut tab = messages_page(vec![
            held("247:4", 1_700_000_001_000, "agreement-42"),
            held("247:3", 1_700_000_000_000, "agreement-7"),
        ]);
        tab.grep = "agreement-42".to_owned();
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(drawn.has("key-4"), "the match stays: {:?}", drawn.texts());
        assert!(
            !drawn.has("key-3"),
            "the message that does not hold it is gone: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.has("\"agreement-42\""),
            "and the payload beside the list is the message the list holds: {:?}",
            drawn.texts()
        );

        tab.grep = "agreement-43".to_owned();
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has(&format!("{NO_MATCH} agreement-43")),
            "a grep that holds nothing says so: {:?}",
            drawn.texts()
        );
    }

    // A payload that is no text is shown as the bytes it is: a pane that ran it through a lossy
    // string would draw replacement characters and hide what the producer sent.
    #[test]
    fn a_payload_that_is_no_text_is_shown_as_a_hex_dump() {
        let ctx = egui::Context::default();
        let mut binary = held("247:4", 1_700_000_001_000, "x");
        binary.payload = vec![0xff, 0x00, 0x42, 0x80, 0x01];
        binary.size = 5;
        let mut tab = messages_page(vec![binary]);
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has("hex · 5 B"),
            "the pane names the shape of the payload: {:?}",
            drawn.texts()
        );
    }

    // The pane reads a payload with the topic's schema: an Avro payload shows as the fields the
    // schema says it holds, and one the schema does not fit shows the bytes the broker holds with the
    // reason weak above them — a pane that only ever shows bytes shows a record nobody can read, and
    // one that drops the payload on a read failure shows nothing at all.
    #[test]
    fn the_page_reads_a_payload_with_the_topics_schema() {
        let ctx = egui::Context::default();
        let mut good = held("247:4", 1_700_000_001_000, "x");
        good.payload = record();
        good.size = good.payload.len() as u64;
        let mut tab = TopicTab {
            schema: Schema::Held(avro_schema()),
            ..messages_page(vec![good])
        };
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        for wanted in ["id:", "42", "kind:", "\"agreement\"", "note:", "null"] {
            assert!(
                drawn.has(wanted),
                "{wanted} is not in the payload the schema read: {:?}",
                drawn.texts()
            );
        }

        let mut cut = held("247:5", 1_700_000_002_000, "x");
        cut.payload = record()[..4].to_vec();
        cut.size = cut.payload.len() as u64;
        let mut tab = TopicTab {
            schema: Schema::Held(avro_schema()),
            ..messages_page(vec![cut])
        };
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.texts().iter().any(|text| text.ends_with("· 4 B")),
            "the bytes the broker holds stay on screen: {:?}",
            drawn.texts()
        );
        assert!(
            drawn
                .texts()
                .iter()
                .any(|text| text.contains("not what the topic's schema says")),
            "and the reason for them stands above them: {:?}",
            drawn.texts()
        );
    }

    // The Schema tab says what the broker said of the topic's schema — its kind, its version and its
    // definition on lines — and when it said nothing, or refused, which of those it is: a tab that
    // reads "no schema" while the read is still on its way tells the user something that is not true.
    #[test]
    fn the_schema_tab_shows_the_definition_or_why_there_is_none() {
        let held = TopicTab {
            page: TopicPage::Schema,
            schema: Schema::Held(avro_schema()),
            ..page(Vec::new())
        };
        let drawn = painted(&held);
        for wanted in ["type", "AVRO", "version", "3"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not on the Schema tab: {drawn:?}"
            );
        }
        assert!(
            drawn.iter().any(|text| text.contains("\"name\": \"kind\"")),
            "the definition is drawn on lines: {drawn:?}"
        );

        for (state, wanted) in [
            (Schema::Waiting, READING_SCHEMA),
            (Schema::Absent, NO_SCHEMA),
        ] {
            let tab = TopicTab {
                page: TopicPage::Schema,
                schema: state,
                ..page(Vec::new())
            };
            let drawn = painted(&tab);
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted} is not what the Schema tab says: {drawn:?}"
            );
        }

        let failed = TopicTab {
            page: TopicPage::Schema,
            schema: Schema::Failed("401: the broker refused this service account".to_owned()),
            ..page(Vec::new())
        };
        assert!(
            painted(&failed)
                .iter()
                .any(|text| text == "401: the broker refused this service account"),
            "a read that failed says why"
        );
    }

    // A grep that stays while a running read streams in more messages still finds the new ones: a
    // filter kept between frames without noticing the list grew shows a page that stopped growing.
    #[test]
    fn a_grep_finds_the_messages_a_running_read_streams_in() {
        let ctx = egui::Context::default();
        let mut tab = messages_page(vec![held("247:4", 1_700_000_001_000, "agreement-42")]);
        tab.grep = "agreement".to_owned();
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has("key-4"),
            "the first message is listed: {:?}",
            drawn.texts()
        );

        tab.messages
            .push(held("247:3", 1_700_000_000_000, "agreement-7"));
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has("key-3"),
            "the message that arrived under the grep is listed too: {:?}",
            drawn.texts()
        );
    }

    // A message filed into a window that is already full replaces the one that falls off its end:
    // a grep that only notices how many messages the list holds keeps listing the message that is
    // gone — what every part of a partitioned topic does to a page whose window the first part
    // already filled.
    #[test]
    fn a_grep_follows_the_message_that_replaces_a_full_window() {
        let ctx = egui::Context::default();
        let mut tab = messages_page(vec![held("247:4", 1_700_000_001_000, "agreement-42")]);
        tab.grep = "agreement-42".to_owned();
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has("key-4"),
            "the window holds one: {:?}",
            drawn.texts()
        );

        messages::file(
            &mut tab.messages,
            held("247:5", 1_700_000_002_000, "agreement-7"),
            Ask::Latest(1),
        );
        assert_eq!(tab.messages.len(), 1, "the window is still one message");
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            !drawn.has("key-5"),
            "the message that replaced it does not hold the grep: {:?}",
            drawn.texts()
        );
        assert!(
            drawn.has(&format!("{NO_MATCH} agreement-42")),
            "and the page says its list holds no match: {:?}",
            drawn.texts()
        );
    }

    // The read the page asks for is the read its controls name, with the count on the control: a
    // Latest read that asks for the count of the read before shows a window the user did not ask
    // for, and a `From` field that is no time would walk the topic from a moment nobody typed.
    #[test]
    fn the_page_asks_for_the_read_its_controls_name() {
        let ctx = egui::Context::default();
        let mut tab = messages_page(Vec::new());
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has(NO_MESSAGES),
            "a page that read nothing says so: {:?}",
            drawn.texts()
        );

        let drawn = frame(&ctx, &mut tab, false, click_at(drawn.at(LATEST)));
        assert_eq!(
            drawn.actions,
            [TopicAction::Read(Ask::Latest(DEFAULT_MESSAGES))],
            "{:?}",
            drawn.texts()
        );

        let mut tab = messages_page(Vec::new());
        tab.count = 3;
        let at_earliest = frame(&ctx, &mut tab, false, Vec::new()).at(EARLIEST);
        let drawn = frame(&ctx, &mut tab, false, click_at(at_earliest));
        assert_eq!(drawn.actions, [TopicAction::Read(Ask::Earliest(3))]);

        let mut tab = messages_page(Vec::new());
        tab.count = 3;
        tab.from = "2026-11-17 07:24:58".to_owned();
        let at = time_ms(&tab.from).expect("a time");
        let at_from = frame(&ctx, &mut tab, false, Vec::new()).at(FROM);
        let drawn = frame(&ctx, &mut tab, false, click_at(at_from));
        assert_eq!(
            drawn.actions,
            [TopicAction::Read(Ask::From { at, count: 3 })]
        );

        let mut tab = messages_page(Vec::new());
        tab.from = "yesterday".to_owned();
        let at_from = frame(&ctx, &mut tab, false, Vec::new()).at(FROM);
        let drawn = frame(&ctx, &mut tab, false, click_at(at_from));
        assert!(
            drawn.actions.is_empty(),
            "no time asks the broker for nothing"
        );
        assert!(
            drawn.has("yesterday is no time"),
            "and says so: {:?}",
            drawn.texts()
        );
    }

    // Stop is only there while a read is on its way: a Stop drawn over a list that is already there
    // asks nothing, and a read the user cannot stop walks a topic for minutes after they gave up.
    #[test]
    fn stop_is_offered_while_a_read_is_on_its_way() {
        let ctx = egui::Context::default();
        let mut tab = messages_page(vec![held("247:4", 1_700_000_000_000, "agreement-42")]);
        let idle = frame(&ctx, &mut tab, false, Vec::new());
        assert!(!idle.has(icons::STOP), "nothing runs: {:?}", idle.texts());

        let running = frame(&ctx, &mut tab, true, Vec::new());
        assert!(running.has(icons::STOP), "a read is on its way");
        let stopped = frame(&ctx, &mut tab, true, click_at(running.at(icons::STOP)));
        assert_eq!(stopped.actions, [TopicAction::Stop]);
    }

    // A payload the walk cut short has to say how much of it the broker holds: a pane that shows a
    // mebibyte of a three-mebibyte message as if it were the whole thing is a message read wrong.
    #[test]
    fn a_payload_cut_short_says_how_much_the_broker_holds() {
        let ctx = egui::Context::default();
        let mut big = held("247:4", 1_700_000_000_000, "agreement-42");
        big.size = 3 << 20;
        big.payload = vec![b'x'; 1 << 20];
        let mut tab = messages_page(vec![big]);
        let drawn = frame(&ctx, &mut tab, false, Vec::new());
        assert!(
            drawn.has("payload cut at 1,0 MB of 3,0 MB"),
            "{:?}",
            drawn.texts()
        );
    }

    // The time the page sends has to be the moment the user typed in the zone the app runs in, and a
    // message's row has to say that same moment: read as UTC the walk starts an hour off and every
    // row is dated an hour wrong, and a time the page cannot place is no time at all.
    #[test]
    fn a_moment_is_the_same_moment_in_the_field_and_in_the_row() {
        let at = time_ms("2026-11-17 07:24:58").expect("a time");
        assert_eq!(publish_text(at), "2026-11-17 07:24:58");
        assert_eq!(time_ms("2026-11-17 07:24"), time_ms("2026-11-17 07:24:00"));
        assert_eq!(time_ms("yesterday"), None);
        assert_eq!(time_ms(""), None);
        assert_eq!(publish_text(i64::MAX), NOT_SHOWN);
    }
}
