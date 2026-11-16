//! The SQL editor pane: the buffer, completion over the catalog, and what it asks the app to do.

use std::ops::Range;
use std::sync::Arc;

use crate::db::catalog::CatalogObject;
use crate::engine::Kind;
use crate::store::settings::{EditorPrefs, Snippet};
use crate::ui::complete::{Candidate, complete, identifier_at};
use crate::ui::text_fit::text_width;
use crate::ui::theme::{self, Tone};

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

/// What the editor asks the app to do with the buffer.
#[derive(Clone, Debug, PartialEq)]
pub enum EditorAction {
    /// Run this SQL.
    Run(String),
    /// Ask for the execution plan of this SQL.
    Explain {
        /// The SQL to plan.
        sql: String,
        /// The plan with the rows and timings of a run, rather than the estimate.
        actual: bool,
    },
    /// Open the window that turns a pasted bind log into SQL.
    PasteWithBinds,
    /// Show the definition of the object named at the cursor.
    GoToDefinition {
        /// Schema the identifier names; `None` lets the app pick the usual one.
        schema: Option<String>,
        /// Object the cursor stands on.
        name: String,
    },
}

/// Label of the button that opens the bind-log window.
pub(crate) const PASTE_WITH_BINDS: &str = "Paste with binds";

/// Shown in an empty editor.
const HINT: &str = "SQL — Cmd/Ctrl+Enter or Run";

/// Shown in an empty editor of an Elasticsearch tab.
const ES_HINT: &str = "GET /index/_search — Cmd/Ctrl+Enter or Run";

/// Stable id of the `TextEdit`, so its cursor can be dropped when the buffer is loaded.
const TEXT_ID: &str = "sql-editor";

/// Id of the completion popup, so egui keeps it in place across frames.
const POPUP_ID: &str = "sql-completion";

/// Id of the horizontal scroll area the editor runs in when its lines do not wrap.
const SCROLL_ID: &str = "sql-editor-scroll";

/// Air between a line number and the line it numbers.
const GUTTER_GAP: f32 = 8.0;

/// Candidates the popup lists at most.
const LIMIT: usize = 12;

/// Gap between the text cursor and the popup below it.
const POPUP_GAP: f32 = 2.0;

/// The popup's detail column for a snippet candidate.
const SNIPPET_DETAIL: &str = "snippet";

/// The snippets every editor of an engine starts with, as (abbreviation, template); a user snippet with
/// the same abbreviation takes the place of one of these.
fn built_in_snippets(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Mssql => &[
            ("sel", "SELECT $1\nFROM $2\nWHERE $0"),
            ("selt", "SELECT TOP (100) *\nFROM $0"),
            ("cnt", "SELECT COUNT(*)\nFROM $0"),
            ("ins", "INSERT INTO $1 ($2)\nVALUES ($0)"),
            ("upd", "UPDATE $1\nSET $2\nWHERE $0"),
            ("del", "DELETE FROM $1\nWHERE $0"),
        ],
        Kind::Redis => &[("scan", "SCAN 0 MATCH $1 COUNT 100")],
        Kind::Pulsar => &[("topics", "GET /admin/v2/persistent/$1/$2")],
        Kind::Elastic => &[(
            "search",
            "GET /$1/_search\n{\n  \"query\": {\n    \"match_all\": {}\n  }\n}",
        )],
    }
}

/// The snippets an editor of `kind` offers: the user's first, then the built-in ones they did not replace.
fn snippets_for(kind: Kind, user: &[Snippet]) -> Vec<(&str, &str)> {
    let mut all: Vec<(&str, &str)> = user
        .iter()
        .filter(|snippet| snippet.engine == kind)
        .map(|snippet| (snippet.abbreviation.as_str(), snippet.template.as_str()))
        .collect();
    let taken = all.len();
    for (abbreviation, template) in built_in_snippets(kind) {
        if !all[..taken]
            .iter()
            .any(|(taken, _)| taken.eq_ignore_ascii_case(abbreviation))
        {
            all.push((abbreviation, template));
        }
    }
    all
}

/// The word that ends at char `caret` and the char range it covers, when a snippet may expand there:
/// not after a `.`, and not inside a string, quoted name or comment.
fn snippet_word(text: &str, caret: usize) -> Option<(Range<usize>, String)> {
    let before: Vec<char> = text.chars().take(caret).collect();
    let start = before
        .iter()
        .rposition(|ch| !(ch.is_alphanumeric() || *ch == '_'))
        .map_or(0, |at| at + 1);
    let word: String = before[start..].iter().collect();
    let dotted = start > 0 && before[start - 1] == '.';
    (!word.is_empty() && !dotted && !in_string_or_comment(&before)).then_some((start..caret, word))
}

/// Whether the end of `before` lies inside a `'string'`, `"quoted"` or `[bracketed]` name, a `--` line
/// comment or a `/* block */` comment.
fn in_string_or_comment(before: &[char]) -> bool {
    #[derive(PartialEq)]
    enum State {
        Code,
        Quote(char),
        Line,
        Block,
    }
    let mut state = State::Code;
    let mut at = 0;
    while at < before.len() {
        let ch = before[at];
        let next = before.get(at + 1).copied();
        match state {
            State::Code => match (ch, next) {
                ('-', Some('-')) => {
                    state = State::Line;
                    at += 1;
                }
                ('/', Some('*')) => {
                    state = State::Block;
                    at += 1;
                }
                ('\'' | '"', _) => state = State::Quote(ch),
                ('[', _) => state = State::Quote(']'),
                _ => {}
            },
            State::Quote(close) => {
                if ch == close {
                    if next == Some(close) {
                        at += 1;
                    } else {
                        state = State::Code;
                    }
                }
            }
            State::Line => {
                if ch == '\n' {
                    state = State::Code;
                }
            }
            State::Block => {
                if ch == '*' && next == Some('/') {
                    state = State::Code;
                    at += 1;
                }
            }
        }
        at += 1;
    }
    state != State::Code
}

/// The text of `template` without its tab stops, and the char offsets of the stops in visiting
/// order: `$1` to `$9` as they come, `$0` last.
fn parse_template(template: &str) -> (String, Vec<usize>) {
    let mut text = String::new();
    let mut stops: Vec<(u32, usize)> = Vec::new();
    let mut chars = template.chars().peekable();
    let mut length = 0;
    while let Some(ch) = chars.next() {
        match (ch, chars.peek().and_then(|next| next.to_digit(10))) {
            ('$', Some(number)) => {
                chars.next();
                stops.push((if number == 0 { 10 } else { number }, length));
            }
            _ => {
                text.push(ch);
                length += 1;
            }
        }
    }
    stops.sort_by_key(|(number, _)| *number);
    (text, stops.into_iter().map(|(_, at)| at).collect())
}

/// The completion popup between frames: the word its candidates replace, which one stands out,
/// and whether Ctrl+Space is holding it open.
struct Completion {
    /// Char range of the word the candidates replace.
    range: Range<usize>,
    /// Index of the selected candidate in the list for that word.
    selected: usize,
    /// Opened by Ctrl+Space and nothing typed since, so it stays up on a word without letters.
    held: bool,
}

/// The keys the editor answers itself, taken out of the input before the `TextEdit` sees them.
#[derive(Default)]
struct Keys {
    /// Ctrl+Enter.
    run: bool,
    /// Ctrl+L and Ctrl+Shift+L: `Some(actual)`.
    explain: Option<bool>,
    /// F12.
    definition: bool,
    /// Ctrl+Space.
    complete: bool,
    /// Arrow keys while the popup is open.
    up: usize,
    down: usize,
    /// Tab or Enter while the popup is open.
    accept: bool,
    /// Tab with the popup closed: a snippet expands, a tab stop waits, or the indent goes in.
    tab: bool,
    /// Esc while the popup is open.
    dismiss: bool,
}

/// The SQL editor: the buffer being edited plus the selection and completion popup egui holds for it.
pub struct Editor {
    pub text: String,
    /// Read at the start of the frame, so a click on Run cannot take the selection away in the
    /// very frame it runs.
    selection: Option<Range<usize>>,
    /// The cursor egui keeps for the buffer that was shown last no longer describes `text`.
    stale_cursor: bool,
    /// Character index the cursor and the view move to on the next frame.
    reveal: Option<usize>,
    /// The completion popup, while it is open.
    completion: Option<Completion>,
    /// What the empty buffer says, in the language of the engine the tab runs on.
    hint: &'static str,
    /// Whether the engine of the tab can explain a query, so the Explain button is shown.
    explain: bool,
    /// The engine of the tab, whose snippets the editor offers.
    kind: Kind,
    /// The snippets the user wrote, which take the place of the built-in ones of the same name.
    snippets: Arc<Vec<Snippet>>,
    /// Char offsets of the tab stops a Tab still visits after the last expansion.
    stops: Vec<usize>,
    /// Chars in `text` when `stops` last matched it, to move the stops along with what is typed.
    stops_len: usize,
    /// The coloured layout of `text`, kept until the text, the engine, the font or the width changes.
    laid_out: Option<LaidOut>,
    /// How the buffer is drawn and indented, read from the app's preferences every frame.
    prefs: EditorPrefs,
}

impl Editor {
    /// An editor with an empty buffer, no selection and no popup.
    pub fn new() -> Self {
        Self {
            text: String::new(),
            selection: None,
            stale_cursor: false,
            reveal: None,
            completion: None,
            hint: HINT,
            explain: true,
            kind: Kind::default(),
            snippets: Arc::default(),
            stops: Vec::new(),
            stops_len: 0,
            laid_out: None,
            prefs: EditorPrefs::default(),
        }
    }

    /// Lets the empty buffer say what `kind` runs, so a tab on another engine does not ask for SQL.
    pub(crate) fn set_engine(&mut self, kind: Kind) {
        self.kind = kind;
        self.explain = kind.caps().explain;
        self.hint = match kind {
            Kind::Mssql | Kind::Redis => HINT,
            Kind::Elastic | Kind::Pulsar => ES_HINT,
        };
    }

    /// Lets the editor expand and offer the snippets the user wrote next to the built-in ones.
    pub(crate) fn set_snippets(&mut self, snippets: Arc<Vec<Snippet>>) {
        self.snippets = snippets;
    }

    /// Draws and indents the buffer the way the Preferences menu chose: the size of its text, the
    /// line numbers beside it, whether a long line wraps, and what Tab inserts.
    pub(crate) fn set_prefs(&mut self, prefs: EditorPrefs) {
        self.prefs = prefs;
    }

    /// Replace the buffer and forget the selection, so the next run sends the whole new text.
    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.stops.clear();
        self.selection = None;
        self.stale_cursor = true;
        self.completion = None;
    }

    /// Puts the cursor before character `index` of the buffer and scrolls it into view.
    pub fn reveal(&mut self, index: usize) {
        self.reveal = Some(index);
    }

    /// The character the next frame will reveal, if any.
    #[cfg(test)]
    pub(crate) fn revealing(&self) -> Option<usize> {
        self.reveal
    }

    /// Show the editor and the buttons below its bar.
    ///
    /// Cmd/Ctrl+Enter or Run gives [`EditorAction::Run`], Ctrl+L and the Explain button
    /// `Explain { actual: false }`, Ctrl+Shift+L `Explain { actual: true }`, and F12
    /// [`EditorAction::GoToDefinition`] for the identifier at the cursor. Ctrl+Space, or typing a
    /// word character, opens a popup of at most [`LIMIT`] candidates from `catalog` below the
    /// cursor: Up and Down select, Tab and Enter accept one by replacing the word it stands on,
    /// Esc closes it, and typing narrows it. Snippets whose abbreviation starts with the word come
    /// first in it; Tab on a word that is an abbreviation, popup or not, expands it with the cursor on
    /// its first tab stop, and Tab then visits the next stop. Nothing expands inside a string or comment.
    pub fn show(&mut self, ui: &mut egui::Ui, catalog: &[CatalogObject]) -> Option<EditorAction> {
        let id = ui.make_persistent_id(TEXT_ID);
        if self.stale_cursor {
            ui.ctx()
                .data_mut(|data| data.remove::<egui::text_edit::TextEditState>(id));
            self.stale_cursor = false;
            self.completion = None;
        }
        self.selection = egui::text_edit::TextEditState::load(ui.ctx(), id)
            .and_then(|state| state.cursor.char_range())
            .map(|cursor| cursor.primary.index.0..cursor.secondary.index.0);

        let caret = self
            .selection
            .as_ref()
            .filter(|range| range.start == range.end)
            .map(|range| range.start);
        self.follow_stops();
        let prefs = self.prefs;
        let tab_waits = self.completion.is_none()
            && ui.input(|input| input.key_pressed(egui::Key::Tab))
            && caret.is_some();
        let keys = request_keys(ui, self.completion.is_some(), tab_waits);

        let buttons = ui.horizontal(|ui| {
            (
                ui.button("Run").clicked(),
                self.explain && ui.button("Explain").clicked(),
                self.kind == Kind::Mssql && ui.button(PASTE_WITH_BINDS).clicked(),
            )
        });
        let (run_clicked, explain_clicked, paste_clicked) = buttons.inner;

        let font = egui::FontId::monospace(prefs.font_size.points());
        let kind = self.kind;
        let wrap = prefs.wrap;
        let laid_out = &mut self.laid_out;
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
            let pixels_per_point = ui.pixels_per_point();
            let text = text.as_str();
            // a buffer that does not wrap is laid out as wide as its longest line: the scroll area
            // around the editor scrolls to the part that does not fit instead of the line breaking.
            let wrap_width = if wrap { wrap_width } else { f32::INFINITY };
            let held = match laid_out.take() {
                Some(held)
                    if held.kind == kind
                        && held.text == text
                        && held.font == font
                        && held.pixels_per_point == pixels_per_point
                        && held.wrap_width == wrap_width =>
                {
                    held
                }
                other => ui.fonts_mut(|fonts| {
                    lay_out(
                        fonts,
                        other,
                        kind,
                        text,
                        &font,
                        wrap_width,
                        pixels_per_point,
                    )
                }),
            };
            let galley = Arc::clone(&held.galley);
            *laid_out = Some(held);
            galley
        };
        let gutter = prefs
            .line_numbers
            .then(|| gutter_width(ui, &font, self.text.split('\n').count()));
        let (output, gutter_edge) = ui
            .with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                let gutter_edge =
                    gutter.map(|width| ui.allocate_space(egui::vec2(width, 0.0)).1.right());
                let edit = egui::TextEdit::multiline(&mut self.text)
                    .id(id)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(12)
                    .hint_text(self.hint)
                    .layouter(&mut layouter);
                let output = if wrap {
                    edit.show(ui)
                } else {
                    egui::ScrollArea::horizontal()
                        .id_salt(SCROLL_ID)
                        .show(ui, |ui| edit.show(ui))
                        .inner
                };
                (output, gutter_edge)
            })
            .inner;
        if let Some(edge) = gutter_edge {
            paint_line_numbers(ui, edge, &output, &font);
        }

        if let Some(index) = self.reveal.take() {
            let at = egui::text::CCursor::new(index);
            let mut state = output.state.clone();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(at)));
            state.store(ui.ctx(), id);
            let rect = output
                .galley
                .pos_from_cursor(at)
                .translate(output.galley_pos.to_vec2());
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
            ui.memory_mut(|memory| memory.request_focus(id));
        }

        let cursor = output.cursor_range.map_or(0, |range| range.primary.index.0);
        if let Some(laid_out) = &self.laid_out
            && output.cursor_range.is_some()
        {
            paint_bracket_match(ui, &output, laid_out, cursor);
        }
        let (typed_something, typed_word_char) = typed_chars(ui);
        if keys.dismiss {
            self.completion = None;
        }
        let previous = self.completion.take();
        let was_open = previous.is_some();
        let held = previous.as_ref().is_some_and(|previous| previous.held) && !typed_something;
        let (range, mut candidates) = if keys.complete || typed_word_char || was_open {
            complete(&self.text, cursor, catalog, LIMIT)
        } else {
            (cursor..cursor, Vec::new())
        };
        let (snippet_range, snippets) = if keys.complete || typed_word_char || was_open {
            self.snippet_candidates(cursor)
        } else {
            (cursor..cursor, Vec::new())
        };
        let snippet_count = snippets.len();
        if snippet_count > 0 {
            let mut all = snippets;
            all.append(&mut candidates);
            all.truncate(LIMIT);
            candidates = all;
        }
        let mut selected = previous
            .filter(|previous| previous.range == range)
            .map_or(0, |previous| previous.selected);
        selected = (selected + keys.down).min(candidates.len().saturating_sub(1));
        selected = selected.saturating_sub(keys.up);

        let accepted = keys.accept.then(|| candidates.get(selected)).flatten();
        // the popup follows the word under the cursor and closes when a character ends that word;
        // Ctrl+Space holds it up on a word without letters until something is typed.
        let open = output.response.response.has_focus()
            && accepted.is_none()
            && !candidates.is_empty()
            && (keys.complete || typed_word_char || (was_open && (!range.is_empty() || held)));

        let placed = match accepted {
            Some(candidate) if selected < snippet_count => {
                Some(self.expand(snippet_range, &candidate.insert))
            }
            Some(candidate) => Some(apply_candidate(
                &mut self.text,
                range.clone(),
                &candidate.insert,
            )),
            None if keys.tab => caret.and_then(|caret| self.tab(caret)),
            None => None,
        };
        match placed {
            Some(end) => {
                let mut state = output.state;
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::one(
                        egui::text::CCursor::new(end),
                    )));
                state.store(ui.ctx(), id);
            }
            None if open => {
                show_popup(ui, popup_pos(&output, cursor), &candidates, selected);
                self.completion = Some(Completion {
                    range,
                    selected,
                    held: held || keys.complete,
                });
            }
            None => {}
        }

        if paste_clicked {
            return Some(EditorAction::PasteWithBinds);
        }
        request(
            &keys,
            (run_clicked, explain_clicked),
            &self.text,
            self.selection.as_ref(),
            cursor,
        )
    }
}

impl Editor {
    /// The snippet whose abbreviation is the word ending at `caret`: the char range it replaces and
    /// its template.
    fn expansion(&self, caret: usize) -> Option<(Range<usize>, String)> {
        let (range, word) = snippet_word(&self.text, caret)?;
        snippets_for(self.kind, &self.snippets)
            .into_iter()
            .find(|(abbreviation, _)| abbreviation.eq_ignore_ascii_case(&word))
            .map(|(_, template)| (range, template.to_owned()))
    }

    /// The word before `caret` and the popup candidates for the snippets whose abbreviation starts
    /// with it, an exact match first.
    fn snippet_candidates(&self, caret: usize) -> (Range<usize>, Vec<Candidate>) {
        let Some((range, word)) = snippet_word(&self.text, caret) else {
            return (caret..caret, Vec::new());
        };
        let lower = word.to_lowercase();
        let mut found: Vec<(bool, Candidate)> = snippets_for(self.kind, &self.snippets)
            .into_iter()
            .filter(|(abbreviation, _)| abbreviation.to_lowercase().starts_with(&lower))
            .map(|(abbreviation, template)| {
                (
                    abbreviation.eq_ignore_ascii_case(&word),
                    Candidate {
                        label: abbreviation.to_owned(),
                        insert: template.to_owned(),
                        detail: SNIPPET_DETAIL.to_owned(),
                    },
                )
            })
            .collect();
        found.sort_by_key(|(exact, _)| !exact);
        (
            range,
            found.into_iter().map(|(_, candidate)| candidate).collect(),
        )
    }

    /// Replaces `range` with `template` and keeps its tab stops for Tab; the char index of the first.
    fn expand(&mut self, range: Range<usize>, template: &str) -> usize {
        let (text, stops) = parse_template(template);
        let start = range.start;
        let end = apply_candidate(&mut self.text, range, &text);
        let mut stops = stops.into_iter().map(|at| start + at);
        let first = stops.next().unwrap_or(end);
        self.stops = stops.collect();
        self.stops_len = self.text.chars().count();
        first
    }

    /// Tab with the popup closed: expands the abbreviation at `caret`, else moves to the next tab
    /// stop, else indents by the width the Preferences menu chose; the char index the cursor goes to.
    fn tab(&mut self, caret: usize) -> Option<usize> {
        if let Some((range, template)) = self.expansion(caret) {
            return Some(self.expand(range, &template));
        }
        if let Some(stop) = self.stops.first().copied() {
            self.stops.remove(0);
            return Some(stop);
        }
        let indent = " ".repeat(self.prefs.tab_width.spaces());
        Some(apply_candidate(&mut self.text, caret..caret, &indent))
    }

    /// Moves the remaining tab stops by what was typed since they were last in step with the buffer.
    fn follow_stops(&mut self) {
        if self.stops.is_empty() {
            return;
        }
        let length = self.text.chars().count();
        if length != self.stops_len {
            for stop in &mut self.stops {
                *stop = stop.saturating_add_signed(length as isize - self.stops_len as isize);
            }
            self.stops_len = length;
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

/// The one request a frame makes: a plan question, else a run, else a definition. Blank text asks
/// for nothing, and a selection narrows the SQL that goes. Only a frame a trigger answers copies
/// the buffer.
fn request(
    keys: &Keys,
    buttons: (bool, bool),
    text: &str,
    selection: Option<&Range<usize>>,
    cursor: usize,
) -> Option<EditorAction> {
    let (run_clicked, explain_clicked) = buttons;
    if let Some(actual) = keys.explain.or(explain_clicked.then_some(false)) {
        return sql_to_send(text, selection).map(|sql| EditorAction::Explain { sql, actual });
    }
    if keys.run || run_clicked {
        return sql_to_send(text, selection).map(EditorAction::Run);
    }
    if keys.definition {
        return identifier_at(text, cursor)
            .map(|(schema, name)| EditorAction::GoToDefinition { schema, name });
    }
    None
}

/// The SQL a trigger sends, or `None` when there is nothing to send it to.
fn sql_to_send(text: &str, selection: Option<&Range<usize>>) -> Option<String> {
    let sql = sql_to_run(text, selection.cloned());
    (!sql.is_empty()).then(|| sql.to_owned())
}

/// The keys the editor answers, taken before the `TextEdit` sees them. While the popup is open it
/// also takes the keys that move its selection or answer it, so Enter never inserts a newline there.
fn request_keys(ui: &egui::Ui, popup_open: bool, tab_waits: bool) -> Keys {
    ui.input_mut(|input| {
        // most specific first: `consume_shortcut` ignores a Shift it was not told about.
        let explain = if input.consume_shortcut(&shortcut(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::L,
        )) {
            Some(true)
        } else if input.consume_shortcut(&shortcut(egui::Modifiers::COMMAND, egui::Key::L)) {
            Some(false)
        } else {
            None
        };
        let mut keys = Keys {
            explain,
            run: input.consume_shortcut(&shortcut(egui::Modifiers::COMMAND, egui::Key::Enter)),
            definition: input.consume_shortcut(&shortcut(egui::Modifiers::NONE, egui::Key::F12)),
            complete: input.consume_shortcut(&shortcut(egui::Modifiers::CTRL, egui::Key::Space))
                | input.consume_shortcut(&shortcut(egui::Modifiers::ALT, egui::Key::Space)),
            ..Default::default()
        };
        if popup_open {
            keys.up = count_plain_press(input, egui::Key::ArrowUp);
            keys.down = count_plain_press(input, egui::Key::ArrowDown);
            keys.accept = count_plain_press(input, egui::Key::Enter)
                + count_plain_press(input, egui::Key::Tab)
                > 0;
            keys.dismiss = count_plain_press(input, egui::Key::Escape) > 0;
        } else if tab_waits {
            keys.tab = count_plain_press(input, egui::Key::Tab) > 0;
        }
        keys
    })
}

/// A shortcut of one key under one set of modifiers.
fn shortcut(modifiers: egui::Modifiers, key: egui::Key) -> egui::KeyboardShortcut {
    egui::KeyboardShortcut::new(modifiers, key)
}

/// Presses of `key` held with no modifiers, removed from the input. `consume_key` would take
/// Shift+Enter for Enter, which would cost the editor its newline.
fn count_plain_press(input: &mut egui::InputState, key: egui::Key) -> usize {
    let mut presses = 0;
    input.events.retain(|event| {
        let plain = matches!(
            event,
            egui::Event::Key {
                key: event_key,
                modifiers,
                pressed: true,
                ..
            } if *event_key == key && modifiers.is_none()
        );
        presses += usize::from(plain);
        !plain
    });
    presses
}

/// What the keyboard typed this frame: whether anything at all, and whether a character that can
/// start a name was among it. `complete` reads the word such a character starts.
fn typed_chars(ui: &egui::Ui) -> (bool, bool) {
    ui.input(|input| {
        let mut typed = false;
        let mut word = false;
        for event in &input.events {
            if let egui::Event::Text(text) = event {
                typed = true;
                word |= text
                    .chars()
                    .any(|ch| ch.is_alphabetic() || ch == '_' || ch == '#');
            }
        }
        (typed, word)
    })
}

/// `text` with the characters of `range` replaced by `insert`, and the cursor index at the end of
/// what was inserted. Range ends are character indices and may come in any order.
fn apply_candidate(text: &mut String, range: Range<usize>, insert: &str) -> usize {
    let (start, end) = if range.start <= range.end {
        (range.start, range.end)
    } else {
        (range.end, range.start)
    };
    text.replace_range(byte_of_char(text, start)..byte_of_char(text, end), insert);
    start + insert.chars().count()
}

/// Where the popup starts: just below the text cursor, in its column.
fn popup_pos(output: &egui::text_edit::TextEditOutput, cursor: usize) -> egui::Pos2 {
    let cursor_rect = output
        .galley
        .pos_from_cursor(egui::text::CCursor::new(cursor))
        .translate(output.galley_pos.to_vec2() - egui::vec2(output.galley.rect.left(), 0.0));
    egui::pos2(cursor_rect.left(), cursor_rect.bottom() + POPUP_GAP)
}

/// The popup: one row per candidate, the selected one standing out.
fn show_popup(ui: &egui::Ui, pos: egui::Pos2, candidates: &[Candidate], selected: usize) {
    egui::Area::new(ui.make_persistent_id(POPUP_ID))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .constrain(true)
        .show(ui.ctx(), |ui| {
            egui::Frame::menu(ui.style().as_ref())
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    for (index, candidate) in candidates.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if index == selected {
                                ui.strong(candidate.label.as_str());
                            } else {
                                ui.label(candidate.label.as_str());
                            }
                            if !candidate.detail.is_empty() {
                                ui.weak(candidate.detail.as_str());
                            }
                        });
                    }
                });
        });
}

/// The most bytes a bracket search reads before it gives up.
const BRACKET_REACH: usize = 20_000;

/// Width of the wash of a bracket that ends its row, in points.
const WRAPPED_BRACKET_WIDTH: f32 = 8.0;

/// Corner radius of the bracket wash, in points.
const WASH_RADIUS: f32 = 2.0;

/// The brackets that pair up, as (open, close).
const BRACKETS: [(u8, u8); 3] = [(b'(', b')'), (b'[', b']'), (b'{', b'}')];

/// A run of the buffer that is not plain text: its byte range and what it is.
type Span = (Range<usize>, Tone);

/// The colouring and the layout of the buffer, kept while none of what they depend on changes.
struct LaidOut {
    kind: Kind,
    text: String,
    font: egui::FontId,
    pixels_per_point: f32,
    wrap_width: f32,
    spans: Vec<Span>,
    paragraphs: Vec<Paragraph>,
    galley: Arc<egui::Galley>,
}

/// The layout of one line of the buffer, from the byte where it starts.
struct Paragraph {
    start: usize,
    galley: Arc<egui::Galley>,
}

/// What an edit changed in the buffer: the bytes both texts share at the front and at the back.
struct Edit {
    /// Bytes both texts share at the front.
    start: usize,
    /// Where the unshared bytes of the new text end.
    new_end: usize,
    /// New length minus old length.
    delta: isize,
}

impl Edit {
    /// The edit that turns `old` into `new`.
    fn between(old: &str, new: &str) -> Self {
        let (old, new_bytes) = (old.as_bytes(), new.as_bytes());
        let mut start = old
            .iter()
            .zip(new_bytes)
            .take_while(|(left, right)| left == right)
            .count();
        while !new.is_char_boundary(start) {
            start -= 1;
        }
        let room = old.len().min(new_bytes.len()) - start;
        let shared_back = old
            .iter()
            .rev()
            .zip(new_bytes.iter().rev())
            .take(room)
            .take_while(|(left, right)| left == right)
            .count();
        Self {
            start,
            new_end: new_bytes.len() - shared_back,
            delta: new_bytes.len() as isize - old.len() as isize,
        }
    }
}

/// The colouring and layout of `text`, reusing what `held` still holds right: only the lines the
/// edit touched, and those whose colour it changed, are lexed and laid out again.
fn lay_out(
    fonts: &mut egui::epaint::FontsView<'_>,
    held: Option<LaidOut>,
    kind: Kind,
    text: &str,
    font: &egui::FontId,
    wrap_width: f32,
    pixels_per_point: f32,
) -> LaidOut {
    let held = held.filter(|held| {
        held.kind == kind && held.font == *font && held.pixels_per_point == pixels_per_point
    });
    let (spans, dirty, previous) = match held {
        Some(held) if held.wrap_width == wrap_width => {
            let edit = Edit::between(&held.text, text);
            let (spans, dirty) = if kind == Kind::Mssql {
                sql_respan(text, &held.spans, &edit)
            } else {
                (highlight(kind, text), 0..text.len())
            };
            (spans, dirty, Some((held.paragraphs, edit.delta)))
        }
        Some(held) if held.text == text => (held.spans, 0..text.len(), None),
        _ => (highlight(kind, text), 0..text.len(), None),
    };
    let mut paragraphs = Vec::new();
    let mut old_next = None;
    let mut start = 0;
    while start < text.len() {
        let mut end = text[start..].find('\n').map_or(text.len(), |at| start + at);
        if end + 1 == text.len() && text.ends_with('\n') {
            end += 1;
        }
        let old = previous.as_ref().and_then(|(old, delta)| {
            let (found, wanted) = if end < dirty.start {
                (old.get(paragraphs.len()), start)
            } else if start >= dirty.end {
                let wanted = start.checked_add_signed(-*delta)?;
                let at = old_next.unwrap_or_else(|| old.partition_point(|p| p.start < wanted));
                old_next = Some(at + 1);
                (old.get(at), wanted)
            } else {
                return None;
            };
            found.filter(|found| found.start == wanted)
        });
        let galley = old.map_or_else(
            || {
                let first = spans.partition_point(|(range, _)| range.end <= start);
                let last = spans.partition_point(|(range, _)| range.start < end);
                fonts.layout_job(colored_job(
                    &text[start..end],
                    &spans[first..last.max(first)],
                    start,
                    font,
                    wrap_width,
                ))
            },
            |old| Arc::clone(&old.galley),
        );
        paragraphs.push(Paragraph { start, galley });
        start = end + 1;
    }
    let galley = if paragraphs.is_empty() {
        fonts.layout_job(colored_job(text, &spans, 0, font, wrap_width))
    } else {
        let mut job = egui::text::LayoutJob {
            text: text.to_owned(),
            ..Default::default()
        };
        // the rows carry the colours; one section keeps egui from painting the galley as empty.
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(text.len()),
            format: egui::TextFormat::simple(font.clone(), theme::tone_color(Tone::Plain)),
        });
        job.wrap.max_width = if wrap_width.is_finite() {
            wrap_width.round()
        } else {
            wrap_width
        };
        let galleys: Vec<_> = paragraphs.iter().map(|p| Arc::clone(&p.galley)).collect();
        Arc::new(egui::Galley::concat(
            Arc::new(job),
            &galleys,
            pixels_per_point,
        ))
    };
    LaidOut {
        kind,
        text: text.to_owned(),
        font: font.clone(),
        pixels_per_point,
        wrap_width,
        spans,
        paragraphs,
        galley,
    }
}

/// T-SQL words drawn as keywords.
const SQL_KEYWORDS: &[&str] = &[
    "ADD",
    "ALL",
    "ALTER",
    "AND",
    "ANY",
    "AS",
    "ASC",
    "BACKUP",
    "BEGIN",
    "BETWEEN",
    "BREAK",
    "BY",
    "CASE",
    "CATCH",
    "CHECK",
    "CLOSE",
    "CLUSTERED",
    "COLUMN",
    "COMMIT",
    "CONSTRAINT",
    "CONTINUE",
    "CREATE",
    "CROSS",
    "CURSOR",
    "DATABASE",
    "DEALLOCATE",
    "DECLARE",
    "DEFAULT",
    "DELETE",
    "DESC",
    "DISTINCT",
    "DROP",
    "ELSE",
    "END",
    "EXEC",
    "EXECUTE",
    "EXISTS",
    "FETCH",
    "FOREIGN",
    "FROM",
    "FULL",
    "FUNCTION",
    "GO",
    "GOTO",
    "GRANT",
    "GROUP",
    "HAVING",
    "IDENTITY",
    "IF",
    "IN",
    "INDEX",
    "INNER",
    "INSERT",
    "INTERSECT",
    "INTO",
    "IS",
    "JOIN",
    "KEY",
    "LEFT",
    "LIKE",
    "MERGE",
    "NOT",
    "NULL",
    "OFFSET",
    "ON",
    "ONLY",
    "OPEN",
    "OPTION",
    "OR",
    "ORDER",
    "OUTER",
    "OUTPUT",
    "OVER",
    "PARTITION",
    "PERCENT",
    "PIVOT",
    "PRIMARY",
    "PRINT",
    "PROC",
    "PROCEDURE",
    "RAISERROR",
    "REFERENCES",
    "RETURN",
    "REVOKE",
    "RIGHT",
    "ROLLBACK",
    "ROWS",
    "SELECT",
    "SET",
    "TABLE",
    "THEN",
    "THROW",
    "TOP",
    "TRAN",
    "TRANSACTION",
    "TRIGGER",
    "TRUNCATE",
    "TRY",
    "UNION",
    "UNIQUE",
    "UNPIVOT",
    "UPDATE",
    "USE",
    "VALUES",
    "VIEW",
    "WAITFOR",
    "WHEN",
    "WHERE",
    "WHILE",
    "WITH",
];

/// HTTP methods a console request line starts with.
const METHODS: &[&str] = &["GET", "POST", "PUT", "DELETE", "HEAD", "PATCH"];

/// Whether `word` is one of `list`, whatever its case.
fn listed(list: &[&str], word: &str) -> bool {
    list.iter().any(|item| item.eq_ignore_ascii_case(word))
}

/// The runs of `text` that have a colour, in order, for the language `kind` speaks.
fn highlight(kind: Kind, text: &str) -> Vec<Span> {
    match kind {
        Kind::Mssql => sql_spans(text),
        Kind::Redis => redis_spans(text),
        Kind::Elastic | Kind::Pulsar => console_spans(text),
    }
}

/// The layout of `text`, which starts at byte `base` of the buffer, with every one of the `spans`
/// that touch it in its colour and everything between in the plain one.
fn colored_job(
    text: &str,
    spans: &[Span],
    base: usize,
    font: &egui::FontId,
    wrap_width: f32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob {
        text: text.to_owned(),
        ..Default::default()
    };
    job.wrap.max_width = wrap_width;
    let mut section = |range: Range<usize>, tone: Tone| {
        if !range.is_empty() {
            job.sections.push(egui::text::LayoutSection {
                leading_space: 0.0,
                byte_range: egui::text::ByteIndex(range.start)..egui::text::ByteIndex(range.end),
                format: egui::TextFormat::simple(font.clone(), theme::tone_color(tone)),
            });
        }
    };
    let mut end = 0;
    for (range, tone) in spans {
        let from = range.start.saturating_sub(base);
        let to = range.end.saturating_sub(base).min(text.len());
        section(end..from, Tone::Plain);
        section(from..to, *tone);
        end = to;
    }
    section(end..text.len(), Tone::Plain);
    if text.is_empty() {
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.0,
            byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(0),
            format: egui::TextFormat::simple(font.clone(), theme::tone_color(Tone::Plain)),
        });
    }
    job
}

/// Whether `byte` can be part of a T-SQL word; every byte of a non-ASCII character can.
fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'#' | b'$' | b'@') || byte >= 0x80
}

/// The index of the first byte at or after `from` that is one of `breaks`, or the end.
fn line_end(bytes: &[u8], from: usize, breaks: &[u8]) -> usize {
    run_end(bytes, from, |byte| !breaks.contains(&byte))
}

/// The index after the quoted run whose opening quote ends at `from`, where a backslash escapes the
/// next byte; an unclosed run ends at `limit`.
fn escaped_end(bytes: &[u8], from: usize, limit: usize, close: u8) -> usize {
    let mut at = from;
    while at < limit && bytes[at] != close {
        at += if bytes[at] == b'\\' { 2 } else { 1 };
    }
    (at + 1).min(limit)
}

/// The index after the block comment whose `/*` ends at `from`, nested ones included; the end of
/// the buffer when it never closes.
fn block_comment_end(bytes: &[u8], from: usize) -> usize {
    let (mut depth, mut at) = (1, from);
    while at < bytes.len() {
        match bytes[at..] {
            [b'/', b'*', ..] => depth += 1,
            [b'*', b'/', ..] => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return at;
        }
    }
    bytes.len()
}

/// The index after the quoted run whose opening quote ends at `from`, where a doubled `close` stays
/// inside it. An unclosed run ends at the end of the buffer, or at its line when `one_line`.
fn quoted_end(bytes: &[u8], from: usize, close: u8, one_line: bool) -> usize {
    let mut at = from;
    while at < bytes.len() {
        match bytes[at] {
            byte if byte == close && bytes.get(at + 1) == Some(&close) => at += 1,
            byte if byte == close => return at + 1,
            b'\n' if one_line => return at,
            _ => {}
        }
        at += 1;
    }
    bytes.len()
}

/// The index after the run from `from` that `accept` holds for.
fn run_end(bytes: &[u8], from: usize, accept: impl Fn(u8) -> bool) -> usize {
    bytes[from..]
        .iter()
        .position(|&byte| !accept(byte))
        .map_or(bytes.len(), |at| from + at)
}

/// The colour runs of a T-SQL script, tolerant of what is half typed. `sql::lex::tokenize` cannot
/// serve: it drops comments and fails on an unterminated string or comment, and highlighting needs
/// both kept.
fn sql_spans(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    sql_spans_from(text, 0, &mut spans, |_| false);
    spans
}

/// The start of the line that holds byte `at`.
fn start_of_line(bytes: &[u8], at: usize) -> usize {
    bytes[..at]
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |newline| newline + 1)
}

/// The colour runs of a T-SQL script after `edit`, given those of the script before it, and the
/// byte range of the new text that was lexed again. Lexing restarts at the start of the first line
/// the edit touches, or of the run that reaches into it, and stops at the first line start behind
/// the edit that no old run straddles: from there on, text and runs are the old ones, shifted.
fn sql_respan(text: &str, old: &[Span], edit: &Edit) -> (Vec<Span>, Range<usize>) {
    let bytes = text.as_bytes();
    let mut from = start_of_line(bytes, edit.start);
    let mut kept = old.partition_point(|(range, _)| range.end <= from);
    while let Some((range, _)) = old.get(kept).filter(|(range, _)| range.start < from) {
        from = start_of_line(bytes, range.start);
        kept = old.partition_point(|(range, _)| range.end <= from);
    }
    let mut spans = old[..kept].to_vec();
    let straddled = |at: usize| {
        at.checked_add_signed(-edit.delta).is_none_or(|before| {
            let next = old.partition_point(|(range, _)| range.end <= before);
            old.get(next).is_some_and(|(range, _)| range.start < before)
        })
    };
    let synced = sql_spans_from(text, from, &mut spans, |at| {
        at > edit.new_end && bytes[at - 1] == b'\n' && !straddled(at)
    });
    let Some(synced) = synced else {
        return (spans, from..text.len());
    };
    let before = synced.saturating_add_signed(-edit.delta);
    let tail = old.partition_point(|(range, _)| range.start < before);
    spans.extend(old[tail..].iter().map(|(range, tone)| {
        (
            range.start.saturating_add_signed(edit.delta)
                ..range.end.saturating_add_signed(edit.delta),
            *tone,
        )
    }));
    (spans, from..synced)
}

/// Lexes `text` from byte `from`, which is outside any run, into `spans`, until `stop` holds at the
/// start of a token; returns where it stopped, or `None` at the end of the text.
fn sql_spans_from(
    text: &str,
    from: usize,
    spans: &mut Vec<Span>,
    stop: impl Fn(usize) -> bool,
) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut at = from;
    while at < bytes.len() {
        if stop(at) {
            return Some(at);
        }
        let start = at;
        let next = bytes.get(at + 1).copied();
        let tone = match bytes[at] {
            b'-' if next == Some(b'-') => {
                at = line_end(bytes, at, b"\n\r");
                Tone::Comment
            }
            b'/' if next == Some(b'*') => {
                at = block_comment_end(bytes, at + 2);
                Tone::Comment
            }
            b'\'' => {
                at = quoted_end(bytes, at + 1, b'\'', false);
                Tone::Str
            }
            b'N' | b'n' if next == Some(b'\'') => {
                at = quoted_end(bytes, at + 2, b'\'', false);
                Tone::Str
            }
            b'[' => {
                at = quoted_end(bytes, at + 1, b']', true);
                Tone::Ident
            }
            b'"' => {
                at = quoted_end(bytes, at + 1, b'"', true);
                Tone::Ident
            }
            b'@' => {
                at = run_end(bytes, at + 1, is_word_byte);
                Tone::Variable
            }
            b'0'..=b'9' => {
                at = run_end(bytes, at, |byte| {
                    byte.is_ascii_alphanumeric() || byte == b'.'
                });
                Tone::Number
            }
            byte if is_word_byte(byte) => {
                at = run_end(bytes, at, is_word_byte);
                if listed(SQL_KEYWORDS, &text[start..at]) {
                    Tone::Keyword
                } else {
                    Tone::Plain
                }
            }
            _ => {
                at += 1;
                Tone::Plain
            }
        };
        if tone != Tone::Plain {
            spans.push((start..at, tone));
        }
    }
    None
}

/// The index of the line break that ends the line starting at `from`, or the end of the buffer.
fn newline_after(bytes: &[u8], from: usize) -> usize {
    line_end(bytes, from, b"\n")
}

/// The colour runs of redis-cli lines: the command, quoted arguments and numbers.
fn redis_spans(text: &str) -> Vec<Span> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut line_start = 0;
    while line_start < bytes.len() {
        let end = newline_after(bytes, line_start);
        let mut at = line_start;
        let mut first = true;
        while at < end {
            if bytes[at].is_ascii_whitespace() {
                at += 1;
                continue;
            }
            let start = at;
            let tone = match bytes[at] {
                quote @ (b'"' | b'\'') => {
                    at = escaped_end(bytes, at + 1, end, quote);
                    Tone::Str
                }
                _ => {
                    at = run_end(&bytes[..end], at, |byte| !byte.is_ascii_whitespace());
                    if first {
                        Tone::Keyword
                    } else if text[start..at].parse::<f64>().is_ok() {
                        Tone::Number
                    } else {
                        Tone::Plain
                    }
                }
            };
            first = false;
            if tone != Tone::Plain {
                spans.push((start..at, tone));
            }
        }
        line_start = end + 1;
    }
    spans
}

/// The method that opens the console request `line`, if it is one.
fn request_method(line: &str) -> Option<&'static str> {
    METHODS.iter().copied().find(|method| {
        line.get(..method.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(method))
            && line[method.len()..]
                .chars()
                .next()
                .is_none_or(char::is_whitespace)
    })
}

/// The colour runs of an Elasticsearch console: request lines, `#` and `//` comments and the JSON
/// bodies, whose `"""` literals may span lines.
fn console_spans(text: &str) -> Vec<Span> {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut literal = false;
    let mut line_start = 0;
    while line_start < bytes.len() {
        let end = newline_after(bytes, line_start);
        let line = &text[line_start..end];
        let indent = line.len() - line.trim_start().len();
        let body = line[indent..].trim_end();
        let at = line_start + indent;
        if literal {
            literal = json_spans(&text[..end], line_start, true, &mut spans);
        } else if body.starts_with('#') || body.starts_with("//") {
            spans.push((at..at + body.len(), Tone::Comment));
        } else if let Some(method) = request_method(body) {
            spans.push((at..at + method.len(), Tone::Keyword));
            let path = body[method.len()..].trim_start();
            if !path.is_empty() {
                let from = at + body.len() - path.len();
                spans.push((from..from + path.len(), Tone::Variable));
            }
        } else {
            literal = json_spans(&text[..end], line_start, false, &mut spans);
        }
        line_start = end + 1;
    }
    spans
}

/// Pushes the colour runs of the JSON on the last line of `text`, which starts at `from`; `inside`
/// says the line starts inside a `"""` literal. Returns whether the line ends inside one.
fn json_spans(text: &str, from: usize, inside: bool, spans: &mut Vec<Span>) -> bool {
    let bytes = text.as_bytes();
    let mut at = from;
    if inside {
        match text[at..].find("\"\"\"") {
            Some(close) => {
                spans.push((at..at + close + 3, Tone::Str));
                at += close + 3;
            }
            None => {
                spans.push((at..bytes.len(), Tone::Str));
                return true;
            }
        }
    }
    while at < bytes.len() {
        let start = at;
        match bytes[at] {
            b'"' if text[at..].starts_with("\"\"\"") => match text[at + 3..].find("\"\"\"") {
                Some(close) => {
                    at += close + 6;
                    spans.push((start..at, Tone::Str));
                }
                None => {
                    spans.push((start..bytes.len(), Tone::Str));
                    return true;
                }
            },
            b'"' => {
                at = escaped_end(bytes, at + 1, bytes.len(), b'"');
                let key = text[at..].trim_start().starts_with(':');
                spans.push((start..at, if key { Tone::Key } else { Tone::Str }));
            }
            b'-' | b'0'..=b'9' => {
                at = run_end(bytes, at + 1, |byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'+' | b'-')
                });
                spans.push((start..at, Tone::Number));
            }
            byte if byte.is_ascii_alphabetic() => {
                at = run_end(bytes, at, |byte| byte.is_ascii_alphabetic());
                if matches!(&text[start..at], "true" | "false" | "null") {
                    spans.push((start..at, Tone::Keyword));
                }
            }
            _ => at += 1,
        }
    }
    false
}

/// What `spans` say the byte at `at` is.
fn tone_at(spans: &[Span], at: usize) -> Tone {
    let after = spans.partition_point(|(range, _)| range.end <= at);
    spans
        .get(after)
        .filter(|(range, _)| range.start <= at)
        .map_or(Tone::Plain, |(_, tone)| *tone)
}

/// Whether `byte` is a bracket.
fn is_bracket(byte: u8) -> bool {
    BRACKETS
        .iter()
        .any(|&(open, close)| byte == open || byte == close)
}

/// The byte indices of the bracket next to the caret at byte `caret` and of the one it pairs with.
/// The bracket before the caret wins over the one after it; brackets inside strings, quoted names
/// and comments do not count.
fn matching_bracket(text: &str, spans: &[Span], caret: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let counts = |at: usize| {
        !matches!(
            tone_at(spans, at),
            Tone::Str | Tone::Comment | Tone::Ident | Tone::Key
        )
    };
    [caret.checked_sub(1), Some(caret)]
        .into_iter()
        .flatten()
        .filter(|&at| at < bytes.len() && is_bracket(bytes[at]) && counts(at))
        .find_map(|at| {
            let (open, close) = *BRACKETS
                .iter()
                .find(|(open, close)| *open == bytes[at] || *close == bytes[at])?;
            let forward = bytes[at] == open;
            let (same, other) = if forward {
                (open, close)
            } else {
                (close, open)
            };
            let mut depth = 0usize;
            let mut cursor = at;
            for _ in 0..BRACKET_REACH {
                let byte = bytes[cursor];
                if (byte == same || byte == other) && counts(cursor) {
                    if byte == same {
                        depth += 1;
                    } else {
                        depth -= 1;
                        if depth == 0 {
                            return Some((at, cursor));
                        }
                    }
                }
                cursor = if forward {
                    cursor + 1
                } else {
                    cursor.checked_sub(1)?
                };
                if cursor >= bytes.len() {
                    return None;
                }
            }
            None
        })
}

/// Width of the gutter beside a buffer of `lines` lines: the largest number it has to hold, in the
/// editor's own font, plus the air between a number and the line it numbers.
fn gutter_width(ui: &egui::Ui, font: &egui::FontId, lines: usize) -> f32 {
    text_width(ui, font, &lines.max(1).to_string()) + GUTTER_GAP
}

/// Paints the line numbers in the gutter: one per line of the buffer, on the first visual row of
/// that line, so a line the editor wrapped keeps a single number. Only the lines the editor shows
/// are painted: a buffer taller than the editor is clipped, and a number per line of it would be a
/// shape per line the user cannot see.
fn paint_line_numbers(
    ui: &egui::Ui,
    gutter_edge: f32,
    output: &egui::text_edit::TextEditOutput,
    font: &egui::FontId,
) {
    let color = ui.visuals().weak_text_color();
    // the editor's panel is a fixed height and the buffer grows past it: what falls outside the
    // panel is never seen, so its number is never painted either.
    let visible = ui.clip_rect();
    let mut line = 0usize;
    let mut first_row = true;
    for placed in &output.galley.rows {
        if first_row {
            line += 1;
            let row = placed
                .rect()
                .translate(output.galley_pos.to_vec2())
                .expand(0.5);
            if row.intersects(visible) {
                ui.painter().text(
                    egui::pos2(gutter_edge, row.center().y),
                    egui::Align2::RIGHT_CENTER,
                    line.to_string(),
                    font.clone(),
                    color,
                );
            }
        }
        first_row = placed.ends_with_newline;
    }
}

/// Washes the bracket next to the caret and the one it pairs with.
fn paint_bracket_match(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    laid_out: &LaidOut,
    cursor: usize,
) {
    let text = laid_out.text.as_str();
    if text != output.galley.text() {
        return;
    }
    let caret = byte_of_char(text, cursor);
    let Some((first, second)) = matching_bracket(text, &laid_out.spans, caret) else {
        return;
    };
    for byte in [first, second] {
        let index = text[..byte].chars().count();
        let from = output
            .galley
            .pos_from_cursor(egui::text::CCursor::new(index));
        let to = output
            .galley
            .pos_from_cursor(egui::text::CCursor::new(index + 1));
        let right = if to.min.y == from.min.y {
            to.min.x
        } else {
            from.min.x + WRAPPED_BRACKET_WIDTH
        };
        let rect = egui::Rect::from_min_max(from.min, egui::pos2(right, from.max.y))
            .translate(output.galley_pos.to_vec2());
        ui.painter()
            .rect_filled(rect, WASH_RADIUS, theme::bracket_fill());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::catalog::{Item, ObjectKind};
    use crate::store::settings::TabWidth;

    /// A candidate is shown by its label, which is not always what accepting inserts.
    fn label(name: &str) -> String {
        format!("dbo.{name}")
    }

    fn object(
        schema: &str,
        name: &str,
        kind: ObjectKind,
        columns: &[(&str, &str)],
    ) -> CatalogObject {
        CatalogObject {
            schema: schema.into(),
            name: name.into(),
            kind,
            columns: columns
                .iter()
                .map(|(name, detail)| Item {
                    name: (*name).into(),
                    detail: (*detail).into(),
                })
                .collect(),
        }
    }

    fn catalog() -> Vec<CatalogObject> {
        vec![
            object(
                "dbo",
                "orders",
                ObjectKind::Table,
                &[("order_id", "int"), ("note", "nvarchar(200)")],
            ),
            object("sales", "lines", ObjectKind::Table, &[("line_id", "int")]),
            object("reporting", "total_orders", ObjectKind::Procedure, &[]),
        ]
    }

    /// A catalog whose objects all start with `obj`, to count the candidates shown.
    fn many_objects() -> Vec<CatalogObject> {
        (b'a'..=b'c')
            .flat_map(|first| (b'a'..=b'j').map(move |second| (first, second)))
            .map(|(first, second)| {
                object(
                    "dbo",
                    &format!("obj{}{}", first as char, second as char),
                    ObjectKind::Table,
                    &[],
                )
            })
            .collect()
    }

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

    // without a trigger the editor asks for nothing.
    #[test]
    fn no_trigger_asks_for_nothing() {
        assert_eq!(
            request(&Keys::default(), (false, false), "SELECT 1", None, 0),
            None
        );
    }

    // a trigger on blank text asks for nothing: an empty run or an empty plan question would reach
    // the DB thread.
    #[test]
    fn blank_text_asks_for_nothing() {
        let run = Keys {
            run: true,
            ..Default::default()
        };
        assert_eq!(request(&run, (false, false), "   \n ", None, 0), None);
        let explain = Keys {
            explain: Some(false),
            ..Default::default()
        };
        assert_eq!(
            request(
                &explain,
                (false, false),
                "SELECT 1;\n   \nGO",
                Some(&(9..14)),
                0
            ),
            None
        );
    }

    // a selection narrows what a run and what a plan question send.
    #[test]
    fn a_selection_narrows_the_request() {
        let run = Keys {
            run: true,
            ..Default::default()
        };
        assert_eq!(
            request(
                &run,
                (false, false),
                "SELECT 1\nSELECT 2",
                Some(&(9..17)),
                0
            ),
            Some(EditorAction::Run("SELECT 2".to_owned()))
        );
        let explain = Keys {
            explain: Some(true),
            ..Default::default()
        };
        assert_eq!(
            request(
                &explain,
                (false, false),
                "SELECT 1\nSELECT 2",
                Some(&(9..17)),
                0
            ),
            Some(EditorAction::Explain {
                sql: "SELECT 2".to_owned(),
                actual: true
            })
        );
    }

    // a frame answers one thing: the plan question wins over the run, and a definition comes last.
    #[test]
    fn one_frame_asks_for_one_thing() {
        let both = Keys {
            run: true,
            explain: Some(false),
            ..Default::default()
        };
        assert_eq!(
            request(&both, (false, false), "SELECT 1", None, 0),
            Some(EditorAction::Explain {
                sql: "SELECT 1".to_owned(),
                actual: false
            })
        );
        let run_and_definition = Keys {
            run: true,
            definition: true,
            ..Default::default()
        };
        assert_eq!(
            request(
                &run_and_definition,
                (false, false),
                "SELECT * FROM orders",
                None,
                18
            ),
            Some(EditorAction::Run("SELECT * FROM orders".to_owned()))
        );
    }

    // the range counts characters: byte offsets would cut the wrong text after é.
    #[test]
    fn apply_candidate_replaces_characters_not_bytes() {
        let mut text = "SELECT 'héllo' FROM w".to_owned();
        let cursor = apply_candidate(&mut text, 20..21, "[ware]");
        assert_eq!(text, "SELECT 'héllo' FROM [ware]");
        assert_eq!(cursor, 26);
    }

    // the ends of the range may come in any order: primary..secondary can be reversed.
    #[test]
    fn apply_candidate_takes_a_reversed_range() {
        let (primary, secondary) = (9, 7);
        let mut text = "SELECT 12".to_owned();
        let cursor = apply_candidate(&mut text, primary..secondary, "x");
        assert_eq!(text, "SELECT x");
        assert_eq!(cursor, 8);
    }

    // both ends clamp: an unchecked one panics on a non-char boundary past the end.
    #[test]
    fn apply_candidate_clamps_a_range_past_the_end() {
        let mut text = "SELECT é".to_owned();
        let cursor = apply_candidate(&mut text, 8..12, "1");
        assert_eq!(text, "SELECT é1");
        assert_eq!(cursor, 9);
    }

    // an empty range inserts without eating a character, and the cursor lands behind it.
    #[test]
    fn apply_candidate_inserts_on_an_empty_range() {
        let mut text = "SELECT ".to_owned();
        let cursor = apply_candidate(&mut text, 7..7, "1");
        assert_eq!(text, "SELECT 1");
        assert_eq!(cursor, 8);
    }

    /// One frame of the editor: what it asked for, and the shapes it drew.
    fn show(
        editor: &mut Editor,
        ctx: &egui::Context,
        catalog: &[CatalogObject],
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<EditorAction>, Vec<egui::epaint::ClippedShape>) {
        let input = egui::RawInput {
            events: events.into_iter().collect(),
            screen_rect: Some(egui::Rect::from_min_max(
                egui::pos2(0.0, 0.0),
                egui::pos2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut asked = None;
        let mut output = ctx.run_ui(input, |ui| asked = editor.show(ui, catalog));
        output.textures_delta.clear();
        (asked, output.shapes)
    }

    /// A frame with nothing pressed. egui lays out the text of a `TextEdit` before the events of a
    /// frame reach it, so what a frame changed is only on screen in the frame after it.
    fn settle(
        editor: &mut Editor,
        ctx: &egui::Context,
        catalog: &[CatalogObject],
    ) -> Vec<egui::epaint::ClippedShape> {
        show(editor, ctx, catalog, []).1
    }

    /// A frame with no events: the corner where this editor starts drawing, Run button first.
    fn top_left(editor: &mut Editor, ctx: &egui::Context) -> egui::Pos2 {
        let mut top = egui::Pos2::ZERO;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            top = ui.cursor().min;
            editor.show(ui, &[]);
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

    /// Press and release at `pos`: one click on whatever is drawn there.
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

    /// Types `text` one character at a time, the way a keyboard does.
    fn typed(text: &str) -> Vec<egui::Event> {
        text.chars()
            .map(|ch| egui::Event::Text(ch.to_string()))
            .collect()
    }

    /// Where a click reaches the first character of the buffer: the editor paints a gutter beside
    /// its text, so its own left edge is not where the text starts.
    fn text_start(editor: &mut Editor, ctx: &egui::Context) -> egui::Pos2 {
        let shapes = settle(editor, ctx, &[]);
        let wanted = match editor.text.is_empty() {
            true => editor.hint.to_owned(),
            false => editor.text.clone(),
        };
        let rect = rect_of(&shapes, &wanted)
            .unwrap_or_else(|| panic!("{wanted} is drawn in the editor: {:?}", drawn(&shapes)));
        rect.left_top() + egui::vec2(1.0, 1.0)
    }

    /// Focuses the editor, types `text` into it and settles: the cursor ends behind the last
    /// character and the shapes are the ones on screen.
    fn focus_and_type(
        editor: &mut Editor,
        ctx: &egui::Context,
        catalog: &[CatalogObject],
        text: &str,
    ) -> Vec<egui::epaint::ClippedShape> {
        let at = text_start(editor, ctx);
        show(editor, ctx, catalog, click(at));
        show(editor, ctx, catalog, typed(text));
        settle(editor, ctx, catalog)
    }

    fn drew(shapes: &[egui::epaint::ClippedShape], text: &str) -> bool {
        shapes.iter().any(|clipped| {
            matches!(
                &clipped.shape,
                egui::Shape::Text(shape) if shape.galley.text() == text
            )
        })
    }

    /// Where a drawn piece of text landed, by its exact galley text.
    fn rect_of(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<egui::Rect> {
        shapes.iter().find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(clipped.shape.visual_bounding_rect())
            }
            _ => None,
        })
    }

    /// The text on screen, to name what a popup assertion did not find.
    fn drawn(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) => Some(shape.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// The candidates of the popup on screen, in the order they are drawn.
    fn shown(shapes: &[egui::epaint::ClippedShape], catalog: &[CatalogObject]) -> Vec<String> {
        catalog
            .iter()
            .filter(|object| drew(shapes, &format!("{}.{}", object.schema, object.name)))
            .map(|object| object.name.clone())
            .collect()
    }

    // the run shortcut follows the platform: Cmd on macOS, Ctrl elsewhere; a bare Ctrl or Alt is not it.
    #[test]
    fn command_enter_runs() {
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let (asked, _) = show(
            &mut editor,
            &egui::Context::default(),
            &[],
            [enter(egui::Modifiers::COMMAND)],
        );
        assert_eq!(asked, Some(EditorAction::Run("SELECT 1".to_owned())));

        let (asked, _) = show(
            &mut editor,
            &egui::Context::default(),
            &[],
            [enter(egui::Modifiers::ALT)],
        );
        assert_eq!(asked, None);
    }

    // a selection runs on its own, through the shortcut and through the Run button.
    #[test]
    fn a_selection_runs_whichever_trigger_is_used() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.text = "SELECT 1\nSELECT 2".to_owned();
        let top = top_left(&mut editor, &ctx);
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &[], click(at));
        show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::ArrowDown, egui::Modifiers::SHIFT)],
        );
        assert_eq!(
            show(&mut editor, &ctx, &[], [enter(egui::Modifiers::COMMAND)]).0,
            Some(EditorAction::Run("SELECT 1".to_owned()))
        );
        assert_eq!(
            show(&mut editor, &ctx, &[], click(top + egui::vec2(4.0, 4.0))).0,
            Some(EditorAction::Run("SELECT 1".to_owned()))
        );
    }

    // a load while the editor is focused drops the cursor egui remembers for the old buffer.
    #[test]
    fn set_text_loads_the_whole_buffer() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &[], click(at));
        show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::A, egui::Modifiers::COMMAND)],
        );
        editor.set_text("SELECT 1234567890".to_owned());
        assert_eq!(
            show(&mut editor, &ctx, &[], [enter(egui::Modifiers::COMMAND)]).0,
            Some(EditorAction::Run("SELECT 1234567890".to_owned()))
        );
    }

    // a blank buffer must not reach the DB thread; the shortcut half of that is
    // a_press_on_blank_text_is_no_request, this checks the Run button is wired the same.
    #[test]
    fn a_blank_buffer_runs_nothing() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let top = top_left(&mut editor, &ctx);
        let (asked, _) = show(&mut editor, &ctx, &[], click(top + egui::vec2(4.0, 4.0)));
        assert_eq!(asked, None);

        let mut editor = Editor::new();
        let (asked, _) = show(
            &mut editor,
            &egui::Context::default(),
            &[],
            [enter(egui::Modifiers::COMMAND)],
        );
        assert_eq!(asked, None);
    }

    // an empty editor says how to run it.
    #[test]
    fn an_empty_editor_shows_the_hint() {
        let mut editor = Editor::new();
        let (_, shapes) = show(&mut editor, &egui::Context::default(), &[], []);
        assert!(drew(&shapes, "SQL — Cmd/Ctrl+Enter or Run"));
    }

    // an Elasticsearch tab hinted for SQL sends the user typing a SELECT the cluster cannot run.
    #[test]
    fn an_empty_elasticsearch_editor_hints_a_console_request() {
        let mut editor = Editor::new();
        editor.set_engine(Kind::Elastic);
        let (_, shapes) = show(&mut editor, &egui::Context::default(), &[], []);
        assert!(drew(&shapes, "GET /index/_search — Cmd/Ctrl+Enter or Run"));
    }

    // an Explain button on a tab whose engine has no plan offers a click that can only fail, and one
    // missing on SQL Server (also after another engine) takes the plan away.
    #[test]
    fn the_explain_button_follows_the_capability_of_the_engine() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        for kind in [Kind::Elastic, Kind::Redis, Kind::Mssql] {
            editor.set_engine(kind);
            let shapes = settle(&mut editor, &ctx, &[]);
            assert_eq!(
                rect_of(&shapes, "Explain").is_some(),
                kind.caps().explain,
                "{kind:?}"
            );
        }
    }

    // Ctrl+Shift+L must be matched before Ctrl+L, or the actual plan asks for the estimate.
    #[test]
    fn ctrl_l_asks_for_the_plan_and_ctrl_shift_l_for_the_actual_one() {
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let (asked, _) = show(
            &mut editor,
            &egui::Context::default(),
            &[],
            [key(egui::Key::L, egui::Modifiers::COMMAND)],
        );
        assert_eq!(
            asked,
            Some(EditorAction::Explain {
                sql: "SELECT 1".to_owned(),
                actual: false
            })
        );

        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let (asked, _) = show(
            &mut editor,
            &egui::Context::default(),
            &[],
            [key(
                egui::Key::L,
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            )],
        );
        assert_eq!(
            asked,
            Some(EditorAction::Explain {
                sql: "SELECT 1".to_owned(),
                actual: true
            })
        );
    }

    // the Explain button is the mouse way to the same plan request.
    #[test]
    fn the_explain_button_asks_for_the_plan() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.text = "SELECT 1".to_owned();
        let shapes = settle(&mut editor, &ctx, &[]);
        let explain = rect_of(&shapes, "Explain").expect("an Explain button");
        let (asked, _) = show(&mut editor, &ctx, &[], click(explain.center()));
        assert_eq!(
            asked,
            Some(EditorAction::Explain {
                sql: "SELECT 1".to_owned(),
                actual: false
            })
        );
    }

    // F12 answers with the identifier the cursor stands on, not with the whole buffer.
    #[test]
    fn f12_asks_for_the_definition_at_the_cursor() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &[], "SELECT * FROM dbo.orders");
        let (asked, _) = show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::F12, egui::Modifiers::NONE)],
        );
        assert_eq!(
            asked,
            Some(EditorAction::GoToDefinition {
                schema: Some("dbo".to_owned()),
                name: "orders".to_owned()
            })
        );
    }

    // The cursor moves to the revealed character: left at the start of a loaded buffer, a definition
    // opened from a search would not show where the text matched.
    #[test]
    fn reveal_puts_the_cursor_at_the_character() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_text("SELECT * FROM dbo.orders".to_owned());
        editor.reveal(14);
        show(&mut editor, &ctx, &[], []);
        show(&mut editor, &ctx, &[], []);
        let (asked, _) = show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::F12, egui::Modifiers::NONE)],
        );
        assert_eq!(
            asked,
            Some(EditorAction::GoToDefinition {
                schema: Some("dbo".to_owned()),
                name: "orders".to_owned()
            })
        );
    }

    // F12 with the cursor on nothing asks for nothing: there is no object to open.
    #[test]
    fn f12_without_an_identifier_asks_for_nothing() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &[], "SELECT ");
        let (asked, _) = show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::F12, egui::Modifiers::NONE)],
        );
        assert_eq!(asked, None);
    }

    // typing a word character is what opens the popup, and it belongs below the text so it does not
    // cover what the user is looking at.
    #[test]
    fn typing_a_word_character_opens_the_popup_below_the_text() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let shapes = focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");
        assert_eq!(shown(&shapes, &catalog()), ["orders"]);

        let typed_line = rect_of(&shapes, "SELECT * FROM ord").expect("the typed SQL");
        let candidate = rect_of(&shapes, &label("orders")).expect("the first candidate");
        assert!(
            candidate.min.y >= typed_line.max.y,
            "the popup belongs below the text: {candidate:?} vs {typed_line:?}"
        );
        assert!(
            candidate.min.x > typed_line.min.x,
            "the popup belongs at the column of the cursor: {candidate:?} vs {typed_line:?}"
        );
    }

    // Ctrl+Space opens the popup where typing cannot: the cursor stands behind a space, so there
    // is no word to have typed.
    #[test]
    fn ctrl_space_opens_the_popup_on_an_empty_word() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &catalog(), click(at));
        editor.set_text("SELECT * FROM ".to_owned());
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert!(
            shown(&shapes, &catalog()).is_empty(),
            "{:?}",
            drawn(&shapes)
        );

        show(
            &mut editor,
            &ctx,
            &catalog(),
            [key(egui::Key::Space, egui::Modifiers::CTRL)],
        );
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert_eq!(shown(&shapes, &catalog()), ["orders", "lines"]);
    }

    // Ctrl+Space is the macOS input-source switch, so Alt+Space must open the completion too.
    #[test]
    fn alt_space_opens_the_completion() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &catalog(), click(at));
        editor.set_text("SELECT * FROM ".to_owned());
        show(
            &mut editor,
            &ctx,
            &catalog(),
            [key(egui::Key::Space, egui::Modifiers::ALT)],
        );
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert_eq!(shown(&shapes, &catalog()), ["orders", "lines"]);
    }

    // what Ctrl+Space holds up, typing closes again: Enter after that is the newline, not a candidate.
    #[test]
    fn typing_ends_the_hold_of_ctrl_space() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &catalog(), click(at));
        editor.set_text("SELECT * FROM ".to_owned());
        show(
            &mut editor,
            &ctx,
            &catalog(),
            [key(egui::Key::Space, egui::Modifiers::CTRL)],
        );
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert_eq!(shown(&shapes, &catalog()), ["orders", "lines"]);

        show(&mut editor, &ctx, &catalog(), typed(" "));
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert!(
            shown(&shapes, &catalog()).is_empty(),
            "{:?}",
            drawn(&shapes)
        );

        show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::NONE)],
        );
        assert_eq!(editor.text, "SELECT * FROM  \n");
    }

    // the popup lists a screenful, not every object of a big catalog.
    #[test]
    fn the_popup_lists_at_most_twelve_candidates() {
        let catalog = many_objects();
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let shapes = focus_and_type(&mut editor, &ctx, &catalog, "SELECT * FROM obj");
        assert_eq!(shown(&shapes, &catalog).len(), LIMIT);
    }

    // Enter with the popup open belongs to the popup: it replaces the word it stands on and must
    // not also insert the newline the editor would have taken.
    #[test]
    fn enter_accepts_the_candidate_instead_of_a_newline() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");

        let (asked, _) = show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::NONE)],
        );
        assert_eq!(asked, None, "accepting is not a run");
        assert_eq!(editor.text, "SELECT * FROM [orders]");
    }

    // Down and Up move the selection, and Tab accepts the candidate that stands out.
    #[test]
    fn arrow_keys_move_the_selection_and_tab_accepts() {
        let catalog = many_objects();
        let (_, candidates) = complete("SELECT * FROM obj", 17, &catalog, LIMIT);
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog, "SELECT * FROM obj");

        for arrow in [
            egui::Key::ArrowDown,
            egui::Key::ArrowDown,
            egui::Key::ArrowUp,
        ] {
            show(
                &mut editor,
                &ctx,
                &catalog,
                [key(arrow, egui::Modifiers::NONE)],
            );
        }
        show(
            &mut editor,
            &ctx,
            &catalog,
            [key(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        assert!(
            editor.text.ends_with(&candidates[1].insert),
            "{}",
            editor.text
        );
    }

    // Down past the last candidate must not run off the list: an unchecked index panics, a wrapped
    // one accepts something the user never selected.
    #[test]
    fn the_selection_stops_at_the_end_of_the_list() {
        let catalog = many_objects();
        let (_, candidates) = complete("SELECT * FROM obj", 17, &catalog, LIMIT);
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog, "SELECT * FROM obj");

        for _ in 0..20 {
            show(
                &mut editor,
                &ctx,
                &catalog,
                [key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
            );
        }
        show(&mut editor, &ctx, &catalog, [enter(egui::Modifiers::NONE)]);
        assert_eq!(candidates.len(), LIMIT);
        assert!(
            editor.text.ends_with(&candidates[LIMIT - 1].insert),
            "{}",
            editor.text
        );
    }

    // the cursor must land behind the inserted text: at its start the next letter splits it.
    #[test]
    fn accepting_leaves_the_cursor_behind_the_inserted_text() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");
        show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::NONE)],
        );

        show(&mut editor, &ctx, &catalog(), typed(" WHERE"));
        assert_eq!(editor.text, "SELECT * FROM [orders] WHERE");
    }

    // the popup follows what is typed: candidates for the shorter old word are useless.
    #[test]
    fn typing_narrows_the_candidates() {
        let catalog = many_objects();
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let shapes = focus_and_type(&mut editor, &ctx, &catalog, "SELECT * FROM obj");
        let names = shown(&shapes, &catalog);
        assert_eq!(names.len(), LIMIT, "{names:?}");

        show(&mut editor, &ctx, &catalog, typed("a"));
        let shapes = settle(&mut editor, &ctx, &catalog);
        let names = shown(&shapes, &catalog);
        assert_eq!(names.len(), 10, "{names:?}");
        assert!(!names.contains(&"objba".to_owned()), "{names:?}");
    }

    // Esc closes the popup: the candidates are off the screen again.
    #[test]
    fn escape_closes_the_popup() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");

        show(
            &mut editor,
            &ctx,
            &catalog(),
            [key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert!(!drew(&shapes, &label("orders")), "{:?}", drawn(&shapes));
    }

    // a character that cannot be part of a name ends the word: the popup is gone and Enter is the
    // editor's newline again.
    #[test]
    fn typing_a_space_closes_the_popup() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");

        show(&mut editor, &ctx, &catalog(), typed(" "));
        let shapes = settle(&mut editor, &ctx, &catalog());
        assert!(!drew(&shapes, &label("orders")), "{:?}", drawn(&shapes));

        show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::NONE)],
        );
        assert_eq!(editor.text, "SELECT * FROM ord \n");
    }

    // Shift+Enter is a newline even with the popup open: a consume that ignores the Shift accepts a
    // candidate instead of the line break the user asked for.
    #[test]
    fn shift_enter_writes_a_newline_with_the_popup_open() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &catalog(), "SELECT * FROM ord");

        show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::SHIFT)],
        );
        assert_eq!(editor.text, "SELECT * FROM ord\n");
    }

    // an operator and a digit end the word: what was typed is not a name, so Enter is the newline
    // the user meant and not a candidate.
    #[test]
    fn a_character_that_ends_the_word_closes_the_popup() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let shapes = focus_and_type(
            &mut editor,
            &ctx,
            &catalog(),
            "SELECT * FROM orders WHERE note = ",
        );
        assert!(!drew(&shapes, "order_id"), "{:?}", drawn(&shapes));

        show(&mut editor, &ctx, &catalog(), typed("1"));
        show(
            &mut editor,
            &ctx,
            &catalog(),
            [enter(egui::Modifiers::NONE)],
        );
        assert_eq!(editor.text, "SELECT * FROM orders WHERE note = 1\n");
    }

    fn tab() -> [egui::Event; 1] {
        [key(egui::Key::Tab, egui::Modifiers::NONE)]
    }

    /// A frame with the popup off after typing `text`: Esc closes it.
    fn type_and_dismiss(editor: &mut Editor, ctx: &egui::Context, text: &str) {
        focus_and_type(editor, ctx, &[], text);
        show(
            editor,
            ctx,
            &[],
            [key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        settle(editor, ctx, &[]);
    }

    // The expansion must leave the cursor on the first stop and not behind the template, and the
    // next Tab must find the second stop where the text typed at the first one pushed it.
    #[test]
    fn sel_tab_expands_to_the_template_with_the_cursor_on_the_first_stop() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(&mut editor, &ctx, &[], "sel");

        show(&mut editor, &ctx, &[], tab());
        settle(&mut editor, &ctx, &[]);
        assert_eq!(editor.text, "SELECT \nFROM \nWHERE ");
        assert_eq!(editor.selection, Some(7..7));

        show(&mut editor, &ctx, &[], typed("1"));
        show(&mut editor, &ctx, &[], tab());
        settle(&mut editor, &ctx, &[]);
        assert_eq!(editor.selection, Some(14..14));
    }

    // With the popup closed Tab still expands; a popup-only expansion leaves the Esc user with a tab.
    #[test]
    fn tab_expands_an_abbreviation_when_the_popup_is_closed() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        type_and_dismiss(&mut editor, &ctx, "del");

        show(&mut editor, &ctx, &[], tab());
        assert_eq!(editor.text, "DELETE FROM \nWHERE ");
    }

    // Quotes that closed again, and a comment that ended with its line, must not keep the editor
    // from expanding the next word.
    #[test]
    fn tab_expands_after_a_closed_string_and_a_finished_comment() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        focus_and_type(
            &mut editor,
            &ctx,
            &[],
            "/* 'c */ SELECT 'it''s' AS a; -- note",
        );
        show(&mut editor, &ctx, &[], [enter(egui::Modifiers::SHIFT)]);
        show(&mut editor, &ctx, &[], typed("upd"));
        show(
            &mut editor,
            &ctx,
            &[],
            [key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        settle(&mut editor, &ctx, &[]);

        show(&mut editor, &ctx, &[], tab());
        assert!(
            editor.text.ends_with("UPDATE \nSET \nWHERE "),
            "{}",
            editor.text
        );
    }

    // A user snippet that does not shadow a built-in of the same abbreviation is never reached.
    #[test]
    fn a_user_snippet_replaces_the_built_in_of_the_same_abbreviation() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_snippets(Arc::new(vec![Snippet {
            engine: Kind::Mssql,
            abbreviation: "SEL".to_owned(),
            template: "SELECT TOP 1 $0".to_owned(),
        }]));
        type_and_dismiss(&mut editor, &ctx, "sel");

        show(&mut editor, &ctx, &[], tab());
        assert_eq!(editor.text, "SELECT TOP 1 ");
    }

    /// Types `text`, closes the popup, presses Tab, and returns the buffer.
    fn type_then_tab(kind: Kind, user: Vec<Snippet>, text: &str) -> String {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_engine(kind);
        editor.set_snippets(Arc::new(user));
        type_and_dismiss(&mut editor, &ctx, text);
        show(&mut editor, &ctx, &[], tab());
        editor.text
    }

    // Snippets that only the Tab knows about are invisible: they must head the popup, before the
    // catalog's own candidates, with the exact abbreviation first.
    #[test]
    fn snippets_head_the_popup_with_the_exact_abbreviation_first() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        let shapes = focus_and_type(&mut editor, &ctx, &catalog(), "sel");

        let y = |label: &str| rect_of(&shapes, label).map(|rect| rect.top());
        let (sel, selt) = (y("sel"), y("selt"));
        assert!(sel.is_some() && selt.is_some(), "{:?}", drawn(&shapes));
        assert!(sel < selt, "the exact match comes first");
        let keyword = y("SELECT").expect("the keyword candidate is drawn");
        assert!(
            selt.is_some_and(|selt| selt < keyword),
            "snippets before keywords"
        );
        assert!(drew(&shapes, "snippet"));
    }

    // `$0` is visited last whatever its place in the text, stops go in number order, and a `$` with
    // no digit is text; a missed stop sends the cursor to the wrong place.
    #[test]
    fn tab_visits_the_stops_in_number_order_with_zero_last() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_snippets(Arc::new(vec![Snippet {
            engine: Kind::Mssql,
            abbreviation: "ord".to_owned(),
            template: "$2a$1b$0 $x".to_owned(),
        }]));
        type_and_dismiss(&mut editor, &ctx, "ord");

        let mut visited = Vec::new();
        for _ in 0..3 {
            show(&mut editor, &ctx, &[], tab());
            settle(&mut editor, &ctx, &[]);
            visited.push(editor.selection.clone());
        }
        assert_eq!(editor.text, "ab $x");
        assert_eq!(visited, [Some(1..1), Some(0..0), Some(2..2)]);
    }

    // A template without stops leaves the cursor at its start, where the next word is typed backwards.
    #[test]
    fn a_template_without_stops_leaves_the_cursor_behind_it() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_snippets(Arc::new(vec![Snippet {
            engine: Kind::Mssql,
            abbreviation: "done".to_owned(),
            template: "COMMIT;".to_owned(),
        }]));
        type_and_dismiss(&mut editor, &ctx, "done");
        show(&mut editor, &ctx, &[], tab());
        settle(&mut editor, &ctx, &[]);
        assert_eq!(editor.selection, Some(7..7));
    }

    // Stops of a buffer that was replaced point into text that is gone.
    #[test]
    fn loading_a_new_buffer_forgets_the_pending_stops() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        type_and_dismiss(&mut editor, &ctx, "sel");
        show(&mut editor, &ctx, &[], tab());
        settle(&mut editor, &ctx, &[]);

        editor.set_text("SELECT 1".to_owned());
        show(&mut editor, &ctx, &[], tab());
        assert!(editor.stops.is_empty());
        assert!(editor.text.starts_with("SELECT 1"), "{}", editor.text);
    }

    // Every string, comment and name form that hides a word leaves the buffer as typed, including the
    // doubled closing quote that does not end it; a word after a dot is a column, not an abbreviation.
    #[test]
    fn tab_leaves_hidden_and_qualified_words_alone() {
        for text in [
            "SELECT 'sel",
            "SELECT 'it''s sel",
            "SELECT \"sel",
            "SELECT \"a\"\"sel",
            "-- sel",
            "/* sel",
            "SELECT [sel",
            "SELECT [a]]sel",
            "t.sel",
        ] {
            let result = type_then_tab(Kind::Mssql, Vec::new(), text);
            assert_eq!(
                result,
                format!("{text}    "),
                "{text}: Tab indents, it never expands a snippet hidden by a quote, a comment or a dot"
            );
        }
    }

    // The engine list is per engine: a user snippet of another engine must not expand, and the
    // built-ins of the other engines must expand in their own editor.
    #[test]
    fn snippets_belong_to_their_engine() {
        let redis_snippet = Snippet {
            engine: Kind::Redis,
            abbreviation: "rx".to_owned(),
            template: "PING".to_owned(),
        };
        let result = type_then_tab(Kind::Mssql, vec![redis_snippet.clone()], "rx");
        assert!(!result.contains("PING"), "{result}");
        assert_eq!(
            type_then_tab(Kind::Redis, vec![redis_snippet], "rx"),
            "PING"
        );

        assert_eq!(
            type_then_tab(Kind::Redis, Vec::new(), "scan"),
            "SCAN 0 MATCH  COUNT 100"
        );
        assert!(type_then_tab(Kind::Elastic, Vec::new(), "search").starts_with("GET //_search"),);
    }

    /// Shows `text` on an engine for two frames and returns the shapes of the second.
    fn shown_text(kind: Kind, text: &str) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_engine(kind);
        editor.set_text(text.to_owned());
        show(&mut editor, &ctx, &[], []);
        settle(&mut editor, &ctx, &[])
    }

    /// An editor drawn in a 1200×800 window: what it shows, and the width it had to draw in.
    struct Shown {
        ctx: egui::Context,
        editor: Editor,
        width: f32,
        height: f32,
        shapes: Vec<egui::epaint::ClippedShape>,
    }

    impl Shown {
        /// An editor with `prefs` and `text`, drawn once.
        fn new(prefs: EditorPrefs, text: &str) -> Self {
            Self::in_window(prefs, text, 800.0)
        }

        /// An editor with `prefs` and `text` in a window 1200 × `height` points: a buffer taller
        /// than the window is cut off by the editor.
        fn in_window(prefs: EditorPrefs, text: &str, height: f32) -> Self {
            let mut editor = Editor::new();
            editor.set_prefs(prefs);
            editor.set_text(text.to_owned());
            Self {
                ctx: egui::Context::default(),
                editor,
                width: 0.0,
                height,
                shapes: Vec::new(),
            }
        }

        /// One frame with `events`, then the shapes it left on screen.
        fn frame(&mut self, events: Vec<egui::Event>) -> &mut Self {
            let ctx = self.ctx.clone();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::pos2(0.0, 0.0),
                        egui::pos2(1200.0, self.height),
                    )),
                    ..Default::default()
                },
                |ui| {
                    self.width = ui.available_width();
                    self.editor.show(ui, &[]);
                },
            );
            output.textures_delta.clear();
            self.shapes = output.shapes;
            self
        }

        /// The rows of the buffer `text` as they are drawn.
        fn rows(&self, text: &str) -> Vec<egui::Rect> {
            drawn_rows(&self.shapes, text)
        }
    }

    /// The rows of the buffer as they are drawn: the galley's rows moved to the shape on screen.
    fn drawn_rows(shapes: &[egui::epaint::ClippedShape], text: &str) -> Vec<egui::Rect> {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if shape.galley.text() == text => Some(
                    shape
                        .galley
                        .rows
                        .iter()
                        .map(|placed| placed.rect().translate(shape.pos.to_vec2()))
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Where the gutter draws the number of line `line`, when it draws one.
    fn number_at(shapes: &[egui::epaint::ClippedShape], line: usize) -> Option<egui::Pos2> {
        rect_of(shapes, &line.to_string()).map(|rect| rect.center())
    }

    /// The numbers the gutter draws, by what they say.
    fn numbers(shapes: &[egui::epaint::ClippedShape]) -> Vec<usize> {
        (1..=99)
            .filter(|line| number_at(shapes, *line).is_some())
            .collect()
    }

    // a gutter that counts visual rows numbers a wrapped line twice; one that paints its numbers on
    // a fixed grid leaves them off the lines they number.
    #[test]
    fn the_gutter_numbers_every_line_of_the_buffer_on_its_own_row() {
        let buffer = "SELECT 1\nSELECT 2\nSELECT 3";
        let mut shown = Shown::new(EditorPrefs::default(), buffer);
        shown.frame(Vec::new());
        let shapes = &shown.shapes;
        let rows = shown.rows(buffer);
        assert_eq!(rows.len(), 3, "three lines, three rows: {rows:?}");
        for line in 1..=3 {
            let number = number_at(shapes, line)
                .unwrap_or_else(|| panic!("line {line} is numbered: {:?}", drawn(shapes)));
            let row = rows[line - 1];
            assert!(
                (number.y - row.center().y).abs() < 1.0,
                "number {line} stands on its own line: {number:?} against {row:?}"
            );
            assert!(
                number.x < row.min.x,
                "the number sits left of the line it numbers: {number:?} against {row:?}"
            );
        }
        assert_eq!(
            numbers(shapes),
            [1, 2, 3],
            "one number per line of the buffer"
        );
    }

    // a number on every visual row numbers one wrapped line twice, and numbers that keep to the
    // line count leave the lines below a wrapped one on the wrong row.
    #[test]
    fn a_wrapped_line_keeps_one_number_and_the_lines_below_it_follow() {
        let long = "SELECT ".to_owned() + &"x".repeat(400);
        let buffer = format!("SELECT 1\n{long}\nSELECT 3");
        let mut shown = Shown::new(
            EditorPrefs {
                wrap: true,
                ..EditorPrefs::default()
            },
            &buffer,
        );
        shown.frame(Vec::new());
        let shapes = &shown.shapes;
        let rows = shown.rows(&buffer);
        assert!(
            rows.len() > 4,
            "the long line is broken into several rows: {} rows in {:.0}",
            rows.len(),
            shown.width
        );
        assert_eq!(
            numbers(shapes),
            [1, 2, 3],
            "the wrapped line is numbered once"
        );
        let second = number_at(shapes, 2).expect("line 2 is numbered");
        assert!(
            (second.y - rows[1].center().y).abs() < 1.0,
            "the number of a wrapped line stands on its first row: {second:?} against {:?}",
            rows[1]
        );
        let third = number_at(shapes, 3).expect("line 3 is numbered");
        assert!(
            (third.y - rows[rows.len() - 1].center().y).abs() < 1.0,
            "the line below a wrapped one follows it down: {third:?} against {:?}",
            rows[rows.len() - 1]
        );
    }

    // a switch that only stops numbering leaves the strip of space beside the buffer, and one that
    // takes the buffer with it moves the text the user is reading.
    #[test]
    fn switching_line_numbers_off_takes_the_gutter_out_of_the_editor() {
        let buffer = "SELECT 1\nSELECT 2";
        let mut on = Shown::new(EditorPrefs::default(), buffer);
        on.frame(Vec::new());
        let mut off = Shown::new(
            EditorPrefs {
                line_numbers: false,
                ..EditorPrefs::default()
            },
            buffer,
        );
        off.frame(Vec::new());
        assert_eq!(numbers(&on.shapes), [1, 2], "the gutter numbers the buffer");
        assert!(
            numbers(&off.shapes).is_empty(),
            "without the switch: {:?}",
            drawn(&off.shapes)
        );
        let left = |shown: &Shown| shown.rows(buffer).first().map_or(0.0, |row| row.min.x);
        assert!(
            left(&off) < left(&on),
            "the buffer moves left into the space the gutter had: {:.1} against {:.1}",
            left(&off),
            left(&on)
        );
    }

    // a gutter that numbers every line of a buffer taller than the editor pays a shape per line the
    // user cannot see; one that stops at the visible ones cuts off the number of a half-visible line.
    #[test]
    fn a_buffer_taller_than_the_editor_is_numbered_only_where_it_is_shown() {
        let buffer = (1..=40)
            .map(|line| format!("SELECT {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut shown = Shown::in_window(EditorPrefs::default(), &buffer, 260.0);
        shown.frame(Vec::new());
        let rows = shown.rows(&buffer);
        assert_eq!(rows.len(), 40, "the buffer is 40 rows: {rows:?}");

        let numbered = numbers(&shown.shapes);
        assert!(
            numbered.len() < rows.len(),
            "the rows below the editor are not numbered: {numbered:?}"
        );
        assert_eq!(
            numbered,
            (1..=numbered.len()).collect::<Vec<_>>(),
            "the numbers that are drawn run from the first line without a gap: {numbered:?}"
        );
        assert!(
            numbered.len() >= 12,
            "the editor shows at least its 12 desired rows and numbers every one of them: {numbered:?}"
        );
    }

    // a buffer that always wraps ignores the choice the user made; one that never wraps cannot be
    // read in full, because nothing scrolls it sideways.
    #[test]
    fn wrap_off_runs_a_long_line_out_of_the_editor_and_on_breaks_it_at_its_width() {
        let buffer = "SELECT 1\n".to_owned() + &"x".repeat(600);
        let mut off = Shown::new(EditorPrefs::default(), &buffer);
        off.frame(Vec::new());
        let rows = off.rows(&buffer);
        assert_eq!(rows.len(), 2, "wrap off keeps both lines whole: {rows:?}");
        assert!(
            rows[1].width() > off.width,
            "the long line runs past the editor, into the scroll area: {:.0} in {:.0}",
            rows[1].width(),
            off.width
        );

        // the part that does not fit is reached by scrolling: the wheel moves the line sideways
        let before = rows[1].min.x;
        off.frame(vec![
            egui::Event::PointerMoved(egui::pos2(600.0, rows[1].center().y)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(-10.0, 0.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        off.frame(Vec::new());
        let after = off.rows(&buffer)[1].min.x;
        assert!(
            after < before,
            "the long line scrolls to its end: {before:.0} against {after:.0}"
        );

        let mut on = Shown::new(
            EditorPrefs {
                wrap: true,
                ..EditorPrefs::default()
            },
            &buffer,
        );
        on.frame(Vec::new());
        let rows = on.rows(&buffer);
        assert!(
            rows.len() > 2,
            "wrap on breaks the long line at the editor's width: {} rows",
            rows.len()
        );
        assert!(
            rows.iter().all(|row| row.width() <= on.width),
            "no row of a wrapped buffer runs past the editor: {rows:?} in {:.0}",
            on.width
        );
    }

    // Tab that indents everything lost the snippets; Tab that only expands left the user without
    // the indent the width was chosen for.
    #[test]
    fn tab_inserts_the_chosen_width_and_a_snippet_still_comes_first() {
        for (width, indent) in [
            (TabWidth::Two, "  "),
            (TabWidth::Four, "    "),
            (TabWidth::Eight, "        "),
        ] {
            let ctx = egui::Context::default();
            let mut editor = Editor::new();
            editor.set_prefs(EditorPrefs {
                tab_width: width,
                ..EditorPrefs::default()
            });
            type_and_dismiss(&mut editor, &ctx, "SELECT 1");
            show(&mut editor, &ctx, &[], tab());
            assert_eq!(editor.text, format!("SELECT 1{indent}"), "{width:?}");
        }

        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_prefs(EditorPrefs {
            tab_width: TabWidth::Two,
            ..EditorPrefs::default()
        });
        type_and_dismiss(&mut editor, &ctx, "sel");
        show(&mut editor, &ctx, &[], tab());
        assert_eq!(editor.text, "SELECT \nFROM \nWHERE ");
    }

    /// The colour the last occurrence of `needle` is drawn in, read off the glyph mesh.
    fn color_of(shapes: &[egui::epaint::ClippedShape], needle: &str) -> Option<egui::Color32> {
        shapes.iter().find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) => {
                let text = &shape.galley.job.text;
                let mut chars = text[..text.rfind(needle)?].chars().count();
                shape.galley.rows.iter().find_map(|placed| {
                    let row = &placed.row;
                    let held = row.glyphs.len() + usize::from(placed.ends_with_newline);
                    if chars >= held {
                        chars -= held;
                        return None;
                    }
                    let vertex = row.glyphs.get(chars)?.first_vertex as usize;
                    row.visuals.mesh.vertices.get(vertex).map(|v| v.color)
                })
            }
            _ => None,
        })
    }

    // a block comment that opens far above the first line still colours the lines below it, and the
    // keyword after its end is a keyword again.
    #[test]
    fn a_comment_opened_far_above_colours_the_lines_it_covers() {
        let text = format!("/*\n{}*/ select 1", "select foo\n".repeat(300));
        let shapes = shown_text(Kind::Mssql, &text);
        let comment = theme::tone_color(Tone::Comment);
        assert_eq!(color_of(&shapes, "foo"), Some(comment));
        assert_eq!(
            color_of(&shapes, "select"),
            Some(theme::tone_color(Tone::Keyword))
        );
        assert_eq!(
            color_of(&shapes, "1"),
            Some(theme::tone_color(Tone::Number))
        );
    }

    // an edit that opens or closes a block comment recolours the lines below it as a fresh
    // highlight of the same text would, though only the lines around the edit are lexed again.
    #[test]
    fn typing_a_block_comment_open_or_closed_recolours_the_lines_below() {
        let text = format!("select 1\n{}select 2\n", "select foo\n".repeat(300));
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_text(text);
        let at = text_start(&mut editor, &ctx);
        show(&mut editor, &ctx, &[], click(at));
        let comment = theme::tone_color(Tone::Comment);
        let number = theme::tone_color(Tone::Number);
        for key in ["/", "*"] {
            show(&mut editor, &ctx, &[], typed(key));
            settle(&mut editor, &ctx, &[]);
        }
        let shapes = settle(&mut editor, &ctx, &[]);
        assert_eq!(color_of(&shapes, "foo"), Some(comment));
        assert_eq!(color_of(&shapes, "2"), Some(comment));
        assert_eq!(color_of(&shapes, "1"), Some(comment));
        for key in ["*", "/"] {
            show(&mut editor, &ctx, &[], typed(key));
            settle(&mut editor, &ctx, &[]);
        }
        let shapes = settle(&mut editor, &ctx, &[]);
        assert_eq!(color_of(&shapes, "1"), Some(number));
        assert_eq!(
            color_of(&shapes, "foo"),
            Some(theme::tone_color(Tone::Plain))
        );
        assert_eq!(
            color_of(&shapes, "2"),
            Some(theme::tone_color(Tone::Number))
        );
    }

    // a `--` or a keyword inside a string literal is string text, not a comment or a keyword.
    #[test]
    fn a_string_hides_what_looks_like_a_comment_or_keyword() {
        let shapes = shown_text(Kind::Mssql, "select 'from -- x' as [from]");
        assert_eq!(
            color_of(&shapes, "'from -- x'"),
            Some(theme::tone_color(Tone::Str))
        );
        assert_eq!(
            color_of(&shapes, "[from]"),
            Some(theme::tone_color(Tone::Ident))
        );
    }

    // redis-cli: the command is a keyword, a number argument a number, a quoted argument a string.
    #[test]
    fn redis_lines_colour_command_number_and_string() {
        let shapes = shown_text(Kind::Redis, "SET key 42\nGET \"a b\"");
        assert_eq!(
            color_of(&shapes, "SET"),
            Some(theme::tone_color(Tone::Keyword))
        );
        assert_eq!(
            color_of(&shapes, "42"),
            Some(theme::tone_color(Tone::Number))
        );
        assert_eq!(
            color_of(&shapes, "\"a b\""),
            Some(theme::tone_color(Tone::Str))
        );
    }

    // console: the method is a keyword, a JSON key differs from a JSON string value, and a `#` line is a comment.
    #[test]
    fn console_colours_request_line_and_json_body() {
        let text = "# note\nGET /idx/_search\n{\"query\": \"a\", \"size\": 10, \"x\": true}";
        let shapes = shown_text(Kind::Elastic, text);
        assert_eq!(
            color_of(&shapes, "# note"),
            Some(theme::tone_color(Tone::Comment))
        );
        assert_eq!(
            color_of(&shapes, "GET"),
            Some(theme::tone_color(Tone::Keyword))
        );
        assert_eq!(
            color_of(&shapes, "/idx/_search"),
            Some(theme::tone_color(Tone::Variable))
        );
        assert_eq!(
            color_of(&shapes, "\"query\""),
            Some(theme::tone_color(Tone::Key))
        );
        assert_eq!(
            color_of(&shapes, "\"a\""),
            Some(theme::tone_color(Tone::Str))
        );
        assert_eq!(
            color_of(&shapes, "10"),
            Some(theme::tone_color(Tone::Number))
        );
        assert_eq!(
            color_of(&shapes, "true"),
            Some(theme::tone_color(Tone::Keyword))
        );
    }

    /// The x ranges of the bracket washes drawn, left to right.
    fn washes(shapes: &[egui::epaint::ClippedShape]) -> Vec<(f32, f32)> {
        let mut found: Vec<_> = shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == theme::bracket_fill() => {
                    Some((rect.rect.min.x, rect.rect.max.x))
                }
                _ => None,
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found
    }

    /// Two frames of `text` with the cursor before character `at`.
    fn cursor_at(text: &str, at: usize) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_text(text.to_owned());
        show(&mut editor, &ctx, &[], []);
        editor.reveal(at);
        show(&mut editor, &ctx, &[], []);
        settle(&mut editor, &ctx, &[])
    }

    // the bracket under the cursor and its partner are washed, the partner skipping a bracket inside a string.
    #[test]
    fn the_matching_bracket_is_highlighted() {
        let wash = washes(&cursor_at("(')' + 1)", 0));
        assert_eq!(wash.len(), 2, "{wash:?}");
        let width = wash[0].1 - wash[0].0;
        assert!(wash[1].0 - wash[0].0 > 6.0 * width, "{wash:?}");
    }

    // a cursor away from any bracket washes nothing, and a bracket without partner washes nothing.
    #[test]
    fn no_wash_without_a_pair() {
        assert!(washes(&cursor_at("select 1", 3)).is_empty());
        assert!(washes(&cursor_at("select (1", 7)).is_empty());
    }

    // the colours follow an edit and an engine switch: a layout kept from the previous text or engine would stay.
    #[test]
    fn colours_follow_the_text_and_the_engine() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new();
        editor.set_text("select 1".to_owned());
        show(&mut editor, &ctx, &[], []);
        editor.set_text("-- select 1".to_owned());
        let shapes = settle(&mut editor, &ctx, &[]);
        assert_eq!(
            color_of(&shapes, "select"),
            Some(theme::tone_color(Tone::Comment))
        );
        editor.set_text("select 1".to_owned());
        editor.set_engine(Kind::Redis);
        let shapes = settle(&mut editor, &ctx, &[]);
        assert_eq!(
            color_of(&shapes, "1"),
            Some(theme::tone_color(Tone::Number))
        );
        assert_eq!(
            color_of(&shapes, "select"),
            Some(theme::tone_color(Tone::Keyword))
        );
    }

    // an unclosed block comment runs to the end, a nested one closes at the outer `*/` only.
    #[test]
    fn block_comments_nest_and_may_stay_open() {
        let comment = Some(theme::tone_color(Tone::Comment));
        let open = shown_text(Kind::Mssql, "select 1 /* never\nselect 2");
        assert_eq!(color_of(&open, "select 2"), comment);
        let nested = shown_text(Kind::Mssql, "/* a /* b */ select 1 */ select 2");
        assert_eq!(color_of(&nested, "select 1"), comment);
        assert_eq!(
            color_of(&nested, "select 2"),
            Some(theme::tone_color(Tone::Keyword))
        );
    }

    // a `--` comment ends at its line, a doubled quote stays in the string, an escaped quote stays in a redis argument.
    #[test]
    fn quotes_and_line_comments_end_where_the_language_says() {
        let sql = shown_text(Kind::Mssql, "-- a\nselect 'it''s' from t");
        assert_eq!(
            color_of(&sql, "'it''s'"),
            Some(theme::tone_color(Tone::Str))
        );
        assert_eq!(
            color_of(&sql, "from"),
            Some(theme::tone_color(Tone::Keyword))
        );
        let redis = shown_text(Kind::Redis, "SET k \"a\\\" b\" 7");
        assert_eq!(
            color_of(&redis, "\"a\\\" b\""),
            Some(theme::tone_color(Tone::Str))
        );
        assert_eq!(color_of(&redis, "7"), Some(theme::tone_color(Tone::Number)));
    }

    // a `"""` literal spans lines in the console: its braces are string text, and the line after it is JSON again.
    #[test]
    fn console_triple_quotes_span_lines() {
        let text = "POST /i/_search\n{\"s\": \"\"\"a\n{b}\n\"\"\", \"n\": 3}";
        let shapes = shown_text(Kind::Elastic, text);
        assert_eq!(color_of(&shapes, "{b}"), Some(theme::tone_color(Tone::Str)));
        assert_eq!(
            color_of(&shapes, "3"),
            Some(theme::tone_color(Tone::Number))
        );
    }

    // the wash picks the bracket before the caret first, searches backwards from a closer, and pairs by depth.
    #[test]
    fn brackets_pair_by_depth_in_both_directions() {
        let text = "(a(b)c)";
        let pitch = {
            let wash = washes(&cursor_at(text, 0));
            (wash[1].0 - wash[0].0) / 6.0
        };
        let cases = [(0, 0, 6), (7, 0, 6), (5, 2, 4), (3, 2, 4)];
        for (caret, first, second) in cases {
            let wash = washes(&cursor_at(text, caret));
            assert_eq!(wash.len(), 2, "caret {caret}: {wash:?}");
            let steps = (wash[1].0 - wash[0].0) / pitch;
            assert!(
                (steps - (second - first) as f32).abs() < 0.1,
                "caret {caret}: {wash:?}"
            );
        }
    }

    // a bracket in a comment or a quoted name is not a bracket.
    #[test]
    fn brackets_in_comments_and_names_do_not_pair() {
        assert!(washes(&cursor_at("(1 -- )", 0)).is_empty());
        assert!(washes(&cursor_at("select [a)] , (1", 15)).is_empty());
    }

    // the incremental lexer after any edit gives the runs a fresh lex of the new text gives:
    // shifted tails after inserted and deleted newlines, strings and comments opened and closed,
    // edits at both ends and behind multi-byte characters.
    #[test]
    fn relexing_after_an_edit_equals_lexing_the_new_text() {
        let pairs = [
            ("select 1\nselect 2\n", "select 1\nselect 22\n"),
            ("select 1\nselect 2\n", "select 1select 2\n"),
            ("select 1\nselect 2\n", "select 1\n\nselect 2\n"),
            ("select 1\nselect 2\n", "/*select 1\nselect 2\n"),
            ("/*select 1\nselect 2\n*/ go", "/select 1\nselect 2\n*/ go"),
            ("a 'x\ny' b\nselect 1", "a 'x\ny b\nselect 1"),
            ("a 'x\ny b\nselect 1", "a 'x\ny' b\nselect 1"),
            ("select 1 -- c\nselect 2", "select 1 - c\nselect 2"),
            ("select 1 - c\nselect 2", "select 1 -- c\nselect 2"),
            ("é select 1\nfrom t", "é select 1\nfrom ét"),
            ("select 1", "select 1 from t"),
            ("select 1 from t", "select 1"),
            ("aaa", "aaaa"),
            ("", "select 1"),
            ("select 1", ""),
            ("select 1\n", "select 1\n"),
        ];
        for (old, new) in pairs {
            let (spans, _) = sql_respan(new, &sql_spans(old), &Edit::between(old, new));
            assert_eq!(spans, sql_spans(new), "{old:?} -> {new:?}");
        }
    }

    // the edit holds exactly the unshared middle: a wrong back overlap or a start inside a
    // multi-byte character would shift every run after it.
    #[test]
    fn an_edit_is_the_unshared_middle_of_both_texts() {
        let edit = Edit::between("aaa", "aaaa");
        assert_eq!((edit.start, edit.new_end, edit.delta), (3, 4, 1));
        let edit = Edit::between("abcd", "abd");
        assert_eq!((edit.start, edit.new_end, edit.delta), (2, 2, -1));
        let edit = Edit::between("aéb", "aèb");
        assert_eq!((edit.start, edit.new_end, edit.delta), (1, 3, 0));
        let edit = Edit::between("same", "same");
        assert_eq!((edit.start, edit.new_end, edit.delta), (4, 4, 0));
    }

    fn laid(ctx: &egui::Context, held: Option<LaidOut>, text: &str, wrap_width: f32) -> LaidOut {
        let font = egui::FontId::monospace(14.0);
        ctx.fonts_mut(|fonts| lay_out(fonts, held, Kind::Mssql, text, &font, wrap_width, 1.0))
    }

    fn fonts_ready() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        ctx
    }

    // an edit lays out again only the line it touches: the lines around it keep their galley, also
    // when the edit moved them by inserting or deleting characters or a line break.
    #[test]
    fn an_edit_keeps_the_galleys_of_the_lines_around_it() {
        let ctx = fonts_ready();
        let first = laid(&ctx, None, "select 1\nselect 2\nselect 3\n", f32::INFINITY);
        let (above, below) = (
            Arc::clone(&first.paragraphs[0].galley),
            Arc::clone(&first.paragraphs[2].galley),
        );
        let touched = Arc::clone(&first.paragraphs[1].galley);
        let second = laid(
            &ctx,
            Some(first),
            "select 1\nselect 22\nselect 3\n",
            f32::INFINITY,
        );
        assert!(Arc::ptr_eq(&second.paragraphs[0].galley, &above));
        assert!(!Arc::ptr_eq(&second.paragraphs[1].galley, &touched));
        assert!(Arc::ptr_eq(&second.paragraphs[2].galley, &below));
        let third = laid(&ctx, Some(second), "select 1\nselect 3\n", f32::INFINITY);
        assert!(Arc::ptr_eq(&third.paragraphs[0].galley, &above));
        assert!(Arc::ptr_eq(&third.paragraphs[1].galley, &below));
    }

    // the joined galley has the rows, the size and the cursor places a direct layout of the whole
    // text has: wrapped lines, a trailing line break and an empty buffer included.
    #[test]
    fn the_joined_galley_equals_a_direct_layout() {
        let ctx = fonts_ready();
        let font = egui::FontId::monospace(14.0);
        for (text, wrap) in [
            ("select aaaa bbbb cccc dddd\nselect 2\n\nx", 80.0),
            ("select 1\nselect 2\n", f32::INFINITY),
            ("one line", f32::INFINITY),
            ("", f32::INFINITY),
        ] {
            let joined = laid(&ctx, None, text, wrap).galley;
            let direct = ctx.fonts_mut(|fonts| {
                fonts.layout_job(colored_job(text, &sql_spans(text), 0, &font, wrap))
            });
            assert_eq!(joined.rows.len(), direct.rows.len(), "{text:?}");
            assert_eq!(joined.rect, direct.rect, "{text:?}");
            let end = egui::text::CCursor::new(text.chars().count());
            assert_eq!(
                joined.pos_from_cursor(end),
                direct.pos_from_cursor(end),
                "{text:?}"
            );
        }
    }

    // a new wrap width lays every line out again, and the other engines highlight in full.
    #[test]
    fn a_new_wrap_width_lays_out_every_line_again() {
        let ctx = fonts_ready();
        let text = "select aaaa bbbb cccc dddd\nselect 2\n";
        let wide = laid(&ctx, None, text, f32::INFINITY);
        let kept = Arc::clone(&wide.paragraphs[1].galley);
        let narrow = laid(&ctx, Some(wide), text, 80.0);
        assert!(!Arc::ptr_eq(&narrow.paragraphs[1].galley, &kept));
        assert!(narrow.galley.rows.len() > 2);
    }
}
