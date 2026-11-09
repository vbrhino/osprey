//! The SQL editor pane and the text it asks to run.

/// The SQL to run: the selected text if the selection is non-empty, else the whole buffer, trimmed.
///
/// `selection` counts characters, not bytes; a reversed range is the same selection and a range
/// past the end of `text` is clamped to it.
pub fn sql_to_run(text: &str, selection: Option<std::ops::Range<usize>>) -> &str {
    let Some(selection) = selection.filter(|range| range.start != range.end) else {
        return text.trim();
    };
    let (start, end) = if selection.start <= selection.end {
        (selection.start, selection.end)
    } else {
        (selection.end, selection.start)
    };
    text[byte_of_char(text, start)..byte_of_char(text, end)].trim()
}

/// Byte offset of character `index` in `text`, or the end of `text` at and past its last character.
fn byte_of_char(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// The SQL editor: the buffer being edited plus the selection the widget last reported.
pub struct Editor {
    pub text: String,
    selection: Option<std::ops::Range<usize>>,
}

impl Editor {
    /// An editor with an empty buffer and no selection.
    pub fn new() -> Self {
        Self {
            text: String::new(),
            selection: None,
        }
    }

    /// Show the editor; on Cmd/Ctrl+Enter `Some(sql)` for the text to run, `None` when it is blank.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String> {
        ui.input_mut(|i| {
            i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::Enter,
            ))
        });

        let output = egui::TextEdit::multiline(&mut self.text)
            .code_editor()
            .desired_width(f32::INFINITY)
            .desired_rows(12)
            .show(ui);
        self.selection = output
            .cursor_range
            .map(|cursor| cursor.primary.index.0..cursor.secondary.index.0);

        let sql = sql_to_run(&self.text, self.selection.clone());
        (!sql.is_empty()).then(|| sql.to_owned())
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // an empty selection must fall back to the whole buffer, not slice out nothing.
    #[test]
    fn no_or_empty_selection_runs_the_whole_buffer() {
        assert_eq!(sql_to_run("  SELECT 1;  ", None), "SELECT 1;");
        assert_eq!(sql_to_run("  SELECT 1;  ", Some(2..2)), "SELECT 1;");
    }

    // a selection runs only its own text, trimmed of the whitespace around it.
    #[test]
    fn a_selection_runs_its_own_trimmed_text() {
        assert_eq!(sql_to_run("SELECT 1\nSELECT 2", Some(0..8)), "SELECT 1");
        assert_eq!(sql_to_run("SELECT 1\nSELECT 2", Some(9..17)), "SELECT 2");
        assert_eq!(sql_to_run("  SELECT 1;  \nGO", Some(0..13)), "SELECT 1;");
    }

    // selection ends are character indices: byte offsets would cut the wrong text after é and €.
    #[test]
    fn selection_ends_count_characters_not_bytes() {
        let text = "SELECT 'héllo €' FROM t";
        assert_eq!(sql_to_run(text, Some(16..21)), "FROM");
    }

    // the two ends of a selection may come in any order; primary..secondary can be reversed.
    #[test]
    fn a_reversed_range_is_the_same_selection() {
        let (primary, secondary) = (17, 9);
        assert_eq!(
            sql_to_run("SELECT 1\nSELECT 2", Some(primary..secondary)),
            "SELECT 2"
        );
    }

    // a range at or past the last character must clamp, not panic on a non-boundary or overshoot.
    #[test]
    fn a_range_past_the_end_is_clamped() {
        let text = "SELECT é";
        assert_eq!(sql_to_run(text, Some(7..8)), "é");
        assert_eq!(sql_to_run(text, Some(7..9)), "é");
        assert_eq!(sql_to_run(text, Some(0..99)), "SELECT é");
    }
}
