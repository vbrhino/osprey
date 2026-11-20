//! The look of the app: the fonts it ships, its dark style, and the pill that colours a profile.

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Button, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Response, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetInfo, vec2,
};

use crate::store::settings::TextSize;

/// Body text, and everything that is not code.
const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
/// The editor, the grid and anything that has to line up.
const JETBRAINS_MONO: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf");
/// The glyphs of [`crate::ui::icons`], in front of both families.
const PHOSPHOR: &[u8] = include_bytes!("../../assets/fonts/Phosphor.ttf");

/// Selection, focus and links.
const ACCENT: Color32 = Color32::from_rgb(0x3d, 0x7e, 0xff);
/// The panels: soft, never black.
const PANEL: Color32 = Color32::from_rgb(0x1e, 0x20, 0x26);
/// Windows and popups: one step above the panel.
const WINDOW: Color32 = Color32::from_rgb(0x24, 0x27, 0x2e);
/// The editor, the grid and text edits: one step below the panel.
const INK: Color32 = Color32::from_rgb(0x16, 0x18, 0x1d);
/// Striped rows: barely above the panel.
const FAINT: Color32 = Color32::from_rgb(0x22, 0x25, 0x2c);
/// Window edges, separators, the tree's indentation lines.
const EDGE: Color32 = Color32::from_rgb(0x3a, 0x3f, 0x4a);
/// Buttons and combo boxes at rest.
const BUTTON: Color32 = Color32::from_rgb(0x2b, 0x2f, 0x38);
/// Buttons and combo boxes under the cursor.
const HOVER: Color32 = Color32::from_rgb(0x36, 0x3b, 0x47);
/// Normal text on the dark surfaces.
const TEXT: Color32 = Color32::from_rgb(0xc9, 0xce, 0xd8);
/// Text on a light pill.
const DARK_TEXT: Color32 = INK;
/// Text on a dark pill.
const LIGHT_TEXT: Color32 = Color32::from_rgb(0xf2, 0xf4, 0xf8);

/// The corner radius of widgets, windows and menus.
const RADIUS: u8 = 6;

/// Body and monospace size of the `Normal` preset: the sizes egui brings for its text styles.
const NORMAL_BODY: f32 = 13.0;
/// Item spacing of the `Normal` and `Big` presets: what [`apply_style`] gives the app.
const NORMAL_SPACING: egui::Vec2 = vec2(8.0, 6.0);
/// Indent of the `Normal` and `Big` presets: what egui gives a nested row.
const NORMAL_INDENT: f32 = 18.0;
/// Body and monospace size of the `Compact` preset.
const COMPACT_BODY: f32 = 12.0;
/// Item spacing of the `Compact` preset: rows pulled closer together.
const COMPACT_SPACING: egui::Vec2 = vec2(6.0, 3.0);
/// Indent of the `Compact` preset: less of a narrow panel eaten by nesting.
const COMPACT_INDENT: f32 = 10.0;
/// Body and monospace size of the `Big` preset.
const BIG_BODY: f32 = 15.0;
/// How much of the pill's colour its fill carries: about a third.
const PILL_ALPHA: u8 = 89;
/// How much of its colour the selected pill carries: filled, so it stands out from the rest.
const PILL_SELECTED_ALPHA: u8 = 200;
/// The accent behind selected text, where the text has to stay readable.
const SELECTION_ALPHA: u8 = 115;
/// How much of the accent a matching bracket carries.
const BRACKET_ALPHA: u8 = 90;
/// Air between a pill's text and its edge.
const PILL_PADDING_X: f32 = 8.0;
const PILL_PADDING_Y: f32 = 3.0;

/// What a run of editor text is, which decides its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// Anything without a colour of its own.
    Plain,
    /// A reserved word, a redis command, an HTTP method, `true`, `false`, `null`.
    Keyword,
    /// A string literal.
    Str,
    /// A numeric literal.
    Number,
    /// A line or block comment.
    Comment,
    /// A `@variable`, or the path of a console request.
    Variable,
    /// A quoted name: `[name]` or `"name"`.
    Ident,
    /// A key of a JSON object.
    Key,
}

/// The colour editor text of `tone` is drawn in.
pub(crate) fn tone_color(tone: Tone) -> Color32 {
    match tone {
        Tone::Plain => TEXT,
        Tone::Keyword => Color32::from_rgb(0x6f, 0xa8, 0xff),
        Tone::Str => Color32::from_rgb(0xa5, 0xd6, 0x8a),
        Tone::Number => Color32::from_rgb(0xe5, 0xb5, 0x6b),
        Tone::Comment => Color32::from_rgb(0x70, 0x78, 0x8a),
        Tone::Variable => Color32::from_rgb(0xd1, 0x9a, 0xe8),
        Tone::Ident => Color32::from_rgb(0x7f, 0xd4, 0xd0),
        Tone::Key => Color32::from_rgb(0x8f, 0xc1, 0xe8),
    }
}

/// The wash behind a bracket and the bracket that closes or opens it.
pub(crate) fn bracket_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), BRACKET_ALPHA)
}

/// The fonts of the app: Phosphor first in both families for the icons, then Inter (proportional)
/// and JetBrains Mono (monospace) for the text.
pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        ("inter", INTER),
        ("jetbrains-mono", JETBRAINS_MONO),
        ("phosphor", PHOSPHOR),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    for (family, body) in [
        (FontFamily::Proportional, "inter"),
        (FontFamily::Monospace, "jetbrains-mono"),
    ] {
        let chain = fonts.families.entry(family).or_default();
        chain.insert(0, body.to_owned());
        chain.insert(0, "phosphor".to_owned());
    }
    fonts
}

/// The look of the app: dark surfaces, 6 px corners, roomier spacing, blue selection.
pub fn apply_style(style: &mut egui::Style) {
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.button_padding = vec2(10.0, 4.0);

    let visuals = &mut style.visuals;
    visuals.dark_mode = true;
    visuals.panel_fill = PANEL;
    visuals.window_fill = WINDOW;
    visuals.window_stroke = Stroke::new(1.0, EDGE);
    visuals.extreme_bg_color = INK;
    visuals.code_bg_color = INK;
    visuals.faint_bg_color = FAINT;
    visuals.hyperlink_color = ACCENT;
    // egui leaves this None, so only a hand tells the user that a button, a selectable label, a
    // menu item or a grid header takes a click.
    visuals.interact_cursor = Some(CursorIcon::PointingHand);
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS);
    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), SELECTION_ALPHA);
    visuals.selection.stroke = Stroke::new(1.0, LIGHT_TEXT);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(RADIUS);
    }
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, EDGE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.weak_bg_fill = BUTTON;
    visuals.widgets.active.weak_bg_fill = BUTTON;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.open.weak_bg_fill = HOVER;
}

/// Fonts and style for `ctx`; calling it twice leaves one copy of each.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, apply_style);
}

/// The text size preset `size` on `style`: body and monospace size, item spacing and indent. Tree
/// row heights derive from the body style and the spacing, so the virtualised lists count the rows
/// this preset makes.
pub fn apply_size(style: &mut egui::Style, size: TextSize) {
    let (body, spacing, indent) = match size {
        TextSize::Compact => (COMPACT_BODY, COMPACT_SPACING, COMPACT_INDENT),
        TextSize::Normal => (NORMAL_BODY, NORMAL_SPACING, NORMAL_INDENT),
        TextSize::Big => (BIG_BODY, NORMAL_SPACING, NORMAL_INDENT),
    };
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(body, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(body, FontFamily::Monospace),
    );
    style.spacing.item_spacing = spacing;
    style.spacing.indent = indent;
}

/// A button showing only `icon`, named `name` for screen readers and tests, with `name` as hover text.
pub fn icon_button(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let response = ui.add(Button::new(icon).small()).on_hover_text(name);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    response
}

/// A label showing only `icon`, named `name` for screen readers and tests, with `name` as hover
/// text; it takes clicks, so a caret can toggle a row.
pub fn icon_label(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let response = clickable(
        ui.add(
            egui::Label::new(icon)
                .selectable(false)
                .sense(Sense::click()),
        )
        .on_hover_text(name),
    );
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), name));
    response
}

/// A label showing only `icon`, named `name` for screen readers and tests, with `name` as hover
/// text; it senses hover only, so it takes no click and asks for no hand.
pub fn glyph(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let response = ui
        .add(egui::Label::new(icon).selectable(false))
        .on_hover_text(name);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), name));
    response
}

/// The hand over `response`: for a widget that takes a click without being a button, which egui
/// would otherwise leave an arrow or an I-beam on. Add it after the widget, so it wins the cursor
/// from a label's text selection.
pub fn clickable(response: Response) -> Response {
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// A rounded label with a fill tinted from `color` and text readable on it.
pub fn pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    pill_filled(ui, text, color, PILL_ALPHA)
}

/// The selected one of a row of pills: the same rounded label, filled stronger.
pub fn pill_selected(ui: &mut Ui, text: &str, color: Color32) -> Response {
    pill_filled(ui, text, color, PILL_SELECTED_ALPHA)
}

/// A rounded label carrying `color` in its fill at `alpha`, with text readable on that fill.
fn pill_filled(ui: &mut Ui, text: &str, color: Color32, alpha: u8) -> Response {
    let text_color = pill_text_color(ui, color, alpha);
    let galley = ui.painter().layout_job(LayoutJob::simple(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        text_color,
        ui.available_width(),
    ));
    let desired = galley.size() + vec2(2.0 * PILL_PADDING_X, 2.0 * PILL_PADDING_Y);
    let (rect, response) = ui.allocate_at_least(desired, Sense::hover());
    let radius = CornerRadius::same((rect.height() / 2.0).round() as u8);
    ui.painter().rect(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
        Stroke::new(1.0, color),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, text_color);
    response.widget_info(|| {
        WidgetInfo::labeled(egui::Role::Label, true, format!("environment {text}"))
    });
    response
}

/// The text colour that survives the fill: light on a dark pill, dark on a light one.
fn pill_text_color(ui: &Ui, color: Color32, alpha: u8) -> Color32 {
    let tint = alpha as f32 / 255.0;
    let over_panel = tint * luminance(color) + (1.0 - tint) * luminance(ui.visuals().panel_fill);
    if over_panel < 0.5 {
        LIGHT_TEXT
    } else {
        DARK_TEXT
    }
}

/// The text colour readable straight on a surface filled with `color`.
pub fn fill_text_color(color: Color32) -> Color32 {
    if luminance(color) < 0.5 {
        LIGHT_TEXT
    } else {
        DARK_TEXT
    }
}

/// How light a colour looks, on the scale the bytes are stored in.
fn luminance(color: Color32) -> f32 {
    let [r, g, b, _] = color.to_normalized_gamma_f32();
    0.299 * r + 0.587 * g + 0.114 * b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::icons;
    use egui::FontId;
    use egui_kittest::kittest::Queryable;

    /// A screen of a fixed size at clock `t`, from a machine that prefers a light theme: the clock
    /// has to move or egui keeps the window it opens faded, and the light preference is what shows
    /// whether the app pinned itself to dark.
    fn screen(t: f64) -> egui::RawInput {
        egui::RawInput {
            time: Some(t),
            system_theme: Some(egui::Theme::Light),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            ..Default::default()
        }
    }

    /// A frame with nothing in it: the first one is what builds the fonts.
    fn empty_frame(ctx: &egui::Context, t: f64) -> egui::FullOutput {
        drop_frame(ctx.run_pass(screen(t), |_ctx| {}))
    }

    /// A frame nobody paints: its font texture would otherwise be dropped unapplied.
    fn drop_frame(mut output: egui::FullOutput) -> egui::FullOutput {
        output.textures_delta.clear();
        output
    }

    /// The shapes of the frame that draws the pill of `text` in `color` on a `panel` of this colour;
    /// `selected` draws the pill of the environment the user works in.
    fn pill_frame(panel: Color32, text: &str, color: Color32, selected: bool) -> egui::FullOutput {
        let ctx = egui::Context::default();
        install(&ctx);
        ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.visuals.panel_fill = panel;
        });
        let mut output = empty_frame(&ctx, 0.0);
        for t in [1.0, 2.0] {
            output = drop_frame(ctx.run_pass(screen(t), |ctx| {
                egui::Window::new("under test").show(ctx, |ui| {
                    if selected {
                        pill_selected(ui, text, color);
                    } else {
                        pill(ui, text, color);
                    }
                });
            }));
        }
        output
    }

    /// The colour the pill's `label` was drawn in.
    fn drawn_text(output: &egui::FullOutput, label: &str) -> Color32 {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if shape.galley.job.text == label => {
                    Some(shape.galley.job.sections[0].format.color)
                }
                _ => None,
            })
            .expect("the pill's text")
    }

    // A codepoint the body fonts happen to carry, or egui's own fallbacks carry, draws a square root
    // or an emoji where the icon belongs: every icon has to sit in Phosphor itself.
    #[test]
    fn every_icon_glyph_is_in_phosphor() {
        let mut definitions = fonts();
        for chain in definitions.families.values_mut() {
            *chain = vec!["phosphor".to_owned()];
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(definitions);
        empty_frame(&ctx, 0.0);
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let font_id = FontId::new(13.0, family.clone());
            for icon in icons::ALL {
                let glyph = icon.chars().next().expect("an icon is one character");
                assert!(
                    ctx.fonts_mut(|fonts| fonts.has_glyph(&font_id, glyph)),
                    "{icon} in {family:?}"
                );
            }
        }
    }

    // Where each character of `text` lands when laid out in `definitions`: enough of the layout to
    // tell which face drew it.
    fn glyph_trace(
        definitions: FontDefinitions,
        family: &FontFamily,
        text: &str,
    ) -> Vec<(char, f32, f32, f32)> {
        let ctx = egui::Context::default();
        ctx.set_fonts(definitions);
        empty_frame(&ctx, 0.0);
        let galley = ctx.fonts_mut(|fonts| {
            fonts.layout_no_wrap(
                text.to_owned(),
                FontId::new(13.0, family.clone()),
                Color32::PLACEHOLDER,
            )
        });
        galley
            .rows
            .iter()
            .flat_map(|row| {
                row.glyphs.iter().map(|glyph| {
                    (
                        glyph.chr,
                        glyph.pos.x,
                        glyph.advance_width,
                        glyph.font_face_height,
                    )
                })
            })
            .collect()
    }

    // Inter fills part of the private-use range with its own glyphs: with a body font in front of
    // Phosphor, those icons draw an Inter letter and the gear draws "ÿ".
    #[test]
    fn each_icon_glyph_is_drawn_from_phosphor() {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts());
        empty_frame(&ctx, 0.0);
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let first_face = ctx.fonts_mut(|fonts| {
                let characters = fonts.characters(&family);
                icons::ALL
                    .iter()
                    .map(|icon| {
                        let glyph = icon.chars().next().expect("an icon is one character");
                        (
                            glyph,
                            characters
                                .get(&glyph)
                                .and_then(|faces| faces.first())
                                .cloned(),
                        )
                    })
                    .collect::<Vec<(char, Option<String>)>>()
            });
            for (glyph, face) in first_face {
                assert_eq!(face.as_deref(), Some("phosphor"), "{glyph:?} in {family:?}");
            }
        }
    }

    // A Phosphor that also maps text characters takes the pen from the body font: "Run" would then
    // be set from Phosphor's ligature glyphs instead of Inter's or JetBrains Mono's.
    #[test]
    fn text_lays_out_in_the_body_font() {
        for (family, body) in [
            (FontFamily::Proportional, "inter"),
            (FontFamily::Monospace, "jetbrains-mono"),
        ] {
            let shipped = glyph_trace(fonts(), &family, "Run");
            let mut body_only = fonts();
            body_only
                .families
                .insert(family.clone(), vec![body.to_owned()]);
            assert_eq!(
                glyph_trace(body_only, &family, "Run"),
                shipped,
                "{family:?}"
            );
        }
    }

    // A style pushed onto the light theme, or the theme left to egui's, leaves the old look on
    // screen; a second install that appends would stack a second copy of every font.
    #[test]
    fn install_paints_the_dark_theme_and_leaves_one_copy_of_each_font() {
        let ctx = egui::Context::default();
        install(&ctx);
        install(&ctx);
        empty_frame(&ctx, 0.0);
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        assert_eq!(
            ctx.global_style().visuals.panel_fill,
            Color32::from_rgb(0x1e, 0x20, 0x26)
        );
        let chain =
            ctx.fonts_mut(|fonts| fonts.definitions().families[&FontFamily::Proportional].clone());
        assert_eq!(
            chain.iter().filter(|name| **name == "inter").count(),
            1,
            "{chain:?}"
        );
    }

    // The card is about the palette: egui's neutral grays, its 3 px spacing or its 4 px corners
    // would leave the old look on screen.
    #[test]
    fn apply_style_paints_the_dark_surfaces() {
        let mut style = egui::Style::default();
        apply_style(&mut style);
        let visuals = &style.visuals;
        assert!(visuals.dark_mode);
        assert_eq!(visuals.panel_fill, Color32::from_rgb(0x1e, 0x20, 0x26));
        assert_eq!(visuals.window_fill, Color32::from_rgb(0x24, 0x27, 0x2e));
        assert_eq!(
            visuals.extreme_bg_color,
            Color32::from_rgb(0x16, 0x18, 0x1d)
        );
        assert_eq!(visuals.window_corner_radius, CornerRadius::same(6));
        assert_eq!(visuals.menu_corner_radius, CornerRadius::same(6));
        for widget in [
            &visuals.widgets.noninteractive,
            &visuals.widgets.inactive,
            &visuals.widgets.hovered,
            &visuals.widgets.active,
            &visuals.widgets.open,
        ] {
            assert_eq!(widget.corner_radius, CornerRadius::same(6));
        }
        assert!(style.spacing.item_spacing.x >= 8.0, "{:?}", style.spacing);
        assert!(style.spacing.item_spacing.y >= 6.0, "{:?}", style.spacing);
        assert_eq!(
            visuals.selection.bg_fill,
            Color32::from_rgba_unmultiplied(0x3d, 0x7e, 0xff, 115)
        );
    }

    // A pill that paints its colour straight, square or with dark text swallows the label it carries.
    #[test]
    fn pill_tints_a_full_round_frame_and_keeps_the_text_light() {
        let red = Color32::from_rgb(210, 0, 0);
        let output = pill_frame(Color32::from_rgb(0x1e, 0x20, 0x26), "prod", red, false);
        let frame = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.stroke.color == red => Some(rect.clone()),
                _ => None,
            })
            .expect("the pill's frame");
        assert_eq!(
            frame.fill,
            Color32::from_rgba_unmultiplied(red.r(), red.g(), red.b(), 89)
        );
        assert_eq!(frame.stroke.width, 1.0);
        assert_eq!(
            frame.corner_radius,
            CornerRadius::same(frame.corner_radius.nw)
        );
        let half = frame.rect.height() / 2.0;
        assert!(
            (half - 1.0..=half + 1.0).contains(&(frame.corner_radius.nw as f32)),
            "{frame:?}"
        );
        let text = drawn_text(&output, "prod");
        assert!(luminance(text) > 0.5, "{text:?}");
    }

    // A light colour on a light panel is a light pill: text that stays light on it is invisible.
    #[test]
    fn pill_text_goes_dark_when_the_pill_reads_light() {
        let yellow = Color32::from_rgb(230, 210, 0);
        let output = pill_frame(Color32::from_rgb(0xf2, 0xf2, 0xf2), "tst", yellow, false);
        let text = drawn_text(&output, "tst");
        assert!(luminance(text) < 0.5, "{text:?}");
    }

    // A selected pill tinted like every other pill names no environment the user works in, and one
    // whose text no longer survives its stronger fill loses the label it carries.
    #[test]
    fn the_selected_pill_is_filled_stronger_and_keeps_its_text_readable() {
        let red = Color32::from_rgb(210, 0, 0);
        let output = pill_frame(Color32::from_rgb(0x1e, 0x20, 0x26), "prod", red, true);
        let frame = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.stroke.color == red => Some(rect.clone()),
                _ => None,
            })
            .expect("the pill's frame");
        assert_eq!(
            frame.fill,
            Color32::from_rgba_unmultiplied(red.r(), red.g(), red.b(), PILL_SELECTED_ALPHA)
        );
        let text = drawn_text(&output, "prod");
        assert!(luminance(text) > 0.5, "{text:?}");
    }

    /// The text `output` draws.
    fn drawn_texts(output: &egui::FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    // A button of a bare glyph is read out as that glyph and has nothing to hover: its name belongs
    // in the accessibility tree and in the tooltip, not on the face it shows.
    #[test]
    fn icon_button_shows_the_glyph_and_carries_its_name() {
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(install)
            .build_ui(|ui| {
                icon_button(ui, icons::GEAR, "Settings");
            });
        harness.run_steps(2);
        let shown = drawn_texts(harness.output());
        assert!(
            shown.iter().any(|text| text == icons::GEAR),
            "the glyph is what the button shows: {shown:?}"
        );
        assert!(
            !shown.iter().any(|text| text == "Settings"),
            "the name is not on the face of the button: {shown:?}"
        );

        harness
            .get_by_role_and_label(egui::Role::Button, "Settings")
            .hover();
        harness.run_steps(4);
        let shown = drawn_texts(harness.output());
        assert!(
            shown.iter().any(|text| text == "Settings"),
            "the name is the hover text: {shown:?}"
        );
    }

    // A glyph label without hover text leaves a sighted user guessing what the lock or plug means,
    // and one without a role-label node is read out as its glyph.
    #[test]
    fn icon_label_is_named_and_says_its_name_on_hover() {
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(install)
            .build_ui(|ui| {
                icon_label(ui, icons::LOCK, "Read only");
            });
        harness.run_steps(2);
        harness
            .get_by_role_and_label(egui::Role::Label, "Read only")
            .hover();
        harness.run_steps(4);
        let shown = drawn_texts(harness.output());
        assert!(
            shown.iter().any(|text| text == "Read only"),
            "the name is the hover text: {shown:?}"
        );
    }

    // A glyph label that senses clicks steals the click from the row it sits in: the lock of a
    // connection row is not a thing to click, and clicking it would toggle nothing.
    #[test]
    fn glyph_is_named_but_takes_no_click() {
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(install)
            .build_ui(|ui| {
                let taken = glyph(ui, icons::LOCK, "Read only").clicked();
                ui.label(format!("clicked {taken}"));
            });
        harness.run_steps(2);
        harness
            .get_by_role_and_label(egui::Role::Label, "Read only")
            .click();
        harness.run_steps(2);
        let shown = drawn_texts(harness.output());
        assert!(
            shown.iter().any(|text| text == "clicked false"),
            "the glyph took no click: {shown:?}"
        );
    }

    // egui leaves `interact_cursor` None: every button, selectable label, menu item and grid header
    // of the app would sit under the arrow it shows for a widget nobody can click.
    #[test]
    fn apply_style_hands_the_cursor_of_every_button() {
        let mut style = egui::Style::default();
        apply_style(&mut style);
        assert_eq!(
            style.visuals.interact_cursor,
            Some(CursorIcon::PointingHand),
            "a button says it takes a click"
        );
    }

    // A label that senses clicks is still selectable text, and egui sets the I-beam while it paints
    // it: the hand only wins the cursor when it is set after the label is added.
    #[test]
    fn clickable_replaces_the_text_cursor_of_a_clickable_label() {
        let mut harness = egui_kittest::Harness::builder()
            .with_context_setup(install)
            .build_ui(|ui| {
                clickable(ui.add(egui::Label::new("open it").sense(Sense::click())));
            });
        harness.run_steps(2);
        let plain = harness
            .get_by_role_and_label(egui::Role::Label, "open it")
            .rect();
        harness.hover_at(plain.center());
        harness.run_steps(1);
        assert_eq!(
            harness.output().platform_output.cursor_icon,
            CursorIcon::PointingHand,
            "the hand wins the cursor from the label's I-beam"
        );
    }

    // a preset that keeps the spacing or the indent of the one before it, or one that does not bring
    // `Normal` back to what egui brings, draws rows that no longer line up with the virtualised list.
    #[test]
    fn the_text_size_presets_set_body_monospace_spacing_and_indent() {
        let mut style = egui::Style::default();
        apply_style(&mut style);
        for (size, body, spacing, indent) in [
            (TextSize::Compact, 12.0, vec2(6.0, 3.0), 10.0),
            (TextSize::Big, 15.0, vec2(8.0, 6.0), 18.0),
            (TextSize::Normal, 13.0, vec2(8.0, 6.0), 18.0),
        ] {
            apply_size(&mut style, size);
            assert_eq!(style.text_styles[&TextStyle::Body].size, body, "{size:?}");
            assert_eq!(
                style.text_styles[&TextStyle::Monospace].size,
                body,
                "{size:?}"
            );
            assert_eq!(style.spacing.item_spacing, spacing, "{size:?}");
            assert_eq!(style.spacing.indent, indent, "{size:?}");
        }
        // the monospace style stays monospace: the grid and the editor have to keep lining up
        assert_eq!(
            style.text_styles[&TextStyle::Monospace].family,
            FontFamily::Monospace
        );
    }

    // A pill painted from a bare galley has no AccessKit node: a screen reader never hears the environment.
    #[test]
    fn pill_is_named_after_its_environment() {
        let harness = egui_kittest::Harness::builder()
            .with_context_setup(install)
            .build_ui(|ui| {
                pill(ui, "prod", Color32::from_rgb(210, 0, 0));
            });
        harness.get_by_role_and_label(egui::Role::Label, "environment prod");
    }

    // two tones drawn alike would make every colour assertion of the editor pass vacuously.
    #[test]
    fn every_tone_has_its_own_colour() {
        let tones = [
            Tone::Plain,
            Tone::Keyword,
            Tone::Str,
            Tone::Number,
            Tone::Comment,
            Tone::Variable,
            Tone::Ident,
            Tone::Key,
        ];
        for (index, tone) in tones.iter().enumerate() {
            for other in &tones[index + 1..] {
                assert_ne!(tone_color(*tone), tone_color(*other), "{tone:?} {other:?}");
            }
        }
    }
}
