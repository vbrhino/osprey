//! The chips above a table grid: one per filter, each with its operator and its value.

use crate::model::sort::ValueKind;
use crate::sql::table_query::{Filter, FilterOp};
use crate::ui::icons;
use crate::ui::theme;

/// Button that runs the query with the filters as they stand.
const APPLY: &str = "Apply";

/// What the mark that drops one chip is called.
const REMOVE_FILTER: &str = "Remove filter";

/// Button that drops every filter.
const CLEAR: &str = "Clear";

/// What the search box shows while it is empty.
const SEARCH_HINT: &str = "Search all fields";

/// Width of the search box.
const SEARCH_WIDTH: f32 = 220.0;

/// Width of a chip's value box.
const VALUE_WIDTH: f32 = 140.0;

/// What a text column can be asked: it matches part of a value, it never orders one.
const TEXT_OPERATORS: &[FilterOp] = &[
    FilterOp::Like,
    FilterOp::Equals,
    FilterOp::NotEquals,
    FilterOp::IsNull,
    FilterOp::IsNotNull,
];

/// What a number or date column can be asked: it orders, so `>=` and `<=` mean something.
const ORDERED_OPERATORS: &[FilterOp] = &[
    FilterOp::Equals,
    FilterOp::NotEquals,
    FilterOp::AtLeast,
    FilterOp::AtMost,
    FilterOp::IsNull,
    FilterOp::IsNotNull,
];

/// What a bit or an unknown column can be asked: no `LIKE`, no ordering.
const PLAIN_OPERATORS: &[FilterOp] = &[
    FilterOp::Equals,
    FilterOp::NotEquals,
    FilterOp::IsNull,
    FilterOp::IsNotNull,
];

/// What the filter bar asks its caller to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterBarAction {
    /// Rebuild and run the query with the filters as they stand.
    Apply,
    /// Drop the filter of chip `index`.
    Remove(usize),
    /// Drop every filter.
    Clear,
}

/// The operators a column of `kind` can be filtered with, in the order its combo lists them.
pub fn operators(kind: ValueKind) -> &'static [FilterOp] {
    match kind {
        ValueKind::Text => TEXT_OPERATORS,
        ValueKind::Number | ValueKind::Date => ORDERED_OPERATORS,
        ValueKind::Bit | ValueKind::Other => PLAIN_OPERATORS,
    }
}

/// Draws a search box when `search` is given, then one chip per filter, then Apply and Clear;
/// `focus` is the chip whose value box takes the keyboard this frame. Enter in the search box asks
/// to apply. Returns the first thing the bar was asked for this frame, `None` when a bar without
/// filters or search drew nothing.
pub fn show_filter_bar(
    ui: &mut egui::Ui,
    filters: &mut [Filter],
    focus: Option<usize>,
    search: Option<&mut String>,
) -> Option<FilterBarAction> {
    if filters.is_empty() && search.is_none() {
        return None;
    }
    let mut asked: Option<FilterBarAction> = None;
    ui.horizontal_wrapped(|ui| {
        if let Some(text) = search {
            asked = asked.or(search_box(ui, text));
        }
        theme::icon_label(ui, icons::FUNNEL, "Filter");
        for (index, filter) in filters.iter_mut().enumerate() {
            asked = asked.or(chip(ui, index, filter, focus == Some(index)));
        }
        if ui.button(APPLY).clicked() {
            asked.get_or_insert(FilterBarAction::Apply);
        }
        if ui.button(CLEAR).clicked() {
            asked.get_or_insert(FilterBarAction::Clear);
        }
    });
    asked
}

/// Draws the search box; Enter in it asks to apply.
fn search_box(ui: &mut egui::Ui, text: &mut String) -> Option<FilterBarAction> {
    let mut asked = None;
    theme::icon_label(ui, icons::MAGNIFYING_GLASS, "");
    let typing = ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(SEARCH_HINT)
            .desired_width(SEARCH_WIDTH),
    );
    if typing.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
        asked = Some(FilterBarAction::Apply);
    }
    asked
}

/// Draws one chip: its column, an operator combo limited to what that column's kind answers, its
/// value while the operator needs one, and the mark that drops it.
fn chip(
    ui: &mut egui::Ui,
    index: usize,
    filter: &mut Filter,
    focused: bool,
) -> Option<FilterBarAction> {
    let mut asked = None;
    ui.separator();
    ui.strong(filter.column.as_str());
    egui::ComboBox::from_id_salt(("filter operator", index))
        .selected_text(operator_label(filter.op))
        .show_ui(ui, |ui| {
            for op in operators(filter.kind) {
                ui.selectable_value(&mut filter.op, *op, operator_label(*op));
            }
        });
    if takes_value(filter.op) {
        if ui.available_size_before_wrap().x < VALUE_WIDTH {
            ui.end_row();
        }
        // the box keeps its own id per chip: when a chip is dropped, the boxes after it
        // must not inherit its cursor and half-typed text.
        let typing = ui
            .push_id(("filter value", index), |ui| {
                ui.add(egui::TextEdit::singleline(&mut filter.value).desired_width(VALUE_WIDTH))
            })
            .inner;
        if focused {
            typing.request_focus();
        }
        if typing.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            asked = Some(FilterBarAction::Apply);
        }
    }
    if theme::icon_button(ui, icons::X, REMOVE_FILTER).clicked() {
        asked = Some(FilterBarAction::Remove(index));
    }
    asked
}

/// Whether this operator compares the column to a value the user types.
fn takes_value(op: FilterOp) -> bool {
    !matches!(op, FilterOp::IsNull | FilterOp::IsNotNull)
}

/// The operator as its combo spells it.
fn operator_label(op: FilterOp) -> &'static str {
    match op {
        FilterOp::Like => "contains",
        FilterOp::Equals => "=",
        FilterOp::NotEquals => "<>",
        FilterOp::AtLeast => ">=",
        FilterOp::AtMost => "<=",
        FilterOp::IsNull => "is null",
        FilterOp::IsNotNull => "is not null",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filter of a column of this server type, with `value` typed into it.
    fn typed(column: &str, type_name: &str, value: &str) -> Filter {
        let mut filter = Filter::new(column, type_name);
        filter.value = value.to_owned();
        filter
    }

    /// What one frame of the bar did: what it asked for and what it drew, where.
    struct Drawn {
        asked: Option<FilterBarAction>,
        painted: Vec<(String, egui::Pos2)>,
    }

    impl Drawn {
        /// The text the bar drew this frame, in the order it painted it.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// Where this frame drew the `nth` copy of `wanted`: the point to click to hit it.
        fn center(&self, wanted: &str, nth: usize) -> egui::Pos2 {
            self.painted
                .iter()
                .filter(|(text, _)| text == wanted)
                .nth(nth)
                .map(|(_, center)| *center)
                .unwrap_or_else(|| panic!("{wanted} drawn {} time(s)", self.painted.len()))
        }
    }

    /// One frame of the bar over `filters` in `ctx`, with `events` as its only input.
    fn frame(
        filters: &mut [Filter],
        focus: Option<usize>,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        frame_with_search(filters, focus, None, ctx, events)
    }

    /// Like `frame`, with a search box over `search`.
    fn frame_with_search(
        filters: &mut [Filter],
        focus: Option<usize>,
        search: Option<&mut String>,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> Drawn {
        let mut search = search;
        let mut asked = None;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 200.0),
                )),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| asked = show_filter_bar(ui, filters, focus, search.as_deref_mut()),
        );
        let painted = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(galley) => Some((
                    galley.galley.text().to_owned(),
                    clipped.shape.visual_bounding_rect().center(),
                )),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        Drawn { asked, painted }
    }

    /// A press and a release of the primary button at `pos`.
    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        vec![button(true), button(false)]
    }

    /// A key press, and the characters typed with it.
    fn key(pressed: egui::Key, typed: &str) -> Vec<egui::Event> {
        vec![
            egui::Event::Key {
                key: pressed,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Text(typed.to_owned()),
        ]
    }

    // an operator the column cannot answer reaches the query as SQL the server refuses: `LIKE` on a
    // number, `>=` on a bit.
    #[test]
    fn each_kind_lists_the_operators_it_answers() {
        assert_eq!(
            operators(ValueKind::Text),
            [
                FilterOp::Like,
                FilterOp::Equals,
                FilterOp::NotEquals,
                FilterOp::IsNull,
                FilterOp::IsNotNull
            ]
        );
        for kind in [ValueKind::Number, ValueKind::Date] {
            assert_eq!(
                operators(kind),
                [
                    FilterOp::Equals,
                    FilterOp::NotEquals,
                    FilterOp::AtLeast,
                    FilterOp::AtMost,
                    FilterOp::IsNull,
                    FilterOp::IsNotNull
                ],
                "{kind:?}"
            );
        }
        for kind in [ValueKind::Bit, ValueKind::Other] {
            assert_eq!(
                operators(kind),
                [
                    FilterOp::Equals,
                    FilterOp::NotEquals,
                    FilterOp::IsNull,
                    FilterOp::IsNotNull
                ],
                "{kind:?}"
            );
        }
    }

    // a chip without its column, its operator or its value hides what the filter does, and one X
    // for two chips drops a filter the user never saw.
    #[test]
    fn every_filter_draws_its_own_chip_with_column_operator_and_value() {
        let ctx = egui::Context::default();
        let mut filters = vec![typed("naam", "nvarchar", "ada"), typed("qty", "int", "42")];

        let drawn = frame(&mut filters, None, &ctx, Vec::new());

        for wanted in [
            icons::FUNNEL,
            "naam",
            "contains",
            "ada",
            "qty",
            "=",
            "42",
            icons::X,
            APPLY,
            CLEAR,
        ] {
            assert!(
                drawn.texts().contains(&wanted),
                "{wanted} is drawn: {:?}",
                drawn.texts()
            );
        }
        assert_eq!(
            drawn
                .texts()
                .iter()
                .filter(|text| **text == icons::X)
                .count(),
            2,
            "one mark per chip: {:?}",
            drawn.texts()
        );
    }

    // the keyboard belongs to the chip the caller names: focused on another chip, the typed value
    // lands in another filter and the query narrows on what the user never typed.
    #[test]
    fn focus_gives_the_named_chip_the_keyboard() {
        let ctx = egui::Context::default();
        let mut filters = vec![typed("a", "int", ""), typed("b", "int", "")];

        frame(&mut filters, Some(0), &ctx, Vec::new());
        frame(&mut filters, None, &ctx, key(egui::Key::A, "42"));

        assert_eq!(filters[0].value, "42");
        assert_eq!(filters[1].value, "");
    }

    // Enter in a value box runs the query: without it the user types a value and waits for a click
    // on a button they were not looking at.
    #[test]
    fn enter_in_a_value_box_asks_to_apply() {
        let ctx = egui::Context::default();
        let mut filters = vec![typed("qty", "int", "42")];

        frame(&mut filters, Some(0), &ctx, Vec::new());
        let asked = frame(&mut filters, None, &ctx, key(egui::Key::Enter, "")).asked;

        assert_eq!(asked, Some(FilterBarAction::Apply));
    }

    // the mark of the second chip names the second filter: an index off by one drops a filter the
    // user did not click and keeps the one they wanted gone.
    #[test]
    fn the_mark_of_a_chip_asks_to_drop_that_filter() {
        let ctx = egui::Context::default();
        let mut filters = vec![typed("naam", "nvarchar", "ada"), typed("qty", "int", "42")];

        let drawn = frame(&mut filters, None, &ctx, Vec::new());
        let mark = drawn.center(icons::X, 1);
        let asked = frame(&mut filters, None, &ctx, click_at(mark)).asked;

        assert_eq!(asked, Some(FilterBarAction::Remove(1)));
    }

    // the bar's own buttons: Apply runs what stands, Clear empties the whole bar; a button that
    // draws but never answers leaves the user stuck behind a filter.
    #[test]
    fn apply_runs_and_clear_drops_every_filter() {
        let ctx = egui::Context::default();
        let mut filters = vec![typed("naam", "nvarchar", "ada"), typed("qty", "int", "42")];

        let drawn = frame(&mut filters, None, &ctx, Vec::new());
        let asked = frame(&mut filters, None, &ctx, click_at(drawn.center(APPLY, 0))).asked;
        assert_eq!(asked, Some(FilterBarAction::Apply));

        let drawn = frame(&mut filters, None, &ctx, Vec::new());
        let asked = frame(&mut filters, None, &ctx, click_at(drawn.center(CLEAR, 0))).asked;
        assert_eq!(asked, Some(FilterBarAction::Clear));
    }

    // a null test compares with nothing: a value box in that chip takes the keyboard and a value
    // the query silently ignores.
    #[test]
    fn a_null_test_keeps_its_value_box_away() {
        let ctx = egui::Context::default();
        let mut filters = vec![Filter::on_value("opmerking", "nvarchar", None, false)];

        frame(&mut filters, Some(0), &ctx, Vec::new());
        frame(&mut filters, None, &ctx, key(egui::Key::A, "iets"));

        assert_eq!(filters[0].value, "");
    }

    // Enter in the search box runs the query: without it the words typed in it wait for a click,
    // and a bar with no chips would draw no box at all.
    #[test]
    fn enter_in_the_search_box_asks_to_apply_with_the_text_set() {
        let ctx = egui::Context::default();
        let mut filters: Vec<Filter> = Vec::new();
        let mut text = String::new();

        let drawn = frame_with_search(&mut filters, None, Some(&mut text), &ctx, Vec::new());
        let hint = drawn.center(SEARCH_HINT, 0);
        frame_with_search(&mut filters, None, Some(&mut text), &ctx, click_at(hint));
        frame_with_search(
            &mut filters,
            None,
            Some(&mut text),
            &ctx,
            key(egui::Key::A, "ada"),
        );
        let asked = frame_with_search(
            &mut filters,
            None,
            Some(&mut text),
            &ctx,
            key(egui::Key::Enter, ""),
        )
        .asked;

        assert_eq!(text, "ada");
        assert_eq!(asked, Some(FilterBarAction::Apply));
    }

    // Chips laid out in one row run off a narrow panel: the later chips lose their value box and
    // the user cannot type into the filter they just added.
    #[test]
    fn four_chips_in_a_600_point_panel_all_show_their_value_box() {
        use egui_kittest::kittest::Queryable;

        let mut filters = vec![
            typed("naam", "nvarchar", "ada"),
            typed("qty", "int", "42"),
            typed("stad", "nvarchar", "gent"),
            typed("land", "nvarchar", "be"),
        ];
        let harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(600.0, 300.0))
            .with_context_setup(theme::install)
            .with_accessibility_check(false)
            .build_ui(move |ui| {
                show_filter_bar(ui, &mut filters, None, None);
            });

        let boxes: Vec<_> = harness.query_all_by_role(egui::Role::TextInput).collect();
        assert_eq!(boxes.len(), 4);
        for value_box in boxes {
            let rect = value_box.rect();
            assert!(rect.right() <= 600.0, "{rect:?}");
            assert!(rect.width() >= VALUE_WIDTH - 1.0, "{rect:?}");
        }
    }
}
