//! The page a Pulsar topic opens as: its figures in a row on top, its subscriptions below them.

use egui::{Color32, Frame, Margin, Rect, RichText, Stroke, Ui};

use crate::engine::health::bytes;
use crate::pulsar::tree::{Subscription, TopicStats};
use crate::ui::icons;
use crate::ui::tabs::TopicTab;
use crate::ui::theme;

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

/// The topic page: its header, its sub-tabs, and the body of the one on screen.
pub fn show(ui: &mut Ui, tab: &mut TopicTab) {
    show_header(ui, &tab.topic, tab.stats.as_ref());
    ui.horizontal(|ui| {
        for (label, page) in PAGES {
            if ui.selectable_label(tab.page == page, label).clicked() {
                tab.page = page;
            }
        }
    });
    ui.separator();
    match tab.page {
        TopicPage::Overview => match tab.stats.as_ref() {
            Some(stats) => show_overview(ui, stats),
            None => {
                ui.spinner();
            }
        },
        TopicPage::Messages => {
            ui.weak("no messages read");
        }
        TopicPage::Schema => {
            ui.weak("no schema read");
        }
    }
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
    use super::*;

    /// The text a page drew, in the order it drew it.
    fn painted(tab: &TopicTab) -> Vec<String> {
        text_of(&shapes(tab))
    }

    /// The shapes a frame of `tab` painted.
    fn shapes(tab: &TopicTab) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        let mut tab = tab.clone();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| show(ui, &mut tab));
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

    /// The widths of the backlog bars a page painted, in the order it painted them.
    fn bars(tab: &TopicTab) -> Vec<f32> {
        let fill = theme::tone_color(theme::Tone::Number);
        shapes(tab)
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
        }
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
}
