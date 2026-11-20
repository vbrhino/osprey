//! The server health pill and the list it opens.

use egui::{Color32, Popup, Response, Sense, Ui, WidgetInfo};

use crate::engine::health::{Health, Level};
use crate::ui::theme;

fn color(level: Level) -> Color32 {
    match level {
        Level::Ok => Color32::from_rgb(0x3f, 0xb9, 0x50),
        Level::Warn => Color32::from_rgb(0xe3, 0xb3, 0x41),
        Level::Bad => Color32::from_rgb(0xf8, 0x51, 0x49),
        Level::Unknown => Color32::from_rgb(0x8a, 0x8f, 0x98),
    }
}

fn name(level: Level) -> &'static str {
    match level {
        Level::Ok => "ok",
        Level::Warn => "warn",
        Level::Bad => "bad",
        Level::Unknown => "unknown",
    }
}

/// The pill with the worst level of `health` (a grey `?` when None); a click lists every item.
pub fn show_health(ui: &mut Ui, health: Option<&Health>) -> Response {
    let (text, level, label) = match health {
        None => (
            "?".to_owned(),
            Level::Unknown,
            "Server health unknown".to_owned(),
        ),
        Some(health) => {
            let level = health.worst();
            (
                health.headline.clone(),
                level,
                format!("Server health {}: {}", name(level), health.headline),
            )
        }
    };
    let pill = ui
        .scope(|ui| {
            let body = egui::TextStyle::Body.resolve(ui.style());
            ui.style_mut()
                .text_styles
                .insert(egui::TextStyle::Small, body);
            theme::pill(ui, &text, color(level))
        })
        .inner;
    let response = theme::clickable(pill.interact(Sense::click()));
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    if let Some(health) = health {
        Popup::menu(&response).show(|ui| {
            for item in &health.items {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 4.0, color(item.level));
                    ui.label(&item.label);
                    ui.label(&item.value);
                });
            }
        });
    }
    response
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::engine::health::HealthItem;

    fn sample() -> Health {
        let item = |label: &str, value: &str, level| HealthItem {
            label: label.to_owned(),
            value: value.to_owned(),
            level,
        };
        Health {
            items: vec![
                item("Uptime", "3 d", Level::Ok),
                item("Log used", "96 %", Level::Bad),
            ],
            headline: "log 96 % used".to_owned(),
        }
    }

    // Without a health the pill must still be there and say so; a missing pill would look the
    // same as a healthy server.
    #[test]
    fn no_health_shows_a_named_unknown_pill() {
        let mut harness = Harness::new_ui(|ui| {
            show_health(ui, None);
        });
        harness.run();
        harness.get_by_label("Server health unknown");
    }

    // The pill carries the worst level in its name and the click opens every item with its
    // value; a popup that listed only the worst item would hide the rest.
    #[test]
    fn click_lists_every_item_under_the_worst_level_name() {
        let health = sample();
        let mut harness = Harness::new_ui(|ui| {
            show_health(ui, Some(&health));
        });
        harness.run();
        harness
            .get_by_label("Server health bad: log 96 % used")
            .click();
        harness.run();
        harness.get_by_label("Uptime");
        harness.get_by_label("3 d");
        harness.get_by_label("Log used");
        harness.get_by_label("96 %");
    }

    // A pill in the small style next to a bar of body-size labels reads as a stray footnote.
    #[test]
    fn pill_text_is_as_large_as_the_body_text() {
        let health = sample();
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                ..Default::default()
            },
            |ui| {
                ui.label("body");
                show_health(ui, Some(&health));
            },
        );
        let height = |wanted: &str| {
            output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == wanted => {
                        Some(text.galley.job.sections[0].format.font_id.size)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{wanted} not drawn"))
        };
        assert_eq!(height("log 96 % used"), height("body"));
        output.drop_without_applying_deltas();
    }
}
