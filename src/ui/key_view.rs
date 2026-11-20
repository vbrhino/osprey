//! The body of a Redis key tab: what the value of one type shows.

use std::fmt::Write as _;

use egui::{Color32, Rect, RichText, Stroke, Ui};

use crate::kv::protocol::StreamGroup;
use crate::model::result::ResultSet;
use crate::ui::grid::Selection;
use crate::ui::icons;
use crate::ui::tabs::GroupReaders;
use crate::ui::theme;
use crate::ui::value_view;

/// What the box above the members of a set hints while it is empty.
pub const NARROW: &str = "narrow the members";

/// The column a string value is read into.
const VALUE: &str = "value";
/// The column of a member of a sorted set.
const MEMBER: &str = "member";
/// The column of a member's score.
const SCORE: &str = "score";
/// The column of an element's place in a list.
const INDEX: &str = "index";
/// The column of a member's place in the ranking.
const RANK: &str = "#";
/// The column of a stream entry's id.
const ID: &str = "id";

/// The label above the consumer groups of a stream.
const GROUPS: &str = "groups";
/// What the pill of a group says it holds that no reader has acknowledged.
const PENDING: &str = "pending";
/// What the pill of a group says about the readers it has.
const CONSUMERS: &str = "consumers";
/// What the column of one consumer of a group is named.
const CONSUMER: &str = "consumer";
/// What the pill of a group offers when the pointer rests on it.
const WHO: &str = "who reads this group";
/// What the pill of a group says about the entries no reader has taken yet.
const LAG: &str = "lag";
/// What the value pane says while the readers of a group are on their way.
const READING: &str = "reading…";
/// The colour of a group holding entries no reader has acknowledged: readers that fell behind.
pub const WARNING: Color32 = Color32::from_rgb(0xe3, 0xb3, 0x41);

/// Width of the column holding a member's place in the ranking.
const RANK_WIDTH: f32 = 44.0;
/// Width of the column holding a member, before it takes what the body leaves.
const MEMBER_WIDTH: f32 = 200.0;
/// Width of the bar that sets a score against the highest score the page holds; the highest score
/// of the page fills it whole.
pub const BAR_WIDTH: f32 = 90.0;
/// Width of the box that narrows the members of a set.
const FILTER_WIDTH: f32 = 220.0;

/// What the button in the body of a string key puts its value on the clipboard.
const COPY: &str = "Copy";
/// What the body of a string key says when the server answered no value.
const NO_VALUE: &str = "no value";

/// How the body of a key tab draws the value of a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Body {
    /// The value of a string, whole: the value view fills the body, no grid around it.
    Value,
    /// The members of a sorted set: their place in the ranking, their score, and a bar of it.
    Ranking,
    /// The rows of the read as they came: fields, elements, members, stream entries.
    #[default]
    Grid,
}

/// The body a key of `kind` draws from `set`: a type the app has no body of its own, and a read
/// that did not come in the shape a body draws, draw the grid.
pub fn body(kind: &str, set: &ResultSet) -> Body {
    match kind.to_ascii_lowercase().as_str() {
        "string" if column(set, VALUE).is_some() => Body::Value,
        "zset" if column(set, SCORE).is_some() => Body::Ranking,
        _ => Body::Grid,
    }
}

/// The column of the read whose text is a place in the collection rather than the thing that sits
/// there: a list counts its elements from 0, and the id of a stream entry names the entry rather
/// than what it carries; both are drawn weak, as the row numbers beside the grid are.
pub fn weak_column(set: &ResultSet) -> Option<usize> {
    set.columns().iter().position(|column| {
        column.name.eq_ignore_ascii_case(INDEX) || column.name.eq_ignore_ascii_case(ID)
    })
}

/// The consumer groups of a stream, under its timeline: one pill each for what it holds
/// unacknowledged, how many readers it has and, from Redis 7 on, how many entries no reader has
/// taken yet. A group holding entries nobody acknowledged is a warning pill, because that is a
/// reader that stopped. Returns the index of the group whose pill was clicked.
pub fn show_groups(ui: &mut Ui, groups: &[StreamGroup], picked: Option<&str>) -> Option<usize> {
    let edge = ui.visuals().widgets.noninteractive.bg_stroke.color;
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.weak(GROUPS);
        for (index, group) in groups.iter().enumerate() {
            let text = group_text(group);
            let color = if group.pending > 0 { WARNING } else { edge };
            let pill = if picked == Some(group.name.as_str()) {
                theme::pill_selected(ui, &text, color)
            } else {
                theme::pill(ui, &text, color)
            };
            let area = pill.rect;
            pill.on_hover_text(WHO);
            let hit = theme::clickable(ui.interact(
                area,
                ui.scope_id().with(("stream-group", index)),
                egui::Sense::click(),
            ));
            if hit.clicked() {
                clicked = Some(index);
            }
        }
    });
    clicked
}

/// What the pill of a group says: its name, what it holds unacknowledged, how many readers it has
/// and, when the server says it, how many entries are still unread.
fn group_text(group: &StreamGroup) -> String {
    let mut text = format!(
        "{} · {} {PENDING} · {} {CONSUMERS}",
        group.name, group.pending, group.consumers
    );
    if let Some(lag) = group.lag {
        let _ = write!(text, " · {lag} {LAG}");
    }
    text
}

/// The readers of the consumer group the value pane shows: who they are, what each of them holds
/// unacknowledged, and how long it is since each last read.
pub fn show_readers(ui: &mut Ui, readers: &GroupReaders) {
    ui.label(RichText::new(readers.group()).strong());
    let consumers = match readers {
        GroupReaders::Loading { .. } => {
            ui.weak(READING);
            return;
        }
        GroupReaders::Failed { message, .. } => {
            ui.colored_label(WARNING, message);
            return;
        }
        GroupReaders::Ready { consumers, .. } => consumers,
    };
    let row_height = ui.text_style_height(&egui::TextStyle::Body);
    let header_height = row_height + 2.0 * ui.spacing().button_padding.y;
    egui_extras::TableBuilder::new(ui)
        .id_salt("readers")
        .striped(true)
        .column(egui_extras::Column::remainder())
        .column(egui_extras::Column::auto())
        .column(egui_extras::Column::auto())
        .header(header_height, |mut header| {
            for name in [CONSUMER, PENDING, "idle"] {
                header.col(|ui| {
                    ui.strong(name);
                });
            }
        })
        .body(|body| {
            body.rows(row_height, consumers.len(), |mut row| {
                let consumer = &consumers[row.index()];
                row.col(|ui| {
                    ui.label(&consumer.name);
                });
                row.col(|ui| {
                    ui.label(consumer.pending.to_string());
                });
                row.col(|ui| {
                    ui.weak(idle_text(consumer.idle_ms));
                });
            });
        });
}

/// How long a consumer has been idle, in the shortest form that still says when: `47s`, `4m 12s`,
/// `2h 04m`, `3d 04h`.
fn idle_text(ms: u64) -> String {
    let seconds = ms / 1_000;
    if seconds < 60 {
        return format!("{seconds}s");
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return format!("{minutes}m {:02}s", seconds % 60);
    }
    let hours = minutes / 60;
    if hours < 24 {
        return format!("{hours}h {:02}m", minutes % 60);
    }
    format!("{}d {:02}h", hours / 24, hours % 24)
}

/// The box that narrows the members of a set where they are: says whether the frame applied what
/// was typed, which is the frame its Enter lands on.
pub fn show_filter(ui: &mut Ui, narrowing: &mut String) -> bool {
    let box_response = ui.add(
        egui::TextEdit::singleline(narrowing)
            .hint_text(NARROW)
            .desired_width(FILTER_WIDTH),
    );
    box_response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The value of a string key: what it is, how large it is, and the whole of it; `slot` salts the
/// value that is read once and drawn again every frame after.
pub fn show_value(ui: &mut Ui, set: &ResultSet, slot: usize) {
    let text = column(set, VALUE).and_then(|column| set.cell(0, column));
    let value = text.map(|text| value_view::cached(ui, (slot, 0, 0), text.as_bytes()));
    ui.horizontal(|ui| match (&text, &value) {
        (Some(text), Some(value)) => {
            ui.label(RichText::new(value.label()).strong());
            if ui.button(format!("{} {COPY}", icons::COPY)).clicked() {
                ui.ctx().copy_text((*text).to_owned());
            }
        }
        _ => {
            ui.weak(NO_VALUE);
        }
    });
    if let Some(value) = &value {
        value_view::show(ui, value);
    }
}

/// The members of a sorted set: the place each has in the ranking, the member, its score, and a
/// bar of that score against the highest one the page holds; returns the cell the body holds
/// picked, so the value pane beside it reads the same member.
pub fn show_ranking(
    ui: &mut Ui,
    set: &ResultSet,
    order: Option<&[u32]>,
    selected: Option<Selection>,
) -> Option<Selection> {
    let (Some(member), Some(score)) = (column(set, MEMBER), column(set, SCORE)) else {
        return selected;
    };
    let row_height = ui.text_style_height(&egui::TextStyle::Body);
    // a header button pads its text above and below: a row of one text line would clip it.
    let header_height = row_height + 2.0 * ui.spacing().button_padding.y;
    let highest = highest_score(set, score);
    let rows = order.map_or(set.row_count(), |order| order.len().min(set.row_count()));
    let mut picked = selected.filter(|cell| cell.row < rows);
    ui.style_mut().interaction.selectable_labels = false;
    egui_extras::TableBuilder::new(ui)
        .id_salt("ranking")
        .striped(true)
        .sense(egui::Sense::click())
        .column(egui_extras::Column::exact(RANK_WIDTH))
        .column(egui_extras::Column::remainder().at_least(MEMBER_WIDTH))
        .column(egui_extras::Column::auto())
        .column(egui_extras::Column::exact(BAR_WIDTH))
        .header(header_height, |mut header| {
            header.col(|ui| {
                ui.weak(RANK);
            });
            header.col(|ui| {
                ui.strong(MEMBER);
            });
            header.col(|ui| {
                ui.strong(SCORE);
            });
            header.col(|_| {});
        })
        .body(|body| {
            body.rows(row_height, rows, |mut row| {
                let display = row.index();
                let source = order.map_or(display, |order| order[display] as usize);
                row.set_selected(picked.is_some_and(|cell| cell.row == display));
                row.col(|ui| {
                    ui.weak((source + 1).to_string());
                });
                let (_, response) = row.col(|ui| member_cell(ui, set.cell(source, member)));
                if response.clicked() {
                    picked = Some(Selection {
                        row: display,
                        col: member,
                    });
                }
                let (_, response) = row.col(|ui| score_cell(ui, set.cell(source, score)));
                if response.clicked() {
                    picked = Some(Selection {
                        row: display,
                        col: score,
                    });
                }
                row.col(|ui| score_bar(ui, set.cell(source, score), highest));
            });
        });
    picked
}

/// A member of the ranking, in the colour a value is drawn in.
fn member_cell(ui: &mut Ui, text: Option<&str>) {
    match text {
        Some(text) => {
            ui.label(RichText::new(text).color(ui.visuals().strong_text_color()));
        }
        None => {
            ui.weak("");
        }
    }
}

/// The score of a member, in the colour a number is drawn in.
fn score_cell(ui: &mut Ui, text: Option<&str>) {
    match text {
        Some(text) => {
            ui.label(RichText::new(text).color(theme::tone_color(theme::Tone::Number)));
        }
        None => {
            ui.weak("");
        }
    }
}

/// The bar of a ranking row: filled to the share its score takes of the highest score the page
/// holds, so a ranking reads as distances before its numbers are read.
fn score_bar(ui: &mut Ui, score: Option<&str>, highest: f64) {
    let height = ui.text_style_height(&egui::TextStyle::Body);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(BAR_WIDTH, height), egui::Sense::hover());
    let edge = ui.visuals().widgets.noninteractive.bg_stroke.color;
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let Some(share) = share(score, highest) else {
        return;
    };
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min, egui::vec2(rect.width() * share, rect.height())),
        0.0,
        theme::tone_color(theme::Tone::Number),
    );
}

/// How much of the bar `score` fills against the highest score of the page: the whole of it for
/// that highest score, half of it for half of that score. A score that is no number, and one that
/// stands at or below nothing, fill nothing.
pub fn share(score: Option<&str>, highest: f64) -> Option<f32> {
    let score = score?.parse::<f64>().ok()?;
    if score <= 0.0 || highest <= 0.0 {
        return None;
    }
    Some(((score / highest) as f32).clamp(0.0, 1.0))
}

/// The highest score `set` holds in `column`: what every bar of the page is measured against, so
/// the largest member of the page fills its bar.
fn highest_score(set: &ResultSet, column: usize) -> f64 {
    (0..set.row_count())
        .filter_map(|row| set.cell(row, column)?.parse::<f64>().ok())
        .fold(0.0_f64, f64::max)
}

/// The column of `set` named `name`; None when it holds none.
fn column(set: &ResultSet, name: &str) -> Option<usize> {
    set.columns()
        .iter()
        .position(|held| held.name.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kv::protocol::StreamConsumer;
    use crate::model::result::ColumnMeta;

    /// A set of `member`/`score` columns holding `rows`, in ranking order.
    fn ranking(rows: &[(&str, &str)]) -> ResultSet {
        let mut set = ResultSet::new(
            [(MEMBER, ""), (SCORE, "float")]
                .map(|(name, type_name)| ColumnMeta {
                    name: name.to_owned(),
                    type_name: type_name.to_owned(),
                })
                .to_vec(),
        );
        for (member, score) in rows {
            for text in [*member, *score] {
                set.push_cell(|out| {
                    out.push_str(text);
                    true
                })
                .unwrap();
            }
        }
        set
    }

    /// A set of one `value` column holding `value`; None is a NULL cell.
    fn string(value: Option<&str>) -> ResultSet {
        let mut set = ResultSet::new(vec![ColumnMeta {
            name: VALUE.to_owned(),
            type_name: String::new(),
        }]);
        set.push_cell(|out| {
            if let Some(value) = value {
                out.push_str(value);
            }
            value.is_some()
        })
        .unwrap();
        set
    }

    /// A set of `columns` and no rows: only the names a read came with matter here.
    fn read<const N: usize>(columns: [(&str, &str); N]) -> ResultSet {
        ResultSet::new(
            columns
                .map(|(name, type_name)| ColumnMeta {
                    name: name.to_owned(),
                    type_name: type_name.to_owned(),
                })
                .to_vec(),
        )
    }

    /// The text a frame of the ranking of `set` painted.
    fn painted(set: &ResultSet, order: Option<&[u32]>) -> Vec<String> {
        text_of(&shapes(set, order))
    }

    /// The shapes a frame of the ranking of `set` painted.
    fn shapes(set: &ResultSet, order: Option<&[u32]>) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            show_ranking(ui, set, order, None);
        });
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        shapes
    }

    /// The text painted in `shapes`.
    fn text_of(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// The widths of the score bars a frame painted, in the order it painted them.
    fn bars(set: &ResultSet) -> Vec<f32> {
        let fill = theme::tone_color(theme::Tone::Number);
        shapes(set, None)
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect.width()),
                _ => None,
            })
            .collect()
    }

    // The body follows the type of the key: a string is one value with no grid around it, a sorted
    // set is a ranking, and every other type — and a read that did not come in the shape a body
    // draws — is the grid of its rows.
    #[test]
    fn each_type_draws_its_own_body_and_an_unshaped_read_draws_the_grid() {
        assert_eq!(body("string", &string(Some("on"))), Body::Value);
        assert_eq!(
            body("STRING", &string(Some("on"))),
            Body::Value,
            "the type arrives as the server wrote it"
        );
        assert_eq!(
            body("zset", &ranking(&[("Klant 12", "980")])),
            Body::Ranking
        );
        assert_eq!(body("zset", &string(Some("on"))), Body::Grid);
        for kind in ["hash", "list", "set", "stream", ""] {
            assert_eq!(body(kind, &string(Some("on"))), Body::Grid, "{kind}");
        }
        assert_eq!(
            body("string", &ranking(&[("m", "1")])),
            Body::Grid,
            "a string read without a value column has no value to fill the body"
        );
    }

    // The index of a list names the place an element has, and the id of a stream entry names the
    // entry rather than what it carries: both are drawn weak, as the row numbers beside the grid
    // are. The field of a hash and the member of a zset are values, so nothing in their read is.
    #[test]
    fn a_key_read_names_the_columns_that_are_places_not_values() {
        assert_eq!(
            weak_column(&read([("index", "int"), ("value", "")])),
            Some(0)
        );
        assert_eq!(
            weak_column(&read([("time", ""), ("id", ""), ("type", "")])),
            Some(1),
            "the id of a stream entry is a place in the stream"
        );
        assert_eq!(weak_column(&read([("field", ""), ("value", "")])), None);
        assert_eq!(
            weak_column(&read([("member", ""), ("score", "float")])),
            None
        );
    }

    // The bar of a score is its share of the highest score on the page: one measured against the
    // row itself fills every bar, and one measured against the first row overflows for a page
    // whose highest score is lower down.
    #[test]
    fn the_score_bar_is_the_share_of_the_highest_score_on_the_page() {
        let set = ranking(&[
            ("Klant 12", "980"),
            ("Klant 7", "870"),
            ("Klant 48", "512"),
            ("Klant 2", "0"),
            ("Klant 33", "not-a-score"),
        ]);
        let painted = bars(&set);
        assert_eq!(painted.len(), 3, "a score of nothing fills nothing");
        assert_eq!(painted[0], BAR_WIDTH, "the highest score fills the bar");
        let half = (512.0 / 980.0) as f32 * BAR_WIDTH;
        assert!(
            (painted[2] - half).abs() < 1.0,
            "512 of 980 fills half the bar: {painted:?}"
        );
        assert_eq!(share(Some("-5"), 980.0), None, "a score below nothing");
        assert_eq!(
            share(Some("5"), 0.0),
            None,
            "a page with no score to measure by"
        );
        assert_eq!(share(None, 980.0), None, "a member without a score");
    }

    // The place a member holds is its place in the ranking, not its place on screen: a filter that
    // drops the rows above it would otherwise renumber it, and a second page that numbered from 1
    // again would show the same rank twice.
    #[test]
    fn a_member_keeps_its_place_in_the_ranking_when_rows_are_hidden() {
        let set = ranking(&[("first", "30"), ("second", "20"), ("third", "10")]);
        let drawn = painted(&set, None);
        for wanted in ["1", "2", "3", "first", "second", "third", "member", "score"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted}: {drawn:?}"
            );
        }

        // only the last two rows are drawn, in the order the filter kept them
        let drawn = painted(&set, Some(&[2, 1]));
        assert!(
            drawn.iter().any(|text| text == "3") && drawn.iter().any(|text| text == "2"),
            "the hidden rows take no ranks with them: {drawn:?}"
        );
        assert!(
            !drawn.iter().any(|text| text == "1"),
            "the first row of the ranking is not on screen: {drawn:?}"
        );
    }

    // A string is a value, not a table: a grid around it puts a `value` header over a single word
    // and a body that shows nothing of it.
    #[test]
    fn the_body_of_a_string_is_its_value_and_no_grid_header() {
        let ctx = egui::Context::default();
        let set = string(Some("on"));
        let output = ctx.run_ui(egui::RawInput::default(), |ui| show_value(ui, &set, 0));
        let drawn: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        assert!(
            drawn.iter().any(|text| text == "on"),
            "the value is the body: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|text| text == "text · 2 B"),
            "the body says what the value is: {drawn:?}"
        );
        assert!(
            !drawn.iter().any(|text| text == VALUE),
            "no grid header stands over a string: {drawn:?}"
        );
    }

    // A string the server answered with nothing still has a body: a blank body reads as a value
    // the app failed to read.
    #[test]
    fn a_string_without_a_value_says_so() {
        let ctx = egui::Context::default();
        let set = string(None);
        let output = ctx.run_ui(egui::RawInput::default(), |ui| show_value(ui, &set, 0));
        let drawn: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        assert!(
            drawn.iter().any(|text| text == NO_VALUE),
            "a nil value is said: {drawn:?}"
        );
    }

    // The members of a set are narrowed where they are, and only when the user says so: a read per
    // letter scans the key once per keystroke, and a box that never applies leaves the typed glob
    // doing nothing.
    #[test]
    fn the_member_box_narrows_on_enter_only() {
        let ctx = egui::Context::default();
        let mut narrowing = String::new();
        let (painted, applied) = draw(&ctx, &mut narrowing, Vec::new());
        assert!(!applied, "an untouched box asks for nothing");

        let box_at = painted
            .iter()
            .find(|(text, _)| text == NARROW)
            .map(|(_, rect)| rect.center())
            .expect("the box hints what it narrows");
        draw(&ctx, &mut narrowing, click_at(box_at));

        let typing = typed("sess-b*");
        let (_, applied) = draw(&ctx, &mut narrowing, typing);
        assert!(!applied, "a letter typed is not a narrowing yet");

        let (_, applied) = draw(&ctx, &mut narrowing, vec![press(egui::Key::Enter)]);
        assert!(applied, "Enter narrows the members to what the box holds");
        assert_eq!(narrowing, "sess-b*", "the box keeps what was typed");
    }

    /// Draws one frame of the box holding `filter` over `events`; returns the text and rectangles it
    /// painted and the glob the frame applied.
    fn draw(
        ctx: &egui::Context,
        narrowing: &mut String,
        events: Vec<egui::Event>,
    ) -> (Vec<(String, egui::Rect)>, bool) {
        let mut applied = false;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 200.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| applied = show_filter(ui, narrowing),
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
        (painted, applied)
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

    /// A key press.
    fn press(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Types `text` one character at a time, the way a keyboard does.
    fn typed(text: &str) -> Vec<egui::Event> {
        text.chars()
            .map(|letter| egui::Event::Text(letter.to_string()))
            .collect()
    }

    /// One frame of the groups row of `groups`: the shapes it painted and the group whose pill was
    /// clicked.
    fn groups_frame(
        ctx: &egui::Context,
        groups: &[StreamGroup],
        picked: Option<&str>,
        events: Vec<egui::Event>,
    ) -> (Vec<egui::epaint::ClippedShape>, Option<usize>) {
        let mut clicked = None;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 200.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| clicked = show_groups(ui, groups, picked),
        );
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        (shapes, clicked)
    }

    /// The text and the place of every label in `shapes`.
    fn labeled(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Rect)> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    clipped.shape.visual_bounding_rect(),
                )),
                _ => None,
            })
            .collect()
    }

    /// The rectangles edged in `color`.
    fn edged(shapes: &[egui::epaint::ClippedShape], color: egui::Color32) -> Vec<egui::Rect> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.stroke.color == color => Some(rect.rect),
                _ => None,
            })
            .collect()
    }

    /// The text one frame of the readers pane painted.
    fn readers_text(readers: &GroupReaders) -> Vec<String> {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| show_readers(ui, readers));
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        text_of(&shapes)
    }

    // A group whose readers fell behind has to stand out in the row under the timeline, and that row
    // is where the user clicks to see who reads it: every pill in one colour hides the group that
    // stopped, and a pill without its pending count leaves the backlog uncounted.
    #[test]
    fn a_stream_shows_its_groups_and_asks_for_the_readers_of_the_one_clicked() {
        let groups = [
            StreamGroup {
                name: "billing".to_owned(),
                pending: 1,
                consumers: 2,
                lag: Some(1),
            },
            StreamGroup {
                name: "shipping".to_owned(),
                pending: 0,
                consumers: 1,
                lag: None,
            },
        ];
        let ctx = egui::Context::default();
        let (shapes, clicked) = groups_frame(&ctx, &groups, None, Vec::new());
        assert_eq!(clicked, None, "an untouched row asks for nothing");
        let shown: Vec<String> = labeled(&shapes)
            .iter()
            .map(|(text, _)| text.to_owned())
            .collect();
        for wanted in [
            "billing · 1 pending · 2 consumers · 1 lag",
            "shipping · 0 pending · 1 consumers",
        ] {
            assert!(
                shown.iter().any(|text| text == wanted),
                "{wanted}: {shown:?}"
            );
        }
        assert_eq!(
            edged(&shapes, WARNING).len(),
            1,
            "only the group holding entries nobody acknowledged is a warning pill"
        );

        let at = labeled(&shapes)
            .iter()
            .find(|(text, _)| text.starts_with("billing"))
            .map(|(_, rect)| rect.center())
            .expect("the pill of the group that fell behind");
        let (_, clicked) = groups_frame(&ctx, &groups, None, click_at(at));
        assert_eq!(clicked, Some(0), "the pill of billing asks for its readers");
    }

    // The pane beside the timeline answers who reads the group that was clicked: while its answer is
    // on its way, or when the server refused it, a pane that shows nothing reads as a pill that did
    // nothing.
    #[test]
    fn the_value_pane_says_who_reads_the_group_that_was_clicked() {
        let ready = GroupReaders::Ready {
            group: "billing".to_owned(),
            consumers: vec![StreamConsumer {
                name: "worker-1".to_owned(),
                pending: 1,
                idle_ms: 92_400,
            }],
        };
        let drawn = readers_text(&ready);
        for wanted in ["billing", "worker-1", "1", "1m 32s", "idle"] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "{wanted}: {drawn:?}"
            );
        }

        let drawn = readers_text(&GroupReaders::Loading {
            group: "billing".to_owned(),
            request_id: 3,
        });
        assert!(
            drawn.iter().any(|text| text == READING),
            "the read is said to be on its way: {drawn:?}"
        );

        let drawn = readers_text(&GroupReaders::Failed {
            group: "billing".to_owned(),
            message: "NOGROUP No such group 'billing'".to_owned(),
        });
        assert!(
            drawn
                .iter()
                .any(|text| text == "NOGROUP No such group 'billing'"),
            "the server's own words are shown: {drawn:?}"
        );
    }
}
