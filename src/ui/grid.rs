//! The result grid: column widths and a table that draws only visible rows.

use crate::model::result::ResultSet;

/// Text shown for a NULL cell; its length is also what a NULL contributes to a column width.
const NULL_TEXT: &str = "NULL";

/// Narrowest column the grid accepts, for a column whose sampled content is empty.
const MIN_COLUMN_WIDTH: f32 = 32.0;

/// Width of the row-number column.
const ROW_NUMBER_WIDTH: f32 = 48.0;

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

/// Show the result set: a row-number column plus one column per result column, laying out only the visible rows.
pub fn show_grid(ui: &mut egui::Ui, rs: &ResultSet, widths: &[f32]) {
    debug_assert_eq!(
        widths.len(),
        rs.columns().len(),
        "one width per column, otherwise cells land in the wrong column"
    );
    let row_height = ui.text_style_height(&egui::TextStyle::Body);

    egui::ScrollArea::horizontal().show(ui, |ui| {
        let mut table = egui_extras::TableBuilder::new(ui)
            .striped(true)
            .resizable(true);
        table =
            table.column(egui_extras::Column::initial(ROW_NUMBER_WIDTH).at_least(MIN_COLUMN_WIDTH));
        for width in widths {
            table = table.column(
                egui_extras::Column::initial(*width)
                    .at_least(MIN_COLUMN_WIDTH)
                    .clip(true),
            );
        }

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
                body.rows(row_height, rs.row_count(), |mut row| {
                    let row_index = row.index();
                    row.col(|ui| {
                        ui.weak((row_index + 1).to_string());
                    });
                    for col in 0..rs.columns().len() {
                        row.col(|ui| match rs.cell(row_index, col) {
                            Some(text) => {
                                ui.add(egui::Label::new(text).truncate());
                            }
                            None => {
                                ui.weak(NULL_TEXT);
                            }
                        });
                    }
                });
            });
    });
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

    // widths are clamped: an unclamped tiny column disappears, an unclamped huge one pushes the rest away.
    #[test]
    fn width_is_clamped_to_the_range() {
        let rs = table(
            &["i", "a_rather_long_column_name_here"],
            &[Some("1"), Some("some value")],
        );
        assert_eq!(column_widths(&rs, 10, 8.0, 40.0, 200.0), vec![40.0, 200.0]);
    }
}
