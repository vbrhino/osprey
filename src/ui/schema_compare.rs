//! The schema compare window: pick two connections and databases, list the objects they do not
//! agree on, and read the line diff of one.

use egui_extras::{Size, StripBuilder};

use crate::db::catalog::{ObjectKind, SchemaObject};
use crate::model::schema_diff::{Change, DiffLine, Difference, compare};

/// Title of the window.
pub(crate) const TITLE: &str = "Compare schemas";

/// Button that reads both databases and compares them.
pub(crate) const COMPARE: &str = "Compare";

/// Checkbox that makes lines differing in white space only the same line.
pub(crate) const IGNORE_WHITESPACE: &str = "Ignore whitespace";

/// What the window says while there is nothing to list.
pub(crate) const NO_DIFFERENCES: &str = "No differences";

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
    Ready(Vec<SchemaObject>),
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
    /// Whether the window is on screen.
    pub open: bool,
    left: Pick,
    right: Pick,
    ignore_whitespace: bool,
    next_id: u64,
    found: Vec<Difference>,
    selected: Option<usize>,
}

impl Default for SchemaCompare {
    fn default() -> Self {
        Self {
            open: false,
            left: Pick::empty(),
            right: Pick::empty(),
            ignore_whitespace: true,
            next_id: 0,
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

    /// Files the answer of the read `request_id` under its side; an answer of a read that was
    /// replaced is dropped. Once both sides are in, the differences are worked out.
    pub fn file(&mut self, request_id: u64, answer: Result<Vec<SchemaObject>, String>) {
        let Some(side) = [&mut self.left, &mut self.right]
            .into_iter()
            .find(|side| matches!(side.read, Read::Reading(id) if id == request_id))
        else {
            return;
        };
        side.read = match answer {
            Ok(objects) => Read::Ready(objects),
            Err(message) => Read::Failed(message),
        };
        self.refresh();
    }

    /// The window; the reads it wants sent, left side first, when Compare is pressed.
    pub fn show(&mut self, ctx: &egui::Context, connections: &[Connection]) -> Option<[Ask; 2]> {
        if !self.open {
            return None;
        }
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
                self.refresh();
            }
        });
        ui.label(self.status());
        ui.separator();
        self.draw_found(ui);
        asked
    }

    /// Replaces both reads by new ones and returns them.
    fn start(&mut self) -> Option<[Ask; 2]> {
        self.found.clear();
        self.selected = None;
        let mut asks = Vec::new();
        for side in [&mut self.left, &mut self.right] {
            self.next_id += 1;
            side.read = Read::Reading(self.next_id);
            asks.push(Ask {
                profile_id: side.profile_id?,
                database: side.database.clone(),
                request_id: self.next_id,
            });
        }
        asks.try_into().ok()
    }

    /// Works out the differences once both sides are in.
    fn refresh(&mut self) {
        self.selected = None;
        self.found = match (&self.left.read, &self.right.read) {
            (Read::Ready(left), Read::Ready(right)) => compare(left, right, self.ignore_whitespace),
            _ => Vec::new(),
        };
    }

    /// One line on where the comparison stands.
    fn status(&self) -> String {
        for (label, side) in [("left", &self.left), ("right", &self.right)] {
            match &side.read {
                Read::Reading(_) => return format!("Reading {label}…"),
                Read::Failed(message) => return format!("Reading {label} failed: {message}"),
                Read::Idle | Read::Ready(_) => {}
            }
        }
        match (&self.left.read, &self.right.read) {
            (Read::Ready(_), Read::Ready(_)) if self.found.is_empty() => NO_DIFFERENCES.to_owned(),
            (Read::Ready(_), Read::Ready(_)) => format!("{} differences", self.found.len()),
            _ => String::new(),
        }
    }

    /// The list of differences and the diff of the one picked.
    fn draw_found(&mut self, ui: &mut egui::Ui) {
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
                                let label = difference_label(&found[index]);
                                if ui
                                    .selectable_label(*selected == Some(index), label)
                                    .clicked()
                                {
                                    *selected = Some(index);
                                }
                            }
                        });
                });
                strip.cell(|ui| {
                    let Some(difference) = selected.and_then(|index| found.get(index)) else {
                        return;
                    };
                    let row_height = ui.text_style_height(&egui::TextStyle::Monospace);
                    egui::ScrollArea::both()
                        .id_salt("schema-diff")
                        .auto_shrink(false)
                        .show_rows(ui, row_height, difference.lines.len(), |ui, rows| {
                            for line in &difference.lines[rows] {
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
        let current = connections
            .iter()
            .find(|connection| Some(connection.profile_id) == side.profile_id)
            .map_or("", |connection| connection.name.as_str());
        egui::ComboBox::from_id_salt(("schema-connection", id))
            .selected_text(current)
            .show_ui(ui, |ui| {
                for connection in connections {
                    let chosen = Some(connection.profile_id) == side.profile_id;
                    if ui.selectable_label(chosen, &connection.name).clicked() && !chosen {
                        side.profile_id = Some(connection.profile_id);
                        side.database = connection.databases.first().cloned().unwrap_or_default();
                    }
                }
            });
        let databases = connections
            .iter()
            .find(|connection| Some(connection.profile_id) == side.profile_id)
            .map(|connection| connection.databases.as_slice())
            .unwrap_or_default();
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
