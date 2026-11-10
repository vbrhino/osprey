//! The result grid: column widths, a table that draws only visible rows, and the selected cell.

use crate::model::export::{Format, export};
use crate::model::result::ResultSet;

/// Text shown for a NULL cell; its length is also what a NULL contributes to a column width.
const NULL_TEXT: &str = "NULL";

/// Narrowest column the grid accepts, for a column whose sampled content is empty.
const MIN_COLUMN_WIDTH: f32 = 32.0;

/// Width of the row-number column.
const ROW_NUMBER_WIDTH: f32 = 48.0;

/// What a caller that passes `None` keeps its selection in between frames.
const SELECTION_ID: &str = "result grid selection";

/// The arrow keys that move the selection, with the step each one moves it by.
const ARROW_KEYS: [(egui::Key, isize, isize); 4] = [
    (egui::Key::ArrowUp, -1, 0),
    (egui::Key::ArrowDown, 1, 0),
    (egui::Key::ArrowLeft, 0, -1),
    (egui::Key::ArrowRight, 0, 1),
];

/// The cell the user picked: what a copy takes and what the arrow keys move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Row of the cell, counted over the whole result set, not only the rows on screen.
    pub row: usize,
    /// Column of the cell, not counting the row-number column.
    pub col: usize,
}

/// Width per column: the widest of the header and the first `sample_rows` cells, `char_width` per character, clamped to `[min, max]`.
pub fn column_widths(
    rs: &ResultSet,
    sample_rows: usize,
    char_width: f32,
    min: f32,
    max: f32,
) -> Vec<f32> {
    let rows = rs.row_count().min(sample_rows);
    let null_chars = NULL_TEXT.chars().count();
    rs.columns()
        .iter()
        .enumerate()
        .map(|(col, column)| {
            let mut chars = column.name.chars().count();
            for row in 0..rows {
                let cell = rs.cell(row, col);
                chars = chars.max(cell.map_or(null_chars, |text| text.chars().count()));
            }
            (chars as f32 * char_width).clamp(min, max)
        })
        .collect()
}

/// Draws the grid; clicking a cell selects it. Returns the selection after this frame.
///
/// A caller that passes `Some` owns the selection and nothing is kept here. A caller that passes
/// `None` every frame keeps it in egui's state under [`SELECTION_ID`], which every grid in this
/// [`egui::Ui`] shares: switching result set or running a new query keeps a selection that still fits.
pub fn show_grid(
    ui: &mut egui::Ui,
    rs: &ResultSet,
    widths: &[f32],
    selected: Option<Selection>,
) -> Option<Selection> {
    debug_assert_eq!(
        widths.len(),
        rs.columns().len(),
        "one width per column, otherwise cells land in the wrong column"
    );
    let row_height = ui.text_style_height(&egui::TextStyle::Body);
    let rows = rs.row_count();
    let cols = rs.columns().len();

    let state_id = ui.make_persistent_id(SELECTION_ID);
    let stored = ui
        .ctx()
        .data(|data| data.get_temp::<Option<Selection>>(state_id));
    let mut selection = selected
        .or(stored.flatten())
        .filter(|cell| cell.row < rows && cell.col < cols);

    let mut moved = None;
    if ui.rect_contains_pointer(ui.available_rect_before_wrap())
        && let Some(current) = selection
    {
        moved = ui.input_mut(|input| arrow_move(input, current, rows, cols));
        selection = moved.or(selection);
        if let Some(current) = selection {
            copy_shortcut(ui, rs, current);
        }
    }

    egui::ScrollArea::horizontal().show(ui, |ui| {
        let mut table = egui_extras::TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .sense(egui::Sense::click());
        if let Some(cell) = moved {
            table = table.scroll_to_row(cell.row, None);
        }
        table =
            table.column(egui_extras::Column::initial(ROW_NUMBER_WIDTH).at_least(MIN_COLUMN_WIDTH));
        for width in widths {
            table = table.column(
                egui_extras::Column::initial(*width)
                    .at_least(MIN_COLUMN_WIDTH)
                    .clip(true),
            );
        }

        let mut moved_cell = None;
        table
            .header(row_height, |mut header| {
                header.col(|ui| {
                    ui.strong("#");
                });
                for column in rs.columns() {
                    header.col(|ui| {
                        ui.strong(&column.name);
                    });
                }
            })
            .body(|body| {
                body.rows(row_height, rows, |mut row| {
                    let row_index = row.index();
                    row.col(|ui| {
                        ui.weak((row_index + 1).to_string());
                    });
                    for col in 0..cols {
                        let cell = Selection {
                            row: row_index,
                            col,
                        };
                        row.set_selected(selection == Some(cell));
                        let (_, response) = row.col(|ui| match rs.cell(row_index, col) {
                            Some(text) => {
                                ui.add(egui::Label::new(text).truncate());
                            }
                            None => {
                                ui.weak(NULL_TEXT);
                            }
                        });
                        if response.clicked() {
                            selection = Some(cell);
                        }
                        if moved == Some(cell) {
                            moved_cell = Some(response.rect);
                        }
                    }
                });
            });

        if let Some(rect) = moved_cell {
            ui.scroll_to_rect(rect, None);
        }
    });

    if selected.is_none() {
        ui.ctx()
            .data_mut(|data| data.insert_temp(state_id, selection));
    }
    selection
}

/// TSV of one row (no header), for Ctrl+C on a row.
pub fn row_tsv(rs: &ResultSet, row: usize) -> String {
    let mut out = Vec::new();
    if export(rs, Some(row..row + 1), Format::Tsv, "", &mut out).is_err() {
        return String::new();
    }
    let text = String::from_utf8(out).unwrap_or_default();
    // a TSV field never holds a line break, so the first line is the header and the second the row.
    let (_, line) = text.split_once('\n').unwrap_or(("", ""));
    line.strip_suffix('\n').unwrap_or(line).to_owned()
}

/// The selection one arrow key moves to, staying inside a grid of `rows` rows and `cols` columns.
fn arrow_move(
    input: &mut egui::InputState,
    current: Selection,
    rows: usize,
    cols: usize,
) -> Option<Selection> {
    for (key, row, col) in ARROW_KEYS {
        if input.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::NONE, key)) {
            return Some(Selection {
                row: current.row.saturating_add_signed(row).min(rows - 1),
                col: current.col.saturating_add_signed(col).min(cols - 1),
            });
        }
    }
    None
}

/// Ctrl+C copies the text of the selected cell, Ctrl+Shift+C its whole row.
fn copy_shortcut(ui: &mut egui::Ui, rs: &ResultSet, selected: Selection) {
    let row = ui.input_mut(|input| {
        input.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::C,
        ))
    });
    // a focused text edit owns Ctrl+C: it has already copied its selection this frame.
    let cell = !row && !ui.ctx().text_edit_focused() && ui.input_mut(take_copy);

    if row {
        ui.ctx().copy_text(row_tsv(rs, selected.row));
    } else if cell {
        ui.ctx().copy_text(
            rs.cell(selected.row, selected.col)
                .unwrap_or_default()
                .to_owned(),
        );
    }
}

/// Takes this frame's copy event: the backend turns a plain Ctrl/Cmd+C into [`egui::Event::Copy`]
/// and sends no key, so a key shortcut alone would never fire and the rest of the ui would copy.
fn take_copy(input: &mut egui::InputState) -> bool {
    let copied = input
        .events
        .iter()
        .any(|event| matches!(event, egui::Event::Copy));
    input
        .events
        .retain(|event| !matches!(event, egui::Event::Copy));
    copied
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::result::ColumnMeta;

    fn table(columns: &[&str], cells: &[Option<&str>]) -> ResultSet {
        let meta = columns
            .iter()
            .map(|name| ColumnMeta {
                name: (*name).to_owned(),
                type_name: "nvarchar".to_owned(),
            })
            .collect();
        let mut rs = ResultSet::new(meta);
        for cell in cells {
            rs.push_cell(|text| match cell {
                Some(value) => {
                    text.push_str(value);
                    true
                }
                None => false,
            })
            .unwrap();
        }
        rs
    }

    // the width must follow the widest of header and cells, in either direction.
    #[test]
    fn width_follows_the_longer_of_header_and_cell() {
        let rs = table(
            &["short", "a_very_long_header"],
            &[Some("wide cell value"), Some("x")],
        );
        assert_eq!(column_widths(&rs, 10, 1.0, 0.0, 1_000.0), vec![15.0, 18.0]);
    }

    // each column measures its own cells: a fixed or strided column index moves a width to the wrong column.
    #[test]
    fn each_column_measures_its_own_cells() {
        let rs = table(
            &["a", "b"],
            &[Some("xx"), Some("y"), Some("z"), Some("wwwwww")],
        );
        assert_eq!(column_widths(&rs, 10, 1.0, 0.0, 1_000.0), vec![2.0, 6.0]);
    }

    // width is counted in characters: a byte count makes é and 日 widen a column they should not.
    #[test]
    fn width_counts_characters_not_bytes() {
        let rs = table(&["col"], &[Some("héllo ✓"), Some("日本語")]);
        assert_eq!(column_widths(&rs, 10, 1.0, 0.0, 1_000.0), vec![7.0]);
    }

    // a NULL renders as "NULL": an empty cell would leave the column too narrow for it.
    #[test]
    fn null_counts_as_four_characters() {
        let rs = table(&["ab"], &[Some("x"), None]);
        assert_eq!(column_widths(&rs, 10, 2.0, 0.0, 1_000.0), vec![8.0]);
    }

    // only the sampled rows count: a wide cell past the sample must not widen the column.
    #[test]
    fn only_the_first_sample_rows_are_measured() {
        let rs = table(&["c"], &[Some("x"), Some("xxxxxxxxxxxxxxxxxxxx")]);
        assert_eq!(column_widths(&rs, 1, 1.0, 0.0, 1_000.0), vec![1.0]);
        assert_eq!(column_widths(&rs, 2, 1.0, 0.0, 1_000.0), vec![20.0]);
    }

    // the copy is the row's own line of the export: no header, no trailing newline, a tab in a value
    // stays one field, NULL is an empty field, and a row the set does not have is empty, not a panic.
    #[test]
    fn row_tsv_is_the_rows_line_of_the_tsv_export() {
        let rs = table(&["a", "b"], &[Some("x\ty"), Some("p"), None, Some("z")]);
        assert_eq!(row_tsv(&rs, 0), "x y\tp");
        assert_eq!(row_tsv(&rs, 1), "\tz");
        assert_eq!(row_tsv(&rs, 2), "");
    }

    // widths are clamped: an unclamped tiny column disappears, an unclamped huge one pushes the rest away.
    #[test]
    fn width_is_clamped_to_the_range() {
        let rs = table(
            &["i", "a_rather_long_column_name_here"],
            &[Some("1"), Some("some value")],
        );
        assert_eq!(column_widths(&rs, 10, 8.0, 40.0, 200.0), vec![40.0, 200.0]);
    }

    /// One frame on a fixed screen: the grid drawn with `selected` and `events` as its only input;
    /// the selection it returned and the text it asked the platform to copy.
    fn frame(
        ctx: &egui::Context,
        rs: &ResultSet,
        widths: &[f32],
        selected: Option<Selection>,
        events: &[egui::Event],
    ) -> (Option<Selection>, String) {
        let mut shown = None;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(1_200.0, 800.0),
                )),
                events: events.to_vec(),
                ..Default::default()
            },
            |ui| shown = show_grid(ui, rs, widths, selected),
        );
        out.textures_delta.clear();
        let copied = out
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        (shown, copied)
    }

    /// The pointer over the grid: copy and arrow keys only reach a grid that is hovered.
    fn hover() -> egui::Event {
        egui::Event::PointerMoved(egui::pos2(20.0, 20.0))
    }

    fn key(arrow: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key: arrow,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    // the backend sends Ctrl/Cmd+C as egui's copy event and no key, so a key shortcut alone copies
    // nothing; a NULL cell copies an empty field, not the "NULL" the grid shows.
    #[test]
    fn copy_the_cell_answers_the_copy_event_and_leaves_null_empty() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("one"), None]);
        let widths = vec![40.0, 40.0];

        let (_, copied) = frame(
            &ctx,
            &rs,
            &widths,
            Some(Selection { row: 0, col: 0 }),
            &[hover(), egui::Event::Copy],
        );
        assert_eq!(copied, "one");

        let (_, copied) = frame(
            &ctx,
            &rs,
            &widths,
            Some(Selection { row: 0, col: 1 }),
            &[hover(), egui::Event::Copy],
        );
        assert_eq!(copied, "");
    }

    // Ctrl+Shift+C shares the C key with Ctrl+C and egui matches an extra Shift loosely, so the row
    // has to win: the whole row as TSV, a tab in a value escaped the way the export escapes it.
    #[test]
    fn copy_the_row_wins_over_copy_the_cell() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("one"), Some("t\tyo")]);
        let widths = vec![40.0, 40.0];
        let (_, copied) = frame(
            &ctx,
            &rs,
            &widths,
            Some(Selection { row: 0, col: 0 }),
            &[
                hover(),
                key(
                    egui::Key::C,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                ),
            ],
        );
        assert_eq!(copied, "one\tt yo");
    }

    // arrow keys move the selection and stop at the last row and column: an unclamped move returns a
    // selection the next frame drops, which loses the selection the user had.
    #[test]
    fn arrow_keys_move_the_selection_within_the_grid() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("1"), Some("2"), Some("3"), Some("4")]);
        let widths = vec![40.0, 40.0];
        let first = Selection { row: 0, col: 0 };
        let last = Selection { row: 1, col: 1 };

        let (moved, _) = frame(
            &ctx,
            &rs,
            &widths,
            Some(first),
            &[hover(), key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(moved, Some(Selection { row: 1, col: 0 }));

        for arrow in [egui::Key::ArrowUp, egui::Key::ArrowLeft] {
            let (moved, _) = frame(
                &ctx,
                &rs,
                &widths,
                Some(first),
                &[hover(), key(arrow, egui::Modifiers::NONE)],
            );
            assert_eq!(moved, Some(first), "{arrow:?} moves past the first cell");
        }

        for arrow in [egui::Key::ArrowDown, egui::Key::ArrowRight] {
            let (moved, _) = frame(
                &ctx,
                &rs,
                &widths,
                Some(last),
                &[hover(), key(arrow, egui::Modifiers::NONE)],
            );
            assert_eq!(moved, Some(last), "{arrow:?} moves past the last cell");
        }
    }
}
