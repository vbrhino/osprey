//! The SQL editor pane and the text it asks to run.

use std::ops::Range;

/// The SQL to run: the selected text if the selection is non-empty, else the whole buffer, trimmed.
///
/// `selection` counts characters, not bytes; a reversed range is the same selection and a range
/// past the end of `text` is clamped to it.
pub fn sql_to_run(text: &str, selection: Option<Range<usize>>) -> &str {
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

/// The run request behind Ctrl+Enter or the Run button: `Some(sql)` only when one of them was used
/// and the text to run is not blank.
fn run_request(pressed: bool, text: &str, selection: Option<Range<usize>>) -> Option<String> {
    pressed
        .then(|| sql_to_run(text, selection).to_owned())
        .filter(|sql| !sql.is_empty())
}

/// Shown in an empty editor.
const HINT: &str = "SQL — Ctrl+Enter or Run";

/// Stable id of the `TextEdit`, so its cursor can be dropped when the buffer is loaded.
const TEXT_ID: &str = "sql-editor";

/// The SQL editor: the buffer being edited plus the selection egui holds for it.
pub struct Editor {
    pub text: String,
    /// Read at the start of the frame, so a click on Run cannot take the selection away in the
    /// very frame it runs.
    selection: Option<Range<usize>>,
    /// The cursor egui keeps for the buffer that was shown last no longer describes `text`.
    stale_cursor: bool,
}

impl Editor {
    /// An editor with an empty buffer and no selection.
    pub fn new() -> Self {
        Self {
            text: String::new(),
            selection: None,
            stale_cursor: false,
        }
    }

    /// Replace the buffer and forget the selection, so the next run sends the whole new text.
    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.selection = None;
        self.stale_cursor = true;
    }

    /// Show the editor; on Ctrl+Enter or a click on Run `Some(sql)` for the text to run, `None` on
    /// every other frame.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let id = ui.make_persistent_id(TEXT_ID);
        if self.stale_cursor {
            ui.ctx()
                .data_mut(|data| data.remove::<egui::text_edit::TextEditState>(id));
            self.stale_cursor = false;
        }
        self.selection = egui::text_edit::TextEditState::load(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .map(|cursor| cursor.primary.index.0..cursor.secondary.index.0);

        let pressed = ui.input_mut(|i| {
            i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::CTRL,
                egui::Key::Enter,
            ))
        });

        let clicked = ui.horizontal(|ui| ui.button("Run").clicked()).inner;

        egui::TextEdit::multiline(&mut self.text)
            .id(id)
            .code_editor()
            .desired_width(f32::INFINITY)
            .desired_rows(12)
            .hint_text(HINT)
            .show(ui);

        run_request(pressed || clicked, &self.text, self.selection.clone())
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
        assert_eq!(sql_to_run("   \n ", None), "");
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

    // both ends must clamp: an unchecked start panics on a non-char boundary once it is past the end.
    #[test]
    fn a_range_past_the_end_is_clamped() {
        let text = "SELECT é";
        assert_eq!(sql_to_run(text, Some(7..8)), "é");
        assert_eq!(sql_to_run(text, Some(7..9)), "é");
        assert_eq!(sql_to_run(text, Some(0..99)), "SELECT é");
        assert_eq!(sql_to_run(text, Some(20..30)), "");
    }

    // only Ctrl+Enter or the Run button asks for a run; every other frame must return None.
    #[test]
    fn no_press_is_no_run_request() {
        assert_eq!(run_request(false, "SELECT 1", None), None);
        assert_eq!(run_request(false, "SELECT 1", Some(0..8)), None);
    }

    // a press on blank text asks for nothing: an empty run would reach the DB thread.
    #[test]
    fn a_press_on_blank_text_is_no_run_request() {
        assert_eq!(run_request(true, "   \n ", None), None);
        assert_eq!(run_request(true, "SELECT 1;\n   \nGO", Some(9..14)), None);
    }

    // a press runs the trimmed selection, not the whole buffer.
    #[test]
    fn a_press_requests_the_trimmed_selection() {
        assert_eq!(
            run_request(true, "SELECT 1\nSELECT 2", Some(9..17)),
            Some("SELECT 2".to_owned())
        );
    }

    // one frame of the editor: what it asked to run, and the shapes it drew.
    fn show(
        editor: &mut Editor,
        ctx: &egui::Context,
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<String>, Vec<egui::epaint::ClippedShape>) {
        let input = egui::RawInput {
            events: events.into_iter().collect(),
            ..Default::default()
        };
        let mut run = None;
        let mut output = ctx.run_ui(input, |ui| run = editor.show(ui));
        output.textures_delta.clear();
        (run, output.shapes)
    }

    // a frame with no events: the corner where this editor starts drawing, Run button first.
    fn top_left(editor: &mut Editor, ctx: &egui::Context) -> egui::Pos2 {
        let mut top = egui::Pos2::ZERO;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            top = ui.cursor().min;
            editor.show(ui);
        });
        output.textures_delta.clear();
        top
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn enter(modifiers: egui::Modifiers) -> egui::Event {
        key(egui::Key::Enter, modifiers)
    }

    // press and release at `pos`: one click on whatever is drawn there.
    fn click(pos: egui::Pos2) -> [egui::Event; 3] {
        [
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    fn drew(shapes: &[egui::epaint::ClippedShape], text: &str) -> bool {
        shapes.iter().any(|clipped| {
            matches!(
                &clipped.shape,
                egui::Shape::Text(shape) if shape.galley.text() == text
            )
        })
    }

    // the shortcut is the Control key, not Cmd: Cmd+Enter belongs to Karabiner here.
    #[test]
    fn ctrl_enter_runs_and_cmd_enter_does_not() {
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let (run, _) = show(
            &mut editor,
            &egui::Context::default(),
            [enter(egui::Modifiers::CTRL)],
        );
        assert_eq!(run, Some("SELECT 1".to_owned()));

        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let cmd = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
        let (run, _) = show(&mut editor, &egui::Context::default(), [enter(cmd)]);
        assert_eq!(run, None);
    }

    // a selection runs on its own, through the shortcut and through the Run button.
    #[test]
    fn a_selection_runs_whichever_trigger_is_used() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.text = "SELECT 1\nSELECT 2".to_owned();
        let top = top_left(&mut editor, &ctx);
        show(&mut editor, &ctx, click(top + egui::vec2(8.0, 30.0)));
        show(
            &mut editor,
            &ctx,
            [key(egui::Key::ArrowDown, egui::Modifiers::SHIFT)],
        );
        assert_eq!(
            show(&mut editor, &ctx, [enter(egui::Modifiers::CTRL)]).0,
            Some("SELECT 1".to_owned())
        );
        assert_eq!(
            show(&mut editor, &ctx, click(top + egui::vec2(4.0, 4.0))).0,
            Some("SELECT 1".to_owned())
        );
    }

    // a load while the editor is focused drops the cursor egui remembers for the old buffer.
    #[test]
    fn set_text_loads_the_whole_buffer() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let top = top_left(&mut editor, &ctx);
        show(&mut editor, &ctx, click(top + egui::vec2(8.0, 30.0)));
        show(
            &mut editor,
            &ctx,
            [key(egui::Key::A, egui::Modifiers::COMMAND)],
        );
        editor.set_text("SELECT 1234567890".to_owned());
        assert_eq!(
            show(&mut editor, &ctx, [enter(egui::Modifiers::CTRL)]).0,
            Some("SELECT 1234567890".to_owned())
        );
    }

    // a blank buffer must not reach the DB thread; the shortcut half of that is
    // a_press_on_blank_text_is_no_run_request, this checks the Run button is wired the same.
    #[test]
    fn a_blank_buffer_runs_nothing() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let top = top_left(&mut editor, &ctx);
        let (run, _) = show(&mut editor, &ctx, click(top + egui::vec2(4.0, 4.0)));
        assert_eq!(run, None);

        let mut editor = Editor::new();
        let (run, _) = show(
            &mut editor,
            &egui::Context::default(),
            [enter(egui::Modifiers::CTRL)],
        );
        assert_eq!(run, None);
    }

    // an empty editor says how to run it.
    #[test]
    fn an_empty_editor_shows_the_hint() {
        let mut editor = Editor::new();
        let (_, shapes) = show(&mut editor, &egui::Context::default(), []);
        assert!(drew(&shapes, "SQL — Ctrl+Enter or Run"));
    }
}
