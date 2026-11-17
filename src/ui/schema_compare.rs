//! The schema compare window: pick two connections and databases, list the objects they do not
//! agree on, and read the line diff of one.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui_extras::{Size, StripBuilder};

use crate::db::catalog::{ObjectKind, SchemaObject};
use crate::model::schema_diff::{Change, DiffLine, Difference, compare};

/// Title of the window.
const TITLE: &str = "Compare schemas";

/// Button that reads both databases and compares them.
pub(crate) const COMPARE: &str = "Compare";

/// Checkbox that makes lines differing in white space only the same line.
const IGNORE_WHITESPACE: &str = "Ignore whitespace";

/// What the window says while there is nothing to list.
const NO_DIFFERENCES: &str = "No differences";

/// An open connection the window offers for a side.
pub struct Connection {
    /// The profile the connection was made from.
    pub profile_id: i64,
    /// How the connection is named in the picker.
    pub name: String,
    /// The databases the connection lists; empty until its tree has listed them.
    pub databases: Vec<String>,
}

/// A read of one database the window wants sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The connection to read on.
    pub profile_id: i64,
    /// The database to read.
    pub database: String,
    /// Identifies the read so its answer finds its side.
    pub request_id: u64,
}

/// Where the read of one side stands.
enum Read {
    Idle,
    Reading(u64),
    Ready(Arc<Vec<SchemaObject>>),
    Failed(String),
}

/// One side of the comparison: where it reads from, and what it read.
struct Pick {
    profile_id: Option<i64>,
    database: String,
    read: Read,
}

impl Pick {
    fn empty() -> Self {
        Self {
            profile_id: None,
            database: String::new(),
            read: Read::Idle,
        }
    }
}

/// The window's state: the two sides, the option, and the differences found.
pub struct SchemaCompare {
    open: bool,
    left: Pick,
    right: Pick,
    ignore_whitespace: bool,
    next_id: u64,
    /// Both sides or the option changed since the differences were last worked out.
    stale: bool,
    /// The thread working out the differences; replacing it drops the answer of the one before.
    working: Option<Receiver<Vec<Difference>>>,
    found: Vec<Difference>,
    /// The difference on screen and its diff.
    selected: Option<(usize, Vec<DiffLine>)>,
}

impl Default for SchemaCompare {
    fn default() -> Self {
        Self {
            open: false,
            left: Pick::empty(),
            right: Pick::empty(),
            ignore_whitespace: true,
            next_id: 0,
            stale: false,
            working: None,
            found: Vec::new(),
            selected: None,
        }
    }
}

impl SchemaCompare {
    /// Opens the window; a side that points nowhere yet starts on `profile_id` and `database`.
    pub fn open_on(&mut self, profile_id: Option<i64>, database: &str) {
        self.open = true;
        for side in [&mut self.left, &mut self.right] {
            if side.profile_id.is_none() {
                side.profile_id = profile_id;
                side.database = database.to_owned();
            }
        }
    }

    /// Whether the window is on screen: what decides whether the app has anything to draw here.
    pub fn shown(&self) -> bool {
        self.open
    }

    /// Files the answer of the read `request_id` under its side; an answer of a read that was
    /// replaced is dropped. Once both sides are in, the next frame works out the differences.
    pub fn file(&mut self, request_id: u64, answer: Result<Vec<SchemaObject>, String>) {
        let Some(side) = [&mut self.left, &mut self.right]
            .into_iter()
            .find(|side| matches!(side.read, Read::Reading(id) if id == request_id))
        else {
            return;
        };
        side.read = match answer {
            Ok(objects) => Read::Ready(Arc::new(objects)),
            Err(message) => Read::Failed(message),
        };
        self.stale = true;
    }

    /// The window; the reads it wants sent, left side first, when Compare is pressed.
    pub fn show(&mut self, ctx: &egui::Context, connections: &[Connection]) -> Option<[Ask; 2]> {
        if !self.open {
            return None;
        }
        self.work(ctx);
        let mut open = self.open;
        let asked = egui::Window::new(TITLE)
            .default_size([900.0, 600.0])
            .open(&mut open)
            .show(ctx, |ui| self.draw(ui, connections))
            .and_then(|response| response.inner.flatten());
        self.open = open;
        asked
    }

    fn draw(&mut self, ui: &mut egui::Ui, connections: &[Connection]) -> Option<[Ask; 2]> {
        let mut asked = None;
        pick_side(ui, "Left", "left", &mut self.left, connections);
        pick_side(ui, "Right", "right", &mut self.right, connections);
        ui.horizontal(|ui| {
            let ready = [&self.left, &self.right]
                .iter()
                .all(|side| side.profile_id.is_some() && !side.database.is_empty());
            if ui.add_enabled(ready, egui::Button::new(COMPARE)).clicked() {
                asked = self.start();
            }
            if ui
                .checkbox(&mut self.ignore_whitespace, IGNORE_WHITESPACE)
                .changed()
            {
                self.stale = true;
            }
        });
        ui.label(self.status());
        ui.separator();
        self.draw_found(ui);
        asked
    }

    /// Replaces both reads by new ones and returns them; None when a side points nowhere.
    fn start(&mut self) -> Option<[Ask; 2]> {
        let (left, right) = (self.left.profile_id?, self.right.profile_id?);
        self.found.clear();
        self.selected = None;
        self.working = None;
        self.stale = false;
        let mut ask = |side: &mut Pick, profile_id: i64| {
            self.next_id += 1;
            side.read = Read::Reading(self.next_id);
            Ask {
                profile_id,
                database: side.database.clone(),
                request_id: self.next_id,
            }
        };
        Some([ask(&mut self.left, left), ask(&mut self.right, right)])
    }

    /// Starts the thread that works out the differences when the sides or the option changed, and
    /// takes its answer once it is there; the window keeps drawing meanwhile.
    fn work(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.stale) {
            self.found.clear();
            self.selected = None;
            self.working = None;
            if let (Read::Ready(left), Read::Ready(right)) = (&self.left.read, &self.right.read) {
                let (left, right) = (Arc::clone(left), Arc::clone(right));
                let ignore_whitespace = self.ignore_whitespace;
                let (sender, receiver) = channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = sender.send(compare(&left, &right, ignore_whitespace));
                    ctx.request_repaint();
                });
                self.working = Some(receiver);
            }
        }
        if let Some(receiver) = &self.working {
            match receiver.try_recv() {
                Ok(found) => {
                    self.found = found;
                    self.working = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.working = None,
            }
        }
    }

    /// One line on where the comparison stands.
    fn status(&self) -> String {
        let sides = [("left", &self.left), ("right", &self.right)];
        for (label, side) in sides {
            if let Read::Failed(message) = &side.read {
                return format!("Reading {label} failed: {message}");
            }
        }
        for (label, side) in sides {
            if matches!(side.read, Read::Reading(_)) {
                return format!("Reading {label}…");
            }
        }
        if !matches!(
            (&self.left.read, &self.right.read),
            (Read::Ready(_), Read::Ready(_))
        ) {
            return String::new();
        }
        if self.working.is_some() || self.stale {
            "Comparing…".to_owned()
        } else if self.found.is_empty() {
            NO_DIFFERENCES.to_owned()
        } else {
            format!("{} differences", self.found.len())
        }
    }

    /// The list of differences and the diff of the one picked.
    fn draw_found(&mut self, ui: &mut egui::Ui) {
        let (Read::Ready(left), Read::Ready(right)) = (&self.left.read, &self.right.read) else {
            return;
        };
        let ignore_whitespace = self.ignore_whitespace;
        let found = &self.found;
        let selected = &mut self.selected;
        StripBuilder::new(ui)
            .size(Size::exact(300.0))
            .size(Size::remainder())
            .horizontal(|mut strip| {
                strip.cell(|ui| {
                    let row_height = ui.text_style_height(&egui::TextStyle::Body);
                    egui::ScrollArea::vertical()
                        .id_salt("schema-differences")
                        .auto_shrink(false)
                        .show_rows(ui, row_height, found.len(), |ui, rows| {
                            for index in rows {
                                let picked = selected.as_ref().is_some_and(|(at, _)| *at == index);
                                if ui
                                    .selectable_label(picked, difference_label(&found[index]))
                                    .clicked()
                                {
                                    let lines = found[index].lines(left, right, ignore_whitespace);
                                    *selected = Some((index, lines));
                                }
                            }
                        });
                });
                strip.cell(|ui| {
                    let Some((_, lines)) = selected.as_ref() else {
                        return;
                    };
                    let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
                    egui::ScrollArea::both()
                        .id_salt("schema-diff")
                        .auto_shrink(false)
                        .show_rows(ui, row_height, lines.len(), |ui, rows| {
                            for line in &lines[rows] {
                                diff_line(ui, line);
                            }
                        });
                });
            });
    }
}

/// The connection and database pickers of one side.
fn pick_side(
    ui: &mut egui::Ui,
    label: &str,
    id: &str,
    side: &mut Pick,
    connections: &[Connection],
) {
    ui.horizontal(|ui| {
        ui.label(label);
        let chosen = connections
            .iter()
            .find(|connection| Some(connection.profile_id) == side.profile_id);
        egui::ComboBox::from_id_salt(("schema-connection", id))
            .selected_text(chosen.map_or("", |connection| connection.name.as_str()))
            .show_ui(ui, |ui| {
                for connection in connections {
                    let current = Some(connection.profile_id) == side.profile_id;
                    if ui.selectable_label(current, &connection.name).clicked() && !current {
                        side.profile_id = Some(connection.profile_id);
                        if let Some(first) = connection.databases.first() {
                            side.database = first.clone();
                        }
                    }
                }
            });
        let databases = chosen.map_or(&[][..], |connection| connection.databases.as_slice());
        if databases.is_empty() {
            ui.text_edit_singleline(&mut side.database);
        } else {
            egui::ComboBox::from_id_salt(("schema-database", id))
                .selected_text(side.database.as_str())
                .show_ui(ui, |ui| {
                    for database in databases {
                        ui.selectable_value(&mut side.database, database.clone(), database);
                    }
                });
        }
    });
}

/// `≠ dbo.orders (table)`: the mark says on which side the object is.
fn difference_label(difference: &Difference) -> String {
    let mark = match difference.change {
        Change::OnlyLeft => "◀",
        Change::OnlyRight => "▶",
        Change::Different => "≠",
    };
    let kind = match difference.kind {
        ObjectKind::Table => "table",
        ObjectKind::View => "view",
        ObjectKind::Procedure => "procedure",
        ObjectKind::Function => "function",
    };
    format!("{mark} {}.{} ({kind})", difference.schema, difference.name)
}

/// One line of a diff, removed lines in the error colour and added ones in green.
fn diff_line(ui: &mut egui::Ui, line: &DiffLine) {
    let (prefix, text, color) = match line {
        DiffLine::Same(text) => ("  ", text, ui.visuals().text_color()),
        DiffLine::Removed(text) => ("- ", text, ui.visuals().error_fg_color),
        DiffLine::Added(text) => ("+ ", text, egui::Color32::from_rgb(0x4c, 0xaf, 0x50)),
    };
    ui.label(
        egui::RichText::new(format!("{prefix}{text}"))
            .monospace()
            .color(color),
    );
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn object(name: &str, kind: ObjectKind, text: &str) -> SchemaObject {
        SchemaObject {
            schema: "dbo".to_owned(),
            name: name.to_owned(),
            kind,
            text: text.to_owned(),
        }
    }

    fn connections() -> Vec<Connection> {
        vec![Connection {
            profile_id: 1,
            name: "tst".to_owned(),
            databases: Vec::new(),
        }]
    }

    /// One frame of the window with `events`: the texts it drew and the reads it asked for.
    fn frame(
        window: &mut SchemaCompare,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> (Vec<(String, egui::Pos2)>, Option<[Ask; 2]>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            focused: true,
            events,
            ..Default::default()
        };
        let mut asked = None;
        let output = ctx.run_ui(input, |ui| asked = window.show(ui.ctx(), &connections()));
        let texts = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.text().to_owned(),
                    clipped.shape.visual_bounding_rect().center(),
                )),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        (texts, asked)
    }

    fn click(pos: egui::Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(pos), button(true), button(false)]
    }

    /// Opens the window and presses Compare; the reads it asks for.
    fn compare_pressed(window: &mut SchemaCompare, ctx: &egui::Context) -> [Ask; 2] {
        frame(window, ctx, Vec::new());
        let (texts, _) = frame(window, ctx, Vec::new());
        let at = texts.iter().find(|(text, _)| text == COMPARE).unwrap().1;
        frame(window, ctx, click(at))
            .1
            .expect("Compare asks for two reads")
    }

    /// Frames until the window shows `wanted`, so the thread that compares has time to answer.
    fn shows(window: &mut SchemaCompare, ctx: &egui::Context, wanted: &str) -> Vec<String> {
        let started = Instant::now();
        loop {
            let texts: Vec<String> = frame(window, ctx, Vec::new())
                .0
                .into_iter()
                .map(|(text, _)| text)
                .collect();
            if texts.iter().any(|text| text == wanted) || started.elapsed() > Duration::from_secs(5)
            {
                return texts;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    // A late answer of a first Compare must not pair with the answers of the second: the window
    // would list a comparison nobody asked for.
    #[test]
    fn an_answer_of_a_replaced_read_is_dropped() {
        let (mut window, ctx) = (SchemaCompare::default(), egui::Context::default());
        window.open_on(Some(1), "shop");
        let first = compare_pressed(&mut window, &ctx);
        let second = compare_pressed(&mut window, &ctx);

        window.file(
            first[0].request_id,
            Ok(vec![object("p", ObjectKind::Procedure, "a")]),
        );
        window.file(first[1].request_id, Ok(Vec::new()));
        let texts = shows(&mut window, &ctx, "Reading left…");
        assert!(
            texts.iter().any(|text| text == "Reading left…"),
            "{texts:?}"
        );

        window.file(second[0].request_id, Ok(Vec::new()));
        window.file(second[1].request_id, Ok(Vec::new()));
        let texts = shows(&mut window, &ctx, NO_DIFFERENCES);
        assert!(texts.iter().any(|text| text == NO_DIFFERENCES), "{texts:?}");
    }

    // The mark says on which side an object is, and the status counts the list: a swapped mark would
    // send the user to the wrong server.
    #[test]
    fn the_list_marks_the_side_of_each_object_and_counts_them() {
        let (mut window, ctx) = (SchemaCompare::default(), egui::Context::default());
        window.open_on(Some(1), "shop");
        let asks = compare_pressed(&mut window, &ctx);

        window.file(
            asks[0].request_id,
            Ok(vec![
                object("a_left", ObjectKind::Table, "[id] INT"),
                object("c_both", ObjectKind::View, "SELECT 1"),
            ]),
        );
        window.file(
            asks[1].request_id,
            Ok(vec![
                object("b_right", ObjectKind::Function, "RETURN 1"),
                object("c_both", ObjectKind::View, "SELECT 2"),
            ]),
        );

        let texts = shows(&mut window, &ctx, "3 differences");
        for wanted in [
            "◀ dbo.a_left (table)",
            "▶ dbo.b_right (function)",
            "≠ dbo.c_both (view)",
            "3 differences",
        ] {
            assert!(
                texts.iter().any(|text| text == wanted),
                "{wanted}: {texts:?}"
            );
        }
    }
}
