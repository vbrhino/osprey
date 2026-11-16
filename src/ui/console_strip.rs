//! The one line a generated tab spends on the command it runs.

use crate::ui::icons;
use crate::ui::text_fit::{elide_middle, text_width};

/// What the strip's button is called: in the accessibility tree, on hover, and as the word drawn at
/// its right end.
pub const CONSOLE: &str = "console";

/// Air between the edge of the strip and what it holds.
const MARGIN: f32 = 8.0;

/// Air between the glyph, the command and the word at the right end.
const GAP: f32 = 10.0;

/// Air above and below the line the strip draws.
const VERTICAL_MARGIN: f32 = 6.0;

/// Draws the console of a generated tab as one line: the terminal glyph, the first line of
/// `command` middle-elided to the room left of `console`, and `console` at the right end, all of it
/// one button named [`CONSOLE`]; says whether that button was clicked.
pub fn show_strip(ui: &mut egui::Ui, command: &str, font: &egui::FontId) -> bool {
    let row = ui.fonts_mut(|fonts| fonts.row_height(font));
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row + 2.0 * VERTICAL_MARGIN),
        egui::Sense::click(),
    );
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(CONSOLE);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), CONSOLE));

    let visuals = ui.style().interact(&response);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }

    let center = rect.center().y;
    let left = rect.min.x + MARGIN;
    let glyph_width = text_width(ui, font, icons::TERMINAL);
    ui.painter().text(
        egui::pos2(left + glyph_width / 2.0, center),
        egui::Align2::CENTER_CENTER,
        icons::TERMINAL,
        font.clone(),
        visuals.fg_stroke.color,
    );

    let tail_width = text_width(ui, font, CONSOLE);
    let text_left = left + glyph_width + GAP;
    let room = (rect.max.x - MARGIN - tail_width - GAP - text_left).max(0.0);
    let line = command.lines().next().unwrap_or_default();
    let shown = elide_middle(line, room, |text| text_width(ui, font, text));
    ui.painter().text(
        egui::pos2(text_left, center),
        egui::Align2::LEFT_CENTER,
        shown.as_ref(),
        font.clone(),
        visuals.fg_stroke.color,
    );
    ui.painter().text(
        egui::pos2(rect.max.x - MARGIN, center),
        egui::Align2::RIGHT_CENTER,
        CONSOLE,
        font.clone(),
        ui.visuals().weak_text_color(),
    );
    // The command is what the strip stands for: named beside the button, so a screen reader reads
    // it and a test can look for it, without taking the click the strip answers to.
    ui.interact(
        egui::Rect::from_min_max(
            egui::pos2(text_left, rect.min.y),
            egui::pos2(text_left + text_width(ui, font, shown.as_ref()), rect.max.y),
        ),
        ui.scope_id().with("command"),
        egui::Sense::hover(),
    )
    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, shown.as_ref().to_owned()));

    response.clicked()
}
