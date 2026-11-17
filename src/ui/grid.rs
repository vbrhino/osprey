//! The result grid: column widths, a table that draws only visible rows and columns, and the selected cell.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, VecDeque};

use egui::RichText;
use serde_json::Value;

use crate::model::copy_as::CopyAs;
use crate::model::export::copy_tsv;
use crate::model::format::{CellFormat, ColumnType};
use crate::model::result::{ColumnMeta, MATCH_TYPE, MatchLine, ResultSet, match_lines, unmarked};
use crate::ui::icons;
use crate::ui::text_fit::{elide_middle, text_width};
use crate::ui::value_view::{compact_json, moment_text};

/// Narrowest column the grid accepts, for a column whose sampled content is empty.
const MIN_COLUMN_WIDTH: f32 = 32.0;

/// Width of the row-number column.
const ROW_NUMBER_WIDTH: f32 = 48.0;

/// Longest text a cell draws, in characters; the rest stays in the set for copy, viewer and export.
const DISPLAY_CHARS: usize = 256;

/// Longest text a cell summarising an array of scalars shows, in characters; the whole value stays in the set.
const SUMMARY_CHARS: usize = 60;

/// How strongly a cell whose field the search matched is tinted with the selection colour.
const MATCH_TINT: f32 = 0.35;

/// How many rows a double-clicked column edge measures to fit its column.
const FIT_SAMPLE_ROWS: usize = 200;

/// Screens of visible cells whose display forms the grid keeps: the forms of cells the scroll left
/// behind those screens are dropped.
const FORM_SCREENS: usize = 4;

/// Air between the number of a cell and the date that stands beside it.
const SPACING: f32 = 8.0;

/// What a caller that passes `None` keeps its selection in between frames.
const SELECTION_ID: &str = "result grid selection";

/// What the whole rows picked through the row-number column are kept under between frames.
const ROW_PICK_ID: &str = "result grid row pick";

/// Menu entry that copies the picked rows or block.
const COPY: &str = "Copy";

/// Menu entry that copies the picked rows or block with the header line first.
const COPY_WITH_HEADER: &str = "Copy with header";

/// What the fit of a grid's column widths to its window is kept under between frames.
const FIT_ID: &str = "result grid fit";

/// The ids of the grid's click targets hang off this: they name a place on screen, of which a
/// frame holds only the visible ones, and never a row of the set.
const PLACE_ID: &str = "result grid place";

/// The arrow keys that move the selection, with the step each one moves it by.
const ARROW_KEYS: [(egui::Key, isize, isize); 4] = [
    (egui::Key::ArrowUp, -1, 0),
    (egui::Key::ArrowDown, 1, 0),
    (egui::Key::ArrowLeft, 0, -1),
    (egui::Key::ArrowRight, 0, 1),
];

/// Menu entry of a column header that adds a filter for that column.
const FILTER_ON_COLUMN: &str = "Filter on column";

/// What the menu of a column header calls leaving that column out of the grid.
const HIDE_COLUMN: &str = "Hide column";

/// Menu entry of a cell that keeps the rows with the clicked value.
const FILTER_ON_VALUE: &str = "Filter on this value";

/// Menu entry of a cell that drops the rows with the clicked value.
const EXCLUDE_VALUE: &str = "Exclude this value";

/// Submenu of a cell that copies the rows in another form.
const COPY_AS: &str = "Copy as";

/// The cell the user picked: what a copy takes and what the arrow keys move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Display row of the cell, counted over the rows on screen; under a [`GridView::order`] the
    /// caller maps it to the row of the result set.
    pub row: usize,
    /// Column of the cell, not counting the row-number column.
    pub col: usize,
}

/// A cell-menu entry that follows the values of several columns of the row somewhere else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridLink {
    /// The columns whose cells carry the link; the entry is in the menu of each of them.
    pub cols: Vec<usize>,
    /// The text of the menu entry.
    pub label: String,
    /// Source rows whose menus leave the entry out.
    pub skip: Vec<usize>,
}

/// How a grid is drawn: in which row order, which column is sorted, and what its menus offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridView<'a> {
    /// Display row `i` shows source row `order[i]`; `None` draws the rows of the set in their own order.
    pub order: Option<&'a [u32]>,
    /// The column the rows are sorted on and whether that is descending; `None` while nothing is sorted.
    pub sorted: Option<(usize, bool)>,
    /// Whether the header and cell menus offer filtering.
    pub filterable: bool,
    /// The far corner of a block selected from the selected cell; `None` while one cell is selected.
    pub extent: Option<Selection>,
    /// The column whose cells lead somewhere else: clicking one selects the cell and asks the caller
    /// to open the row it is in. `None` while no column does.
    pub open: Option<usize>,
    /// Entries the cell menus add; one shows only on a row where none of its cells is NULL.
    pub links: &'a [GridLink],
    /// Cells to tint as changed since the last run, as (source row, column).
    pub changed: &'a [(usize, usize)],
    /// How a number, a date and a NULL are drawn, and what the plain copy hands over.
    pub formats: CellFormat,
    /// The column whose text is a place in a collection rather than a value: drawn weak, like the
    /// row numbers beside the grid.
    pub weak: Option<usize>,
    /// The columns hold fields of JSON documents (an Elasticsearch hit's `_source`): a cell holding an
    /// array or an object shows what it holds — `2 lines`, `{3 fields}`, `a, b, c` — in weak text,
    /// while the set keeps the raw JSON for copy, export and the value pane.
    pub documents: bool,
    /// The columns to draw, as indices into the set, in the order they are drawn; `None` draws every
    /// column of the set in the order the set has them. A column left out of the list is not drawn.
    pub columns: Option<&'a [usize]>,
    /// Whether the menu of a column header offers leaving that column out.
    pub hidable: bool,
}

/// What a click in the grid asks the caller to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridAction {
    /// The header of this column was clicked: cycle its sort.
    Sort(usize),
    /// `Filter on column` in the menu of this column's header.
    FilterColumn(usize),
    /// `Filter on this value` or `Exclude this value` in the menu of a cell; `row` is the source row.
    FilterValue {
        col: usize,
        row: usize,
        exclude: bool,
    },
    /// `Hide column` in the menu of this column's header: leave the column out of the grid.
    HideColumn(usize),
    /// The menu entry `links[link]` was clicked on source row `row`.
    Follow { link: usize, row: usize },
    /// A cell of [`GridView::open`] was clicked on source row `row`.
    Open { row: usize },
    /// An entry of the `Copy as` menu of a cell in column `col`.
    CopyAs { kind: CopyAs, col: usize },
    /// Shift-click or Shift+arrow moved the far corner of the selected block to this cell; `None`
    /// when a plain click or arrow ended the block.
    Extend(Option<Selection>),
}

/// Width per column: the widest of the header and the first `sample_rows` cells, `char_width` per character, clamped to `[min, max]`.
pub fn column_widths(
    rs: &ResultSet,
    sample_rows: usize,
    char_width: f32,
    min: f32,
    max: f32,
    formats: CellFormat,
    documents: bool,
) -> Vec<f32> {
    let rows = rs.row_count().min(sample_rows);
    let null_chars = formats.null.text().chars().count();
    let types = column_types(rs, formats);
    rs.columns()
        .iter()
        .enumerate()
        .map(|(col, column)| {
            let mut chars = column.name.chars().count();
            for row in 0..rows {
                let cell = rs.cell(row, col);
                chars = chars.max(cell.map_or(null_chars, |text| {
                    let ty = column_type(&types, col);
                    let shown = dress(text, formats, ty, documents, &column.name).shown;
                    // the date beside an epoch cell is drawn as a second label: the column has to
                    // hold it too, or the suffix the user reads the cell for is elided away
                    shown.as_deref().unwrap_or(text).chars().count()
                        + moment_text(text).map_or(0, |moment| moment.chars().count() + 1)
                }));
            }
            (chars as f32 * char_width).clamp(min, max)
        })
        .collect()
}

/// What the display transform makes of one cell's text; every field `None` or false leaves the cell
/// drawn from the set's own bytes.
#[derive(Default)]
struct Dress {
    /// The text drawn in the cell; `None` draws the cell's own text.
    shown: Option<String>,
    /// The drawn text leaves something out: a hover shows the cell's own text.
    hover_raw: bool,
    /// The drawn text counts what the cell holds instead of spelling it out: drawn weak.
    weak: bool,
}

/// What a cell of a column shows: the summary of a document field, an instant of a `date` column
/// without its seconds and zone, the text in the format the user picked, a JSON document on one
/// line. None of them is rebuilt when the cell is already drawn as the server sent it.
fn dress(text: &str, formats: CellFormat, ty: ColumnType, documents: bool, column: &str) -> Dress {
    if documents && let Some(summary) = document_summary(text, column) {
        return Dress {
            shown: Some(summary),
            hover_raw: true,
            weak: true,
        };
    }
    let instant = instant_text(text, ty);
    let base = instant.as_deref().unwrap_or(text);
    let formatted = formats.display(base, ty);
    let compact = multi_line(&formatted)
        .then(|| compact_json(&formatted))
        .flatten();
    Dress {
        shown: compact.or((formatted != text).then(|| formatted.into_owned())),
        hover_raw: instant.is_some(),
        weak: false,
    }
}

/// The summary of a cell holding a JSON array or object: `N <field>` for an array of objects, the
/// items joined for any other array, `{N fields}` for an object; None when the cell holds neither.
fn document_summary(text: &str, column: &str) -> Option<String> {
    if !opens_document(text) {
        return None;
    }
    match serde_json::from_str::<Value>(text).ok()? {
        Value::Array(items) => Some(array_summary(&items, column)),
        Value::Object(fields) => Some(format!(
            "{{{} {}}}",
            fields.len(),
            if fields.len() == 1 { "field" } else { "fields" }
        )),
        _ => None,
    }
}

/// What an array of a document field shows: `N <field>` when every item is an object, named by the
/// last part of the column and singular for one item; the items joined with `, `, cut short, for
/// anything else.
fn array_summary(items: &[Value], column: &str) -> String {
    if items.iter().all(Value::is_object) {
        let field = column.rsplit('.').next().unwrap_or(column);
        let name = if items.len() == 1 {
            singular(field)
        } else {
            plural(field)
        };
        return format!("{} {name}", items.len());
    }
    let mut joined = String::new();
    for item in items {
        if !joined.is_empty() {
            joined.push_str(", ");
        }
        match item {
            Value::String(text) => joined.push_str(text),
            other => joined.push_str(&other.to_string()),
        }
        if joined.chars().count() >= SUMMARY_CHARS {
            break;
        }
    }
    cut_at(&joined, SUMMARY_CHARS)
}

/// The field name read as one thing: `lines` → `line`, `cities` → `city`, `statuses` → `status`. A
/// name that is no regular plural (`status`, `data`, `menu`) keeps its own spelling: guessing at an
/// irregular singular cuts real words in half, and the count in front of it already says one.
fn singular(field: &str) -> String {
    if let Some(stem) = field.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if let Some(stem) = field.strip_suffix("es")
        && (stem.ends_with(['s', 'x', 'z']) || stem.ends_with("ch") || stem.ends_with("sh"))
    {
        return stem.to_owned();
    }
    match field.strip_suffix('s') {
        Some(stem) if !stem.is_empty() && !stem.ends_with(['s', 'u']) => stem.to_owned(),
        _ => field.to_owned(),
    }
}

/// The field name read as more than one thing: `line` → `lines`, `box` → `boxes`, `city` → `cities`;
/// a field already spelled as a plural (`lines`) is spelled as it came.
fn plural(field: &str) -> String {
    if singular(field) != field {
        return field.to_owned();
    }
    if field.ends_with(['s', 'x', 'z']) || field.ends_with("ch") || field.ends_with("sh") {
        return format!("{field}es");
    }
    match field.strip_suffix('y') {
        Some(stem) if !stem.is_empty() && !stem.ends_with(['a', 'e', 'i', 'o', 'u']) => {
            format!("{stem}ies")
        }
        _ => format!("{field}s"),
    }
}

/// `text` cut to `chars` characters, with `…` where it was cut.
fn cut_at(text: &str, chars: usize) -> String {
    let end = text
        .char_indices()
        .nth(chars)
        .map_or(text.len(), |(end, _)| end);
    if end == text.len() {
        return text.to_owned();
    }
    format!("{}…", &text[..end])
}

/// The text an instant of a `date` column shows: `YYYY-MM-DD HH:MM`, its `T`, seconds, fraction and
/// zone left out; None when `text` is no such instant.
fn instant_text(text: &str, ty: ColumnType) -> Option<String> {
    instant_like(text, ty).then(|| format!("{} {}", &text[..10], &text[11..16]))
}

/// Whether `text` opens with an instant as Elasticsearch writes one in a `date` column: an ISO day, a
/// `T`, a time of day, and after the minute only a terminator — nothing, a zone, or seconds that a
/// fraction or zone may follow. The cheap look before [`instant_text`] cuts one; a `date` field holds
/// whatever the source sent, which is why the whole shape is checked before a byte of it is cut.
fn instant_like(text: &str, ty: ColumnType) -> bool {
    let bytes = text.as_bytes();
    ty == ColumnType::Date
        && bytes.len() >= 16
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && digits(&bytes[0..4])
        && digits(&bytes[5..7])
        && digits(&bytes[8..10])
        && digits(&bytes[11..13])
        && digits(&bytes[14..16])
        && match &bytes[16..] {
            [] | [b'Z' | b'+' | b'-', ..] => true,
            [b':', tens, ones, rest @ ..] => {
                digits(&[*tens, *ones])
                    && match rest {
                        [] | [b'Z' | b'+' | b'-', ..] => true,
                        [b'.', tenth, ..] => tenth.is_ascii_digit(),
                        _ => false,
                    }
            }
            _ => false,
        }
}

/// Whether every byte is an ASCII digit.
fn digits(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_digit)
}

/// The display forms of the cells a grid draws: a cell whose text needs a display transform gets one
/// once, and every frame that draws that cell reads the form it was given. A cell the formats and
/// the value view leave alone is drawn from the set's own bytes and never comes in here. The set
/// holds [`FORM_SCREENS`] screens of visible cells: a form for a cell the scroll left behind them is
/// dropped, so scrolling a big set costs a window of forms and not one entry per cell ever drawn.
#[derive(Clone, Default)]
pub struct Forms {
    /// The cell format the forms were built for: another format starts over.
    formats: Option<CellFormat>,
    /// Source row and column → the form built there.
    cells: HashMap<(u32, u32), Form>,
    /// The cells of `cells`, oldest form first: the window closes by dropping from the front.
    order: VecDeque<(u32, u32)>,
    /// Forms built so far; a test reads it to see a cell is built once, not per frame.
    #[cfg(test)]
    built: usize,
}

/// What one cell shows, built from the cell text it holds.
#[derive(Clone)]
struct Form {
    /// Address and length of the text the form was built from: a cell read again with other text
    /// is built again.
    from: (usize, usize),
    /// The text drawn in the cell.
    shown: String,
    /// The date the text stands for; empty when it is no moment.
    moment: String,
    /// The drawn text leaves something out: a hover shows the cell's own text.
    hover_raw: bool,
    /// The drawn text counts what the cell holds instead of spelling it out: drawn weak.
    weak: bool,
}

/// What the grid draws for one cell, borrowed from the cell's own text or from the form built for it.
struct Shown<'a> {
    /// The text drawn in the cell.
    text: Cow<'a, str>,
    /// The date drawn beside it when its text stands for a moment.
    moment: Option<&'a str>,
    /// The text a hover explains the cell with.
    hover: &'a str,
    /// The cell is drawn weak, as the row numbers beside the grid are.
    weak: bool,
}

impl Forms {
    /// Retires every form: the next frame builds the ones it draws.
    pub fn clear(&mut self) {
        self.cells.clear();
        self.order.clear();
    }

    /// Closes the window on the `cells` cells the grid laid out last frame: the forms of the cells
    /// before them go, oldest first, so a scroll keeps [`FORM_SCREENS`] screens of forms instead of
    /// one entry per cell it ever passed.
    fn keep_window(&mut self, cells: usize) {
        let retire = self.order.len().saturating_sub(cells);
        for _ in 0..retire {
            if let Some(oldest) = self.order.pop_front() {
                self.cells.remove(&oldest);
            }
        }
    }

    /// What the cell at source row `row`, column `col` shows, and the date beside it when its text
    /// stands for a moment: the set's own bytes when nothing is done to them, and the form built for
    /// that cell once, read back every frame after.
    fn of<'a>(
        &'a mut self,
        (row, col): (usize, usize),
        text: &'a str,
        formats: CellFormat,
        ty: ColumnType,
        documents: bool,
        column: &str,
    ) -> Shown<'a> {
        if !needs_form(text, formats, ty, documents) {
            return Shown {
                text: Cow::Borrowed(text),
                moment: None,
                hover: text,
                weak: false,
            };
        }
        if self.formats != Some(formats) {
            self.clear();
            self.formats = Some(formats);
        }
        let from = (text.as_ptr() as usize, text.len());
        let key = (row as u32, col as u32);
        if self.cells.get(&key).is_none_or(|form| form.from != from) {
            #[cfg(test)]
            {
                self.built += 1;
            }
            let fresh = self
                .cells
                .insert(key, build(from, text, formats, ty, documents, column))
                .is_none();
            if fresh {
                self.order.push_back(key);
            }
        }
        let form = &self.cells[&key];
        Shown {
            text: Cow::Borrowed(&form.shown),
            moment: (!form.moment.is_empty()).then_some(form.moment.as_str()),
            hover: if form.hover_raw { text } else { &form.shown },
            weak: form.weak,
        }
    }
}

/// Whether a cell's text needs anything done to it: a format that changes it, digits of the length a
/// moment has, an instant of a `date` column, or a JSON document the grid summarises or draws on one
/// line. All of them are read off the text without building anything, so a plain cell costs nothing
/// it did not cost before.
fn needs_form(text: &str, formats: CellFormat, ty: ColumnType, documents: bool) -> bool {
    !formats.is_canonical()
        || moment_like(text)
        || instant_like(text, ty)
        || (opens_document(text) && (documents || multi_line(text)))
}

/// Whether `text` can stand for a moment at all: digits only, of the length a count of seconds or of
/// milliseconds has. The cheap look before [`moment_text`] parses one and writes the date.
fn moment_like(text: &str) -> bool {
    let text = text.trim();
    (text.len() == 10 || text.len() == 13) && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `text` opens like a JSON object or array.
fn opens_document(text: &str) -> bool {
    text.trim_start().starts_with(['{', '['])
}

/// Whether the cell holds text over more than one line: the look stops where the drawn text stops,
/// so a megabyte cell is never scanned whole for a line break it would never show.
fn multi_line(text: &str) -> bool {
    let head = head_end(text);
    text[..head].contains('\n')
}

/// The byte just past the characters a cell draws.
fn head_end(text: &str) -> usize {
    text.char_indices()
        .nth(DISPLAY_CHARS)
        .map_or(text.len(), |(end, _)| end)
}

/// The form of a cell that needs one, built once per cell: the text the display transform draws,
/// how it is read back, and the date its text stands for when it is a moment.
fn build(
    from: (usize, usize),
    text: &str,
    formats: CellFormat,
    ty: ColumnType,
    documents: bool,
    column: &str,
) -> Form {
    let dressed = dress(text, formats, ty, documents, column);
    Form {
        from,
        shown: dressed.shown.unwrap_or_else(|| text.to_owned()),
        moment: moment_text(text).unwrap_or_default(),
        hover_raw: dressed.hover_raw,
        weak: dressed.weak,
    }
}

/// The server type of every column, for the display transform; empty when nothing in the frame reads
/// a type: the formats draw what the server sent and no column can hold an instant.
fn column_types(rs: &ResultSet, formats: CellFormat) -> Vec<ColumnType> {
    if formats.is_canonical() && !rs.columns().iter().any(holds_instant) {
        return Vec::new();
    }
    rs.columns()
        .iter()
        .map(|column| ColumnType::parse(&column.type_name))
        .collect()
}

/// Whether a column's server type can hold an instant: the one type the display transform reads even
/// while the formats draw what the server sent. Four ASCII bytes are the cheapest look that tells.
fn holds_instant(column: &ColumnMeta) -> bool {
    let name = column.type_name.as_bytes();
    name.len() >= 4 && name[..4].eq_ignore_ascii_case(b"date")
}

/// The type of column `col` as far as the display transform cares: `Other` when nothing is transformed.
fn column_type(types: &[ColumnType], col: usize) -> ColumnType {
    types.get(col).copied().unwrap_or(ColumnType::Other)
}

/// The whole rows picked through the row-number column, as display rows.
#[derive(Clone, Default)]
struct RowPick {
    /// The row a Shift-click extends from: the last row clicked without Shift.
    anchor: usize,
    /// The picked rows.
    rows: BTreeSet<usize>,
    /// Row count, column count and sort of the grid the rows were picked in: another grid or
    /// order gives the display rows another meaning, so the pick is dropped.
    shape: (usize, usize, Option<(usize, bool)>),
}

impl RowPick {
    /// Applies a click on the row-number cell of display row `row`: Shift extends from the anchor,
    /// Ctrl/Cmd toggles the row, a plain click picks only this row.
    fn click(&mut self, row: usize, modifiers: egui::Modifiers) {
        if modifiers.shift {
            let (from, to) = (self.anchor.min(row), self.anchor.max(row));
            if !modifiers.command {
                self.rows.clear();
            }
            self.rows.extend(from..=to);
        } else if modifiers.command {
            if !self.rows.remove(&row) {
                self.rows.insert(row);
            }
            self.anchor = row;
        } else {
            self.rows.clear();
            self.rows.insert(row);
            self.anchor = row;
        }
    }
}

/// What the grid remembers about the widths the caller passed, to tell a window that grew from a
/// column the user dragged.
#[derive(Clone, Default)]
struct GridFit {
    /// The widths the caller passed last frame: other widths, not written by a drag here, are
    /// another result set.
    base: Vec<f32>,
    /// Whether the user dragged a column: from then on the grid draws the widths as they are.
    dragged: bool,
}

/// The sampled `widths` stretched so that the grid fills `room` points; never narrower than sampled.
fn stretched(widths: &[f32], room: f32) -> Vec<f32> {
    let sum: f32 = widths.iter().sum();
    let scale = if sum > 0.0 {
        (room / sum).max(1.0)
    } else {
        1.0
    };
    widths.iter().map(|width| width * scale).collect()
}

/// Draws the grid; clicking a cell selects it, clicking a header asks to sort that column, and
/// right-clicking a header or a cell offers filtering while [`GridView::filterable`] is on. Returns
/// the selection after this frame and what the grid asks for.
///
/// Only the columns inside the view are laid out; spacers stand in for the rest. Until a column is
/// dragged, the columns are stretched to fill the window. Dragging the right edge of a header writes
/// the widths on screen, with the new one, into `widths`, and those are drawn as they are from then on.
///
/// A caller that passes `Some` owns the selection and nothing is kept here. A caller that passes
/// `None` every frame keeps it in egui's state under [`SELECTION_ID`], which every grid in this
/// [`egui::Ui`] shares: switching result set or running a new query keeps a selection that still fits.
pub fn show_grid(
    ui: &mut egui::Ui,
    rs: &ResultSet,
    widths: &mut [f32],
    selected: Option<Selection>,
    view: &GridView<'_>,
    forms: &mut Forms,
) -> (Option<Selection>, Option<GridAction>) {
    debug_assert_eq!(
        widths.len(),
        rs.columns().len(),
        "one width per column, otherwise cells land in the wrong column"
    );
    let row_height = ui.text_style_height(&egui::TextStyle::Body);
    // a header button pads its text above and below: a row of one text line would clip it.
    let header_height = row_height + 2.0 * ui.spacing().button_padding.y;
    // a grid cell is clicked to be selected and to open its menu, not to select its text: a
    // selectable label would take that click.
    ui.style_mut().interaction.selectable_labels = false;
    let rows = display_rows(rs, view.order);
    let cols = rs.columns().len();
    // the columns the grid draws, as indices into the set, in the order it draws them: an index tab
    // whose view hides or reorders fields names its own list, every other grid draws the set's
    // columns as they came in, which costs no list of its own
    let drawn: Vec<usize>;
    let layout = match view.columns {
        Some(order) => {
            drawn = order.iter().copied().filter(|col| *col < cols).collect();
            Layout::Drawn(&drawn)
        }
        None => Layout::Set(cols),
    };
    // the server type behind each column, once a frame, for the cells the display transform touches
    let types = column_types(rs, view.formats);
    let null_text = view.formats.null.text();
    let match_col = rs
        .columns()
        .iter()
        .position(|column| column.type_name == MATCH_TYPE);

    let state_id = ui.make_persistent_id(SELECTION_ID);
    let stored = ui
        .ctx()
        .data(|data| data.get_temp::<Option<Selection>>(state_id));
    let mut selection = selected
        .or(stored.flatten())
        .filter(|cell| cell.row < rows && layout.holds(cell.col));
    let extent = view
        .extent
        .filter(|cell| cell.row < rows && layout.holds(cell.col));

    let pick_id = ui.make_persistent_id(ROW_PICK_ID);
    let shape = (rows, layout.len(), view.sorted);
    let mut pick = ui
        .ctx()
        .data(|data| data.get_temp::<RowPick>(pick_id))
        .filter(|pick| pick.shape == shape)
        .unwrap_or(RowPick {
            shape,
            ..RowPick::default()
        });

    let mut moved = None;
    let mut asked = None;
    if ui.rect_contains_pointer(ui.available_rect_before_wrap())
        && (selection.is_some() || !pick.rows.is_empty())
    {
        let step = selection.and_then(|current| {
            ui.input_mut(|input| arrow_move(input, current, extent, rows, &layout))
        });
        if let Some((target, extend)) = step {
            pick.rows.clear();
            moved = Some(target);
            if extend {
                asked = Some(GridAction::Extend(Some(target)));
            } else {
                selection = Some(target);
                if extent.is_some() {
                    asked = Some(GridAction::Extend(None));
                }
            }
        }
        copy_shortcut(ui, rs, view, selection, extent, &pick, &types);
    }

    let modifiers = ui.input(|input| input.modifiers);
    let shift_held = modifiers.shift;
    // columns nobody dragged fill the window: they are widened with it and given their width again.
    let fit_id = ui.make_persistent_id(FIT_ID);
    // the base of the ids the grid's click targets carry: they name a place on the screen
    let place = ui.make_persistent_id(PLACE_ID);
    let mut fit = ui
        .ctx()
        .data(|data| data.get_temp::<GridFit>(fit_id))
        .unwrap_or_default();
    if fit.base != widths {
        fit = GridFit {
            base: widths.to_vec(),
            dragged: false,
        };
    }
    let gaps = ui.spacing().item_spacing.x * layout.len() as f32;
    let room =
        ui.available_width() - ROW_NUMBER_WIDTH - gaps - ui.spacing().scroll.allocated_width();
    // the widths are kept per column of the set; the grid lays them out in the order it draws them
    let in_order = layout.drawn_widths(widths);
    let given = if fit.dragged {
        in_order
    } else {
        stretched(&in_order, room)
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut drag = None;
    let mut fitted = None;
    // the cells this frame lays out: the rows the table draws times the columns it draws
    let mut drawn_cells = 0_usize;
    // which row slot of the window the table is drawing: the click targets below are named by it,
    // and a frame only ever draws as many slots as fit on screen
    let mut slots = 0_usize;
    egui::ScrollArea::horizontal().show(ui, |ui| {
        let spacing = ui.spacing().item_spacing.x;
        let lefts = column_lefts(&given, spacing);
        let columns_left = ui.cursor().min.x + ROW_NUMBER_WIDTH + spacing;
        let clip = ui.clip_rect();
        let shown = visible_columns(
            &lefts,
            egui::Rangef::new(clip.left() - columns_left, clip.right() - columns_left),
        );
        let leading = (shown.start > 0).then(|| lefts[shown.start] - spacing);
        let trailing =
            (shown.end < layout.len()).then(|| lefts[layout.len()] - lefts[shown.end] - spacing);

        // the cells still sense clicks, so the row under the pointer is painted as hovered, but
        // they no longer ask for focus: egui keeps a rect for every focus-interested id it has
        // ever seen, and the id a table gives a cell names its row. The grid's own click targets
        // below carry an id per place on screen, of which there are only as many as the window.
        let mut table = egui_extras::TableBuilder::new(ui)
            .striped(true)
            .sense(egui::Sense::CLICK);
        if let Some(cell) = moved {
            table = table.scroll_to_row(cell.row, None);
        }
        table = table.column(egui_extras::Column::exact(ROW_NUMBER_WIDTH));
        if let Some(width) = leading {
            table = table.column(egui_extras::Column::exact(width));
        }
        for at in shown.clone() {
            table = table.column(egui_extras::Column::exact(drawn_width(given[at])));
        }
        if let Some(width) = trailing {
            table = table.column(egui_extras::Column::exact(width));
        }

        let mut header_rects = Vec::with_capacity(shown.len());
        table
            .header(header_height, |mut header| {
                header.col(|ui| {
                    ui.strong("#");
                });
                if leading.is_some() {
                    header.col(|_| {});
                }
                for at in shown.clone() {
                    let col = layout.col(at);
                    let name = rs.columns()[col].name.as_str();
                    let sorted = view.sorted.filter(|(sorted, _)| *sorted == col);
                    // an unsorted header is painted from the column name itself, without a copy.
                    let label = match sorted {
                        Some((_, descending)) => RichText::new(format!(
                            "{} {name}",
                            if descending {
                                icons::SORT_DESCENDING
                            } else {
                                icons::SORT_ASCENDING
                            },
                        ))
                        .strong(),
                        None => RichText::new(name).strong(),
                    };
                    let mut header_cell = None;
                    let (rect, _) = header.col(|ui| {
                        header_cell = Some(
                            ui.add(
                                egui::Button::new(label)
                                    .frame(false)
                                    .truncate()
                                    .min_size(ui.available_size()),
                            ),
                        );
                    });
                    header_rects.push((at, rect));
                    // the button fills the header cell, so its response is the cell's: a click
                    // anywhere in the header sorts the column.
                    if let Some(response) = header_cell
                        && Some(col) != match_col
                    {
                        if response.clicked() {
                            asked = Some(GridAction::Sort(col));
                        }
                        if view.filterable {
                            response.context_menu(|ui| {
                                if ui.button(FILTER_ON_COLUMN).clicked() {
                                    asked = Some(GridAction::FilterColumn(col));
                                    ui.close();
                                }
                                if view.hidable && ui.button(HIDE_COLUMN).clicked() {
                                    asked = Some(GridAction::HideColumn(col));
                                    ui.close();
                                }
                            });
                        }
                    }
                }
                if trailing.is_some() {
                    header.col(|_| {});
                }
            })
            .body(|body| {
                body.rows(row_height, rows, |mut row| {
                    drawn_cells += shown.len();
                    let slot = slots;
                    slots += 1;
                    let display = row.index();
                    let source = source_row(view.order, display);
                    row.set_selected(pick.rows.contains(&display));
                    row.col(|ui| {
                        // the row number's click target, named by the slot it is drawn in
                        let number = ui.interact(
                            ui.max_rect(),
                            place.with(("row", slot)),
                            egui::Sense::click(),
                        );
                        ui.weak((display + 1).to_string());
                        if number.clicked() {
                            pick.click(display, modifiers);
                        }
                        number.context_menu(|ui| {
                            if pick.rows.contains(&display) {
                                copy_menu(ui, rs, view, &pick, selection, extent);
                            }
                        });
                    });
                    if leading.is_some() {
                        row.col(|_| {});
                    }
                    let lines = match_col
                        .and_then(|col| rs.cell(source, col))
                        .map(match_lines)
                        .unwrap_or_default();
                    let matched = matched_columns(rs, &lines);
                    for at in shown.clone() {
                        let col = layout.col(at);
                        let cell = Selection { row: display, col };
                        row.set_selected(
                            pick.rows.contains(&display)
                                || selection == Some(cell)
                                || in_block(selection, extent, cell),
                        );
                        let is_changed = view.changed.contains(&(source, col));
                        let is_matched = matched.contains(&col);
                        row.col(|ui| {
                            // the cell's own click target, named by the place it is drawn at: the
                            // row slot of the window and the column laid out, never by the row of
                            // the set, so a scroll reuses these ids instead of leaving one behind
                            // for every row it passes. It comes before the text: the text stays on
                            // top of it, as the table's own cell was, so a hover still reads it.
                            let response = ui.interact(
                                ui.max_rect(),
                                place.with(("cell", slot, at)),
                                egui::Sense::click(),
                            );
                            if is_changed {
                                ui.painter().rect_filled(
                                    ui.max_rect(),
                                    0.0,
                                    ui.visuals().warn_fg_color.gamma_multiply(0.25),
                                );
                            }
                            if is_matched {
                                ui.painter().rect_filled(
                                    ui.max_rect(),
                                    0.0,
                                    ui.visuals().selection.bg_fill.gamma_multiply(MATCH_TINT),
                                );
                            }
                            match rs.cell(source, col) {
                                Some(_) if Some(col) == match_col => {
                                    show_match(ui, &font, &lines);
                                }
                                Some(text) => {
                                    // a plain cell is drawn from the set's own bytes; only a cell the
                                    // formats, the value view or a document summary change is looked
                                    // at, and then once, so no cell is parsed, rebuilt or copied per
                                    // frame
                                    let shown = forms.of(
                                        (source, col),
                                        text,
                                        view.formats,
                                        column_type(&types, col),
                                        view.documents,
                                        &rs.columns()[col].name,
                                    );
                                    draw_cell_text(
                                        ui,
                                        &font,
                                        &display_text(&shown.text),
                                        shown.moment,
                                        shown.hover,
                                        view.weak == Some(col) || shown.weak,
                                    );
                                }
                                None => {
                                    if !null_text.is_empty() {
                                        ui.weak(null_text);
                                    }
                                }
                            }
                            // a cell that leads somewhere else says so with the cursor that waits on it
                            let response = if Some(col) == view.open {
                                response.on_hover_cursor(egui::CursorIcon::PointingHand)
                            } else {
                                response
                            };
                            if response.clicked() {
                                pick.rows.clear();
                                if shift_held && selection.is_some() {
                                    asked = Some(GridAction::Extend(Some(cell)));
                                } else {
                                    selection = Some(cell);
                                    if extent.is_some() {
                                        asked = Some(GridAction::Extend(None));
                                    }
                                }
                                // a cell that leads somewhere else: the click that selects it also
                                // asks for its row, unless that click ended a selected block
                                if Some(col) == view.open && asked.is_none() {
                                    asked = Some(GridAction::Open { row: source });
                                }
                            }
                            response.context_menu(|ui| {
                                if pick.rows.contains(&display) || in_block(selection, extent, cell)
                                {
                                    copy_menu(ui, rs, view, &pick, selection, extent);
                                }
                                if view.filterable && Some(col) != match_col {
                                    if ui.button(FILTER_ON_VALUE).clicked() {
                                        asked = Some(GridAction::FilterValue {
                                            col,
                                            row: source,
                                            exclude: false,
                                        });
                                        ui.close();
                                    }
                                    if ui.button(EXCLUDE_VALUE).clicked() {
                                        asked = Some(GridAction::FilterValue {
                                            col,
                                            row: source,
                                            exclude: true,
                                        });
                                        ui.close();
                                    }
                                }
                                for (link, entry) in view.links.iter().enumerate() {
                                    if entry.cols.contains(&col)
                                        && !entry.skip.contains(&source)
                                        && entry.cols.iter().all(|&c| rs.cell(source, c).is_some())
                                        && ui.button(&entry.label).clicked()
                                    {
                                        asked = Some(GridAction::Follow { link, row: source });
                                        ui.close();
                                    }
                                }
                                ui.menu_button(COPY_AS, |ui| {
                                    for kind in CopyAs::ALL {
                                        if ui.button(kind.label()).clicked() {
                                            asked = Some(GridAction::CopyAs { kind, col });
                                            ui.close();
                                        }
                                    }
                                });
                            });
                        });
                    }
                    row.set_selected(false);
                    if trailing.is_some() {
                        row.col(|_| {});
                    }
                });
            });
        // the window closes on what this frame laid out: the forms of the rows the scroll left
        // behind it go, so a big set costs a window of forms rather than one entry per cell drawn
        forms.keep_window(FORM_SCREENS * drawn_cells);

        for (at, rect) in header_rects {
            let (delta, double_clicked) = resize_handle(ui, at, rect, spacing);
            if delta != 0.0 {
                drag = Some((at, delta));
            }
            if double_clicked {
                fitted = Some(at);
            }
        }
        // the target column may lie outside the columns laid out this frame, so its place comes
        // from the widths; the table has already scrolled to its row.
        if let Some(cell) = moved
            && let Some(at) = layout.at(cell.col)
        {
            let left = columns_left + lefts[at];
            let target =
                egui::Rect::from_x_y_ranges(left..=left + drawn_width(given[at]), clip.y_range());
            ui.scroll_to_rect_animation(target, None, egui::style::ScrollAnimation::none());
        }
    });

    // the first drag starts from the widths on screen, stretched or not, and keeps them from then on.
    if let Some((at, delta)) = drag {
        layout.put_widths(widths, &given);
        let col = layout.col(at);
        widths[col] = drawn_width(widths[col] + delta);
        fit = GridFit {
            base: widths.to_vec(),
            dragged: true,
        };
    }
    // a double click on the edge fits the column to its widest sampled text, up to the window.
    if let Some(at) = fitted {
        let char_width = text_width(ui, &font, "0");
        let fit_to = column_widths(
            rs,
            FIT_SAMPLE_ROWS,
            char_width,
            MIN_COLUMN_WIDTH,
            room.max(MIN_COLUMN_WIDTH),
            view.formats,
            view.documents,
        )[layout.col(at)];
        layout.put_widths(widths, &given);
        widths[layout.col(at)] = fit_to;
        fit = GridFit {
            base: widths.to_vec(),
            dragged: true,
        };
    }
    ui.ctx().data_mut(|data| data.insert_temp(fit_id, fit));
    ui.ctx().data_mut(|data| data.insert_temp(pick_id, pick));
    if selected.is_none() {
        ui.ctx()
            .data_mut(|data| data.insert_temp(state_id, selection));
    }
    (selection, asked)
}

/// Draws one cell's text: cut to the width the column has, and `hover` — the cell as the set holds
/// it, or what is drawn — on hover.
fn draw_cell_text(
    ui: &mut egui::Ui,
    font: &egui::FontId,
    shown: &str,
    moment: Option<&str>,
    hover: &str,
    weak: bool,
) {
    // the date keeps the room it needs and the number gives way: the date is what the user reads
    // the cell for, and a number cut in half is still the number it was
    let room = ui.available_width() - moment.map_or(0.0, |at| text_width(ui, font, at) + SPACING);
    let fitted = elide_middle(shown, room, |text| text_width(ui, font, text));
    let visuals = ui.visuals();
    let mut job = egui::text::LayoutJob::default();
    job.append(
        fitted.as_ref(),
        0.0,
        egui::TextFormat::simple(
            font.clone(),
            if weak {
                visuals.weak_text_color()
            } else {
                visuals.text_color()
            },
        ),
    );
    if let Some(moment) = moment {
        job.append(
            moment,
            SPACING,
            egui::TextFormat::simple(font.clone(), visuals.weak_text_color()),
        );
    }
    // the hover text is borrowed: nothing is built for a cell the user is only looking at
    ui.add(egui::Label::new(job).truncate())
        .on_hover_text(hover);
}

/// What a cell shows: its first line, cut to [`DISPLAY_CHARS`] characters, with `…` where it was cut.
fn display_text(text: &str) -> std::borrow::Cow<'_, str> {
    // look for a line break only inside the first characters: a megabyte cell is never scanned whole.
    let head_end = head_end(text);
    let cut = text[..head_end].find(['\n', '\r']).unwrap_or(head_end);
    if cut == text.len() {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(format!("{}…", &text[..cut]))
    }
}

/// Draws a `match` cell: the first highlighted field and its fragment, the matched parts strong on
/// the selection colour; hovering shows every highlighted field. The markers are never drawn.
fn show_match(ui: &mut egui::Ui, font: &egui::FontId, lines: &[MatchLine<'_>]) {
    let visuals = ui.visuals();
    let plain = egui::TextFormat::simple(font.clone(), visuals.text_color());
    let mut job = egui::text::LayoutJob::default();
    if let Some(first) = lines.first() {
        job.append(
            &format!("{}: ", first.field),
            0.0,
            egui::TextFormat::simple(font.clone(), visuals.weak_text_color()),
        );
        let strong = egui::TextFormat {
            color: visuals.strong_text_color(),
            background: visuals.selection.bg_fill,
            ..plain.clone()
        };
        let mut at = 0;
        for range in &first.marked {
            job.append(&first.text[at..range.start], 0.0, plain.clone());
            job.append(&first.text[range.clone()], 0.0, strong.clone());
            at = range.end;
        }
        job.append(&first.text[at..], 0.0, plain);
    }
    ui.add(egui::Label::new(job).truncate()).on_hover_ui(|ui| {
        for line in lines {
            ui.label(format!("{}: {}", line.field, line.text));
        }
    });
}

/// The columns of `rs` the fields of a `match` cell's `lines` fall in: a field's own column, else
/// the column of the field it is a sub-field of (`name.keyword` falls in `name`).
fn matched_columns(rs: &ResultSet, lines: &[MatchLine<'_>]) -> Vec<usize> {
    let columns = rs.columns();
    lines
        .iter()
        .filter_map(|line| {
            let mut field = line.field;
            loop {
                if let Some(col) = columns.iter().position(|column| column.name == field) {
                    return Some(col);
                }
                field = field.rsplit_once('.')?.0;
            }
        })
        .collect()
}

/// The rows the grid draws: the rows of the set, or as many as `order` permutes.
fn display_rows(rs: &ResultSet, order: Option<&[u32]>) -> usize {
    order.map_or(rs.row_count(), |order| order.len().min(rs.row_count()))
}

/// The row of the set behind display row `row`: `order[row]`, or `row` itself without an order.
fn source_row(order: Option<&[u32]>, row: usize) -> usize {
    order.map_or(row, |order| order[row] as usize)
}

/// The width a column is drawn at: its own, but never under [`MIN_COLUMN_WIDTH`].
fn drawn_width(width: f32) -> f32 {
    width.max(MIN_COLUMN_WIDTH)
}

/// Where each column starts, measured from the left edge of the first one, with `spacing` between
/// columns; one entry more than `widths`, the last being where a column after the last would start.
fn column_lefts(widths: &[f32], spacing: f32) -> Vec<f32> {
    let mut lefts = Vec::with_capacity(widths.len() + 1);
    let mut left = 0.0;
    lefts.push(left);
    for width in widths {
        left += drawn_width(*width) + spacing;
        lefts.push(left);
    }
    lefts
}

/// The columns that reach into `view`, a span measured like `lefts`.
fn visible_columns(lefts: &[f32], view: egui::Rangef) -> std::ops::Range<usize> {
    let cols = lefts.len() - 1;
    let first = lefts[1..].partition_point(|end| *end <= view.min);
    let end = lefts[..cols].partition_point(|start| *start < view.max);
    first..end.max(first)
}

/// The drag handle on the right edge of the header cell `rect` of column `col`; returns how far it
/// was dragged this frame and whether it was double-clicked.
fn resize_handle(ui: &mut egui::Ui, col: usize, rect: egui::Rect, spacing: f32) -> (f32, bool) {
    let x = rect.right() + spacing * 0.5;
    let grab = ui.style().interaction.resize_grab_radius_side;
    let handle = egui::Rect::from_x_y_ranges(x - grab..=x + grab, rect.y_range());
    let response = ui.interact(
        handle,
        ui.make_persistent_id(("grid column resize", col)),
        egui::Sense::click_and_drag(),
    );
    let stroke = if response.dragged() {
        ui.visuals().widgets.active.bg_stroke
    } else if response.hovered() {
        ui.visuals().widgets.hovered.bg_stroke
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
    }
    ui.painter().vline(x, rect.y_range(), stroke);
    let delta = if response.dragged() {
        response.drag_delta().x
    } else {
        0.0
    };
    (delta, response.double_clicked())
}

/// TSV of one row (no header), for Ctrl+C on a row.
pub fn row_tsv(rs: &ResultSet, row: usize, formats: CellFormat) -> String {
    tsv_lines(rs, None, row..row + 1, formats)
        .into_iter()
        .nth(1)
        .unwrap_or_default()
}

/// The TSV lines of display rows `rows` under `order`, the header line first, cells in `formats`'
/// display form; the one place the grid builds TSV, through the copy writer of the export.
fn tsv_lines(
    rs: &ResultSet,
    order: Option<&[u32]>,
    rows: std::ops::Range<usize>,
    formats: CellFormat,
) -> Vec<String> {
    let mut out = Vec::new();
    if copy_tsv(rs, Some(rows), order, formats, &mut out).is_err() {
        return Vec::new();
    }
    // a TSV field never holds a line break, so one line is one row.
    String::from_utf8(out)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// TSV of the display rows `rows` (ascending), restricted to the columns `cols`, in the order the
/// grid shows them; with the header line first when `header`.
fn picked_tsv(
    rs: &ResultSet,
    order: Option<&[u32]>,
    rows: &[usize],
    cols: std::ops::Range<usize>,
    header: bool,
    formats: CellFormat,
) -> String {
    let mut lines = tsv_lines(rs, order, 0..0, formats);
    lines.truncate(usize::from(header));
    for run in rows.chunk_by(|a, b| a + 1 == *b) {
        let (first, last) = (run[0], run[run.len() - 1]);
        lines.extend(
            tsv_lines(rs, order, first..last + 1, formats)
                .into_iter()
                .skip(1),
        );
    }
    let all = cols.start == 0 && cols.end >= rs.columns().len();
    lines
        .into_iter()
        .map(|line| {
            if all {
                line
            } else {
                line.split('\t')
                    .skip(cols.start)
                    .take(cols.len())
                    .collect::<Vec<_>>()
                    .join("\t")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a copy takes: the picked rows (with header), else the block from `selection` to `extent`
/// (no header); `None` when no rows are picked and no block extends from the selected cell.
fn picked_text(
    rs: &ResultSet,
    order: Option<&[u32]>,
    pick: &RowPick,
    selection: Option<Selection>,
    extent: Option<Selection>,
    header: Option<bool>,
    formats: CellFormat,
) -> Option<String> {
    if !pick.rows.is_empty() {
        let rows: Vec<usize> = pick.rows.iter().copied().collect();
        let header = header.unwrap_or(true);
        return Some(picked_tsv(
            rs,
            order,
            &rows,
            0..rs.columns().len(),
            header,
            formats,
        ));
    }
    let (a, b) = (selection?, extent?);
    let rows: Vec<usize> = (a.row.min(b.row)..=a.row.max(b.row)).collect();
    let cols = a.col.min(b.col)..a.col.max(b.col) + 1;
    Some(picked_tsv(
        rs,
        order,
        &rows,
        cols,
        header.unwrap_or(false),
        formats,
    ))
}

/// The `Copy` and `Copy with header` entries of a menu over the picked rows or block.
fn copy_menu(
    ui: &mut egui::Ui,
    rs: &ResultSet,
    view: &GridView<'_>,
    pick: &RowPick,
    selection: Option<Selection>,
    extent: Option<Selection>,
) {
    for (label, header) in [(COPY, false), (COPY_WITH_HEADER, true)] {
        if ui.button(label).clicked() {
            if let Some(text) = picked_text(
                rs,
                view.order,
                pick,
                selection,
                extent,
                Some(header),
                view.formats,
            ) {
                ui.ctx().copy_text(text);
            }
            ui.close();
        }
    }
}

/// Whether `cell` lies in the block between the corners `a` and `b`, both ends included.
fn in_block(a: Option<Selection>, b: Option<Selection>, cell: Selection) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    (a.row.min(b.row)..=a.row.max(b.row)).contains(&cell.row)
        && (a.col.min(b.col)..=a.col.max(b.col)).contains(&cell.col)
}

/// The columns a grid draws, as indices into the set, in the order it draws them: the set's own
/// order for a grid that names no list of its own, which is every grid but an index tab's.
enum Layout<'a> {
    /// The set's columns, in the order the set has them.
    Set(usize),
    /// The columns of the set the view names, in the order it names them; only ones the set has.
    Drawn(&'a [usize]),
}

impl Layout<'_> {
    /// How many columns the grid draws.
    fn len(&self) -> usize {
        match self {
            Self::Set(cols) => *cols,
            Self::Drawn(cols) => cols.len(),
        }
    }

    /// Which column of the set the grid draws at `at`.
    fn col(&self, at: usize) -> usize {
        match self {
            Self::Set(_) => at,
            Self::Drawn(cols) => cols[at],
        }
    }

    /// Whether the grid draws `col` at all.
    fn holds(&self, col: usize) -> bool {
        match self {
            Self::Set(_) => true,
            Self::Drawn(cols) => cols.contains(&col),
        }
    }

    /// Where the grid draws `col`, when it draws it at all.
    fn at(&self, col: usize) -> Option<usize> {
        match self {
            Self::Set(_) => Some(col),
            Self::Drawn(cols) => cols.iter().position(|held| *held == col),
        }
    }

    /// The widths the grid keeps per column of the set, in the order it draws them.
    fn drawn_widths(&self, widths: &[f32]) -> Vec<f32> {
        match self {
            Self::Set(cols) => widths.iter().take(*cols).copied().collect(),
            Self::Drawn(cols) => cols.iter().map(|col| widths[*col]).collect(),
        }
    }

    /// Writes the widths the grid laid out — `given`, in the order it draws them — back onto the
    /// widths it keeps per column of the set.
    fn put_widths(&self, widths: &mut [f32], given: &[f32]) {
        match self {
            Self::Set(_) => {
                for (col, width) in widths.iter_mut().zip(given) {
                    *col = *width;
                }
            }
            Self::Drawn(cols) => {
                for (position, col) in cols.iter().enumerate() {
                    widths[*col] = given[position];
                }
            }
        }
    }
}

/// The cell one arrow key moves to, staying inside a grid of `rows` rows whose columns are drawn in
/// `layout`, and whether Shift was held: then the move starts from the far corner `extent` of the
/// block and extends it, otherwise it starts from the selected cell `current`. A column moves to its
/// neighbour on screen, which is not its neighbour in the set once a view reorders the columns.
fn arrow_move(
    input: &mut egui::InputState,
    current: Selection,
    extent: Option<Selection>,
    rows: usize,
    layout: &Layout<'_>,
) -> Option<(Selection, bool)> {
    let shift = input.modifiers.shift;
    let base = if shift {
        extent.unwrap_or(current)
    } else {
        current
    };
    for (key, row, col) in ARROW_KEYS {
        if input.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::NONE, key)) {
            let here = layout.at(base.col).unwrap_or(0);
            let target = Selection {
                row: base.row.saturating_add_signed(row).min(rows - 1),
                col: layout.col(here.saturating_add_signed(col).min(layout.len() - 1)),
            };
            return Some((target, shift));
        }
    }
    None
}

/// Ctrl+C copies the picked rows with their header, else the selected block, else the text of the
/// selected cell; Ctrl+Shift+C copies the whole row of the selected cell. Rows on screen are mapped
/// to rows of the set through `order`.
fn copy_shortcut(
    ui: &mut egui::Ui,
    rs: &ResultSet,
    view: &GridView<'_>,
    selection: Option<Selection>,
    extent: Option<Selection>,
    pick: &RowPick,
    types: &[ColumnType],
) {
    let row = ui.input_mut(|input| {
        input.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::C,
        ))
    });
    // a focused text edit owns Ctrl+C: it has already copied its selection this frame.
    let copy = !row && !ui.ctx().text_edit_focused() && ui.input_mut(take_copy);

    if row {
        if let Some(current) = selection {
            let text = picked_tsv(
                rs,
                view.order,
                &[current.row],
                0..rs.columns().len(),
                false,
                view.formats,
            );
            ui.ctx().copy_text(text);
        }
    } else if copy {
        if let Some(text) = picked_text(rs, view.order, pick, selection, extent, None, view.formats)
        {
            ui.ctx().copy_text(text);
        } else if let Some(current) = selection {
            let cell = rs.cell(source_row(view.order, current.row), current.col);
            let raw = unmarked(cell.unwrap_or_default());
            // at most one copy: the format's own String when it rebuilt the cell, its text otherwise
            let shown = match view.formats.display(&raw, column_type(types, current.col)) {
                Cow::Borrowed(text) => text.to_owned(),
                Cow::Owned(text) => text,
            };
            ui.ctx().copy_text(shown);
        }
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
    use crate::model::export::{Format, export};
    use crate::model::format::{DateFormat, NullDisplay, NumberFormat};
    use crate::model::result::ColumnMeta;
    use crate::ui::focus_ids;
    use std::collections::HashSet;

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
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![15.0, 18.0]
        );
    }

    // each column measures its own cells: a fixed or strided column index moves a width to the wrong column.
    #[test]
    fn each_column_measures_its_own_cells() {
        let rs = table(
            &["a", "b"],
            &[Some("xx"), Some("y"), Some("z"), Some("wwwwww")],
        );
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![2.0, 6.0]
        );
    }

    // width is counted in characters: a byte count makes é and 日 widen a column they should not.
    #[test]
    fn width_counts_characters_not_bytes() {
        let rs = table(&["col"], &[Some("héllo ✓"), Some("日本語")]);
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![7.0]
        );
    }

    // a NULL renders as "NULL": an empty cell would leave the column too narrow for it.
    #[test]
    fn null_counts_as_four_characters() {
        let rs = table(&["ab"], &[Some("x"), None]);
        assert_eq!(
            column_widths(&rs, 10, 2.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![8.0]
        );
    }

    // only the sampled rows count: a wide cell past the sample must not widen the column.
    #[test]
    fn only_the_first_sample_rows_are_measured() {
        let rs = table(&["c"], &[Some("x"), Some("xxxxxxxxxxxxxxxxxxxx")]);
        assert_eq!(
            column_widths(&rs, 1, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![1.0]
        );
        assert_eq!(
            column_widths(&rs, 2, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![20.0]
        );
    }

    // the copy is the row's own line of the TSV export: no header, no trailing newline, a tab in a
    // value stays one field, NULL is an empty field, and a row the set does not have is empty, not a panic.
    #[test]
    fn row_tsv_is_the_rows_line_of_the_tsv_export() {
        let rs = table(&["a", "b"], &[Some("x\ty"), Some("p"), None, Some("z")]);
        assert_eq!(row_tsv(&rs, 0, CellFormat::default()), "x y\tp");
        assert_eq!(row_tsv(&rs, 1, CellFormat::default()), "\tz");
        assert_eq!(row_tsv(&rs, 2, CellFormat::default()), "");

        let mut out = Vec::new();
        export(&rs, Some(0..1), None, Format::Tsv, "", &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap().lines().nth(1),
            Some("x y\tp"),
            "the copy writes the line the export writes"
        );
    }

    // widths are clamped: an unclamped tiny column disappears, an unclamped huge one pushes the rest away.
    #[test]
    fn width_is_clamped_to_the_range() {
        let rs = table(
            &["i", "a_rather_long_column_name_here"],
            &[Some("1"), Some("some value")],
        );
        assert_eq!(
            column_widths(&rs, 10, 8.0, 40.0, 200.0, CellFormat::default(), false),
            vec![40.0, 200.0]
        );
    }

    // stretching keeps the columns' proportions and never shrinks them: a room narrower than the
    // sampled widths would otherwise squeeze every column below what its content needs.
    #[test]
    fn stretching_scales_proportionally_and_never_shrinks() {
        assert_eq!(stretched(&[100.0, 300.0], 800.0), vec![200.0, 600.0]);
        assert_eq!(stretched(&[100.0, 300.0], 200.0), vec![100.0, 300.0]);
    }

    // columns that sum to nothing have no proportion to keep: dividing by their sum fills them with NaN.
    #[test]
    fn stretching_zero_widths_leaves_them_as_they_are() {
        assert_eq!(stretched(&[0.0, 0.0], 800.0), vec![0.0, 0.0]);
        assert_eq!(stretched(&[], 800.0), Vec::<f32>::new());
    }

    /// What one frame of the grid did: the selection it returned, what it asked the caller for, the
    /// text it asked the platform to copy, and what it drew and where.
    struct Drawn {
        selected: Option<Selection>,
        asked: Option<GridAction>,
        copied: String,
        painted: Vec<(String, egui::Pos2)>,
        /// The texts that reach beyond the clip rect they were painted in.
        cut: Vec<String>,
        /// Where the vertical rules of the column edges were drawn, left to right.
        rules: Vec<f32>,
        /// The filled rectangles drawn, with their colour.
        fills: Vec<(egui::Rect, egui::Color32)>,
        /// The texts drawn, with the colour of their first section.
        colored: Vec<(String, egui::Color32)>,
    }

    impl Drawn {
        /// The text the grid drew this frame, in the order it painted it.
        fn texts(&self) -> Vec<&str> {
            self.painted.iter().map(|(text, _)| text.as_str()).collect()
        }

        /// Where this frame drew `wanted`: the point to click to hit it.
        fn center(&self, wanted: &str) -> egui::Pos2 {
            self.painted
                .iter()
                .find_map(|(text, center)| (text == wanted).then_some(*center))
                .unwrap_or_else(|| panic!("{wanted} is drawn"))
        }

        /// The colour this frame drew `wanted` in.
        fn color(&self, wanted: &str) -> egui::Color32 {
            self.colored
                .iter()
                .find_map(|(text, color)| (text == wanted).then_some(*color))
                .unwrap_or_else(|| panic!("{wanted} is drawn"))
        }
    }

    /// One frame on a fixed screen: the grid drawn with `selected`, `view` and `events` as its only input.
    fn frame_of(
        ctx: &egui::Context,
        rs: &ResultSet,
        widths: &mut [f32],
        selected: Option<Selection>,
        view: &GridView<'_>,
        events: &[egui::Event],
    ) -> Drawn {
        let mut shown = None;
        let mut asked = None;
        let out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(1_200.0, 800.0),
                )),
                events: events.to_vec(),
                ..Default::default()
            },
            |ui| (shown, asked) = show_grid(ui, rs, widths, selected, view, &mut Forms::default()),
        );
        let painted = out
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
        let cut = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if !clipped
                        .clip_rect
                        .contains_rect(clipped.shape.visual_bounding_rect()) =>
                {
                    Some(text.galley.text().to_owned())
                }
                _ => None,
            })
            .collect();
        let mut rules: Vec<f32> = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::LineSegment { points, .. } if points[0].x == points[1].x => {
                    Some(points[0].x)
                }
                _ => None,
            })
            .collect();
        rules.sort_by(f32::total_cmp);
        let fills = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) => Some((rect.rect, rect.fill)),
                _ => None,
            })
            .collect();
        let copied = out
            .platform_output
            .commands
            .iter()
            .find_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let colored = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    let job = &text.galley.job;
                    let color = job.sections.first()?.format.color;
                    (!job.text.is_empty()).then(|| (job.text.clone(), color))
                }
                _ => None,
            })
            .collect();
        out.drop_without_applying_deltas();
        Drawn {
            selected: shown,
            asked,
            copied,
            painted,
            cut,
            rules,
            fills,
            colored,
        }
    }

    /// One frame of a grid with no order, no sorted column and no filtering.
    fn frame(
        ctx: &egui::Context,
        rs: &ResultSet,
        widths: &mut [f32],
        selected: Option<Selection>,
        events: &[egui::Event],
    ) -> Drawn {
        frame_of(ctx, rs, widths, selected, &GridView::default(), events)
    }

    /// The pointer over the grid: copy and arrow keys only reach a grid that is hovered.
    fn hover() -> egui::Event {
        egui::Event::PointerMoved(egui::pos2(20.0, 20.0))
    }

    /// A press and release of the primary button at `pos`, with the move that puts the pointer there.
    fn click_in(pos: egui::Pos2) -> Vec<egui::Event> {
        click_with(pos, egui::PointerButton::Primary)
    }

    /// A press and release of the secondary button at `pos`: how a context menu opens.
    fn right_click_in(pos: egui::Pos2) -> Vec<egui::Event> {
        click_with(pos, egui::PointerButton::Secondary)
    }

    /// The wheel turned `points` points over the grid at `pos`: how a user moves its rows.
    fn wheel_over(pos: egui::Pos2, points: f32) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, points),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    fn click_with(pos: egui::Pos2, button: egui::PointerButton) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                pressed: true,
                button,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                pressed: false,
                button,
                modifiers: egui::Modifiers::NONE,
            },
        ]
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
        let mut widths = vec![40.0, 40.0];

        let copied = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &[hover(), egui::Event::Copy],
        )
        .copied;
        assert_eq!(copied, "one");

        let copied = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 1 }),
            &[hover(), egui::Event::Copy],
        )
        .copied;
        assert_eq!(copied, "");
    }

    // a big cell draws only its first line, cut on a character boundary with an ellipsis, while copy
    // and the row export still hand over the whole value: cutting the stored text loses data.
    #[test]
    fn a_long_cell_is_cut_for_display_and_whole_for_copy() {
        let ctx = egui::Context::default();
        let long = format!("{}\nsecond line", "é".repeat(300));
        let rs = table(&["a", "b"], &[Some(long.as_str()), Some("short\nline")]);
        let mut widths = vec![200.0, 200.0];
        let events = [hover(), egui::Event::Copy];

        let drawn = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &events,
        );
        assert!(
            drawn.texts().iter().any(|text| text.starts_with('é')
                && text.contains('…')
                && text.chars().count() < 257),
            "{:?}",
            drawn.texts()
        );
        assert!(drawn.texts().contains(&"short…"));
        assert_eq!(drawn.copied, long);
        assert!(row_tsv(&rs, 0, CellFormat::default()).starts_with(&"é".repeat(300)));
    }

    // a JSON value the server sent over several lines is one cell of one row: drawn from its first
    // line it shows a lone brace, and the row the user clicked says nothing about what is in it.
    #[test]
    fn a_json_cell_draws_its_document_on_one_line() {
        let ctx = egui::Context::default();
        let stored = "{\n  \"city\": \"Antwerpen\",\n  \"id\": 7\n}";
        let rs = table(&["payload"], &[Some(stored)]);
        let drawn = frame(&ctx, &rs, &mut [300.0], None, &[]);
        assert!(
            drawn.texts().contains(&r#"{"city":"Antwerpen","id":7}"#),
            "{:?}",
            drawn.texts()
        );
    }

    // a cell holding a moment in milliseconds reads as the moment it stands for, and only such a
    // cell does: a count or an identifier gets no date it never was.
    #[test]
    fn an_epoch_cell_carries_its_date_beside_the_number() {
        use chrono::{Local, TimeZone};

        let ctx = egui::Context::default();
        let rs = table(&["since"], &[Some("1763290000000"), Some("7")]);
        let drawn = frame(&ctx, &rs, &mut [300.0], None, &[]);
        let at = Local
            .timestamp_millis_opt(1_763_290_000_000)
            .single()
            .expect("a moment in range")
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        assert!(
            drawn.texts().iter().any(|text| text.ends_with(at.as_str())),
            "the date beside the number: {:?}",
            drawn.texts()
        );
        assert_eq!(
            drawn
                .texts()
                .iter()
                .filter(|text| text.contains(':'))
                .count(),
            1,
            "only the epoch row carries a date: {:?}",
            drawn.texts()
        );
    }

    // the column is sampled for what its rows show, which is the number and the date beside it: a
    // width measured on the number alone elides the date the user reads the cell for.
    #[test]
    fn an_epoch_column_is_sampled_wide_enough_for_its_dates() {
        let rs = table(&["since"], &[Some("1763290000000")]);
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false),
            vec![13.0 + 20.0],
            "thirteen digits, a date of nineteen characters and the air between them"
        );
    }

    // a column scrolled out of the view is not laid out: drawing all 200 columns of a wide set is
    // what made every frame slow.
    #[test]
    fn columns_outside_the_view_draw_no_text() {
        let ctx = egui::Context::default();
        let names: Vec<String> = (0..60).map(|col| format!("c{col}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let cells: Vec<Option<&str>> = (0..60).map(|_| Some("cell")).collect();
        let rs = table(&names, &cells);
        let mut widths = vec![100.0; 60];

        let drawn = frame(&ctx, &rs, &mut widths, None, &[]);
        assert!(drawn.texts().contains(&"cell"));
        assert!(
            drawn.texts().iter().filter(|text| **text == "cell").count() < 20,
            "only the columns inside the 1200 point view are drawn"
        );
    }

    // Ctrl+Shift+C shares the C key with Ctrl+C and egui matches an extra Shift loosely, so the row
    // has to win: the whole row as TSV, a tab in a value escaped the way the export escapes it.
    #[test]
    fn copy_the_row_wins_over_copy_the_cell() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("one"), Some("t\tyo")]);
        let mut widths = vec![40.0, 40.0];
        let copied = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &[
                hover(),
                key(
                    egui::Key::C,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                ),
            ],
        )
        .copied;
        assert_eq!(copied, "one\tt yo");
    }

    // arrow keys move the selection and stop at the last row and column: an unclamped move returns a
    // selection the next frame drops, which loses the selection the user had.
    #[test]
    fn arrow_keys_move_the_selection_within_the_grid() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("1"), Some("2"), Some("3"), Some("4")]);
        let mut widths = vec![40.0, 40.0];
        let first = Selection { row: 0, col: 0 };
        let last = Selection { row: 1, col: 1 };

        let moved = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(first),
            &[hover(), key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        )
        .selected;
        assert_eq!(moved, Some(Selection { row: 1, col: 0 }));

        for arrow in [egui::Key::ArrowUp, egui::Key::ArrowLeft] {
            let moved = frame(
                &ctx,
                &rs,
                &mut widths,
                Some(first),
                &[hover(), key(arrow, egui::Modifiers::NONE)],
            )
            .selected;
            assert_eq!(moved, Some(first), "{arrow:?} moves past the first cell");
        }

        for arrow in [egui::Key::ArrowDown, egui::Key::ArrowRight] {
            let moved = frame(
                &ctx,
                &rs,
                &mut widths,
                Some(last),
                &[hover(), key(arrow, egui::Modifiers::NONE)],
            )
            .selected;
            assert_eq!(moved, Some(last), "{arrow:?} moves past the last cell");
        }
    }

    // the grid draws the rows in the order it is handed and numbers them by screen position: numbering
    // the source row puts a number in the grid that no click, copy or viewer can reach.
    #[test]
    fn an_order_draws_the_source_rows_in_display_order() {
        let ctx = egui::Context::default();
        let rs = table(&["c"], &[Some("one"), Some("two"), Some("three")]);
        let mut widths = vec![40.0];
        let order = [2, 0];
        let view = GridView {
            order: Some(&order),
            ..GridView::default()
        };

        let drawn = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert_eq!(drawn.texts(), ["#", "c", "1", "three", "2", "one"]);
    }

    // Ctrl+C and Ctrl+Shift+C take the row of the set under the display row: copying the display row
    // hands over another row than the one the user sees and points at.
    #[test]
    fn copy_under_an_order_takes_the_source_row_under_the_display_row() {
        let ctx = egui::Context::default();
        let rs = table(
            &["a", "b"],
            &[Some("one"), Some("uno"), Some("two"), Some("dos")],
        );
        let mut widths = vec![40.0, 40.0];
        let order = [1, 0];
        let view = GridView {
            order: Some(&order),
            ..GridView::default()
        };
        // display row 1 is source row 0.
        let selected = Some(Selection { row: 1, col: 0 });

        let copied = frame_of(
            &ctx,
            &rs,
            &mut widths,
            selected,
            &view,
            &[hover(), egui::Event::Copy],
        )
        .copied;
        assert_eq!(copied, "one");

        let copied = frame_of(
            &ctx,
            &rs,
            &mut widths,
            selected,
            &view,
            &[
                hover(),
                key(
                    egui::Key::C,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                ),
            ],
        )
        .copied;
        assert_eq!(copied, "one\tuno");
    }

    // a click in a header asks to sort that column, anywhere in the cell: a header that only answers
    // on its label leaves the wide part of the column dead, and an off-by-one sorts another column.
    #[test]
    fn a_header_click_asks_to_sort_that_column() {
        let ctx = egui::Context::default();
        let rs = table(&["left", "right"], &[Some("1"), Some("2")]);
        let mut widths = vec![120.0, 120.0];
        let header =
            frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]).center("right");

        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView::default(),
            &click_in(header),
        )
        .asked;
        assert_eq!(asked, Some(GridAction::Sort(1)));

        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView::default(),
            &click_in(header + egui::vec2(60.0, 0.0)),
        )
        .asked;
        assert_eq!(
            asked,
            Some(GridAction::Sort(1)),
            "the whole header cell answers the click"
        );
    }

    // a header cell too low for its padded button cuts the column name at about 80% of its height.
    #[test]
    fn a_header_label_lies_inside_its_cell() {
        let ctx = egui::Context::default();
        let rs = table(&["left", "right"], &[Some("1"), Some("2")]);
        let mut widths = vec![120.0, 120.0];
        let drawn = frame(&ctx, &rs, &mut widths, None, &[]);
        assert!(drawn.texts().contains(&"right"));
        assert!(drawn.cut.is_empty(), "cut: {:?}", drawn.cut);
    }

    // the sorted column carries the arrow of its direction: without it the user cannot tell which
    // column the rows run in, nor what the next click on that header will do.
    #[test]
    fn the_sorted_header_shows_which_way_it_is_sorted() {
        let ctx = egui::Context::default();
        let rs = table(&["left", "right"], &[Some("1"), Some("2")]);
        let mut widths = vec![80.0, 80.0];
        let ascending = format!("{} {}", icons::SORT_ASCENDING, "right");
        let descending = format!("{} {}", icons::SORT_DESCENDING, "right");

        let drawn = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView {
                sorted: Some((1, false)),
                ..GridView::default()
            },
            &[],
        );
        assert!(drawn.texts().iter().any(|text| *text == ascending));
        assert!(!drawn.texts().iter().any(|text| *text == descending));

        let drawn = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView {
                sorted: Some((1, true)),
                ..GridView::default()
            },
            &[],
        );
        assert!(drawn.texts().iter().any(|text| *text == descending));
    }

    // the cell menu names the row of the set, not the row on screen: a display row here filters on
    // another value than the one the user right-clicked.
    #[test]
    fn a_cell_menu_filters_on_the_value_under_the_pointer() {
        let rs = table(
            &["left", "right"],
            &[Some("one"), Some("uno"), Some("two"), Some("dos")],
        );
        let mut widths = vec![80.0, 80.0];
        let order = [1, 0];
        let view = GridView {
            order: Some(&order),
            filterable: true,
            ..GridView::default()
        };

        for (entry, exclude) in [(FILTER_ON_VALUE, false), (EXCLUDE_VALUE, true)] {
            let ctx = egui::Context::default();
            // display row 1 shows source row 0, which holds "one".
            let cell = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("one");
            frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(cell));
            let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
            assert!(
                menu.texts().contains(&entry),
                "the menu of a cell offers {entry}"
            );
            let asked = frame_of(
                &ctx,
                &rs,
                &mut widths,
                None,
                &view,
                &click_in(menu.center(entry)),
            );
            assert_eq!(
                asked.asked,
                Some(GridAction::FilterValue {
                    col: 0,
                    row: 0,
                    exclude,
                })
            );
        }
    }

    // a key with a NULL in one of its columns points at no row: the entry belongs only to rows
    // whose every cell of the key has a value.
    #[test]
    fn a_link_shows_on_a_row_only_while_none_of_its_cells_is_null() {
        let rs = table(
            &["left", "right"],
            &[Some("one"), Some("uno"), Some("two"), None],
        );
        let mut widths = vec![80.0, 80.0];
        let links = [GridLink {
            cols: vec![0, 1],
            label: "Follow".to_owned(),
            skip: Vec::new(),
        }];
        let view = GridView {
            links: &links,
            ..GridView::default()
        };

        let ctx = egui::Context::default();
        let cell = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("one");
        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(cell));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(menu.center("Follow")),
        );
        assert_eq!(asked.asked, Some(GridAction::Follow { link: 0, row: 0 }));

        let ctx = egui::Context::default();
        let cell = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("two");
        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(cell));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(menu.texts().contains(&COPY_AS), "the menu is open");
        assert!(!menu.texts().contains(&"Follow"));
    }

    // an entry belongs to the columns of its key: shown in every column's menu it offers a jump
    // from a cell that is no part of the key.
    #[test]
    fn a_link_stays_out_of_the_menu_of_a_column_outside_its_key() {
        let rs = table(&["left", "right"], &[Some("one"), Some("uno")]);
        let mut widths = vec![80.0, 80.0];
        let links = [GridLink {
            cols: vec![0],
            label: "Follow".to_owned(),
            skip: Vec::new(),
        }];
        let view = GridView {
            links: &links,
            ..GridView::default()
        };

        let ctx = egui::Context::default();
        let cell = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("uno");
        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(cell));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(menu.texts().contains(&COPY_AS), "the menu is open");
        assert!(!menu.texts().contains(&"Follow"));
    }

    // the header menu names the column it was opened on: report another one and the filter chip
    // narrows a column the user never touched.
    #[test]
    fn a_header_menu_offers_to_filter_that_column() {
        let ctx = egui::Context::default();
        let rs = table(&["left", "right"], &[Some("1"), Some("2")]);
        let mut widths = vec![80.0, 80.0];
        let view = GridView {
            filterable: true,
            ..GridView::default()
        };
        let header = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("right");

        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(header));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(menu.texts().contains(&FILTER_ON_COLUMN));

        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(menu.center(FILTER_ON_COLUMN)),
        )
        .asked;
        assert_eq!(asked, Some(GridAction::FilterColumn(1)));
    }

    // the list a view names is what the grid draws: drawing the set's own columns shows the field
    // the user hid and puts the one they moved back where the index happened to have it.
    #[test]
    fn a_view_of_the_columns_draws_them_hidden_and_in_its_order() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b", "c"], &[Some("1"), Some("2"), Some("3")]);
        let mut widths = vec![40.0, 40.0, 40.0];
        let columns = [2usize, 0];
        let view = GridView {
            columns: Some(&columns),
            ..GridView::default()
        };

        let drawn = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert_eq!(drawn.texts(), ["#", "c", "a", "1", "3", "1"]);

        // the header of a moved column still asks for its own column, not for the place it is in
        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(drawn.center("c")),
        )
        .asked;
        assert_eq!(asked, Some(GridAction::Sort(2)));
    }

    // an arrow key moves to the column next to it on screen: moving by the set's order jumps to a
    // field the user cannot see, or out of the grid.
    #[test]
    fn a_view_of_the_columns_moves_to_its_neighbour_on_screen() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b", "c"], &[Some("1"), Some("2"), Some("3")]);
        let mut widths = vec![60.0, 60.0, 60.0];
        // the view draws `c` first and leaves `b` out: its neighbour is `a`, not the set's next
        let columns = [2usize, 0];
        let view = GridView {
            columns: Some(&columns),
            ..GridView::default()
        };

        let moved = frame_of(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 2 }),
            &view,
            &arrow(egui::Key::ArrowRight),
        )
        .selected;
        assert_eq!(moved, Some(Selection { row: 0, col: 0 }));

        // a column the view left out holds no selection: it would be moved to, and copied from, a
        // field the user never sees
        let kept = frame_of(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 1 }),
            &view,
            &arrow(egui::Key::ArrowRight),
        )
        .selected;
        assert_eq!(kept, None, "the hidden column starts nothing");
    }

    // a drag widens the column under the cursor: writing the widths back by the set's order widens
    // the field the user never touched and leaves the one they dragged where it was.
    #[test]
    fn a_view_of_the_columns_widens_the_one_under_the_cursor() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b", "c"], &[Some("1"), Some("2"), Some("3")]);
        let mut widths = vec![60.0, 60.0, 60.0];
        let columns = [2usize, 0]; // `c` is drawn first, so its right edge is the first rule
        let view = GridView {
            columns: Some(&columns),
            ..GridView::default()
        };
        let pressed = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };

        let drawn = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        let from = egui::pos2(drawn.rules[0], drawn.center("c").y);
        let to = from + egui::vec2(40.0, 0.0);
        frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &[egui::Event::PointerMoved(from), pressed(from, true)],
        );
        frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &[egui::Event::PointerMoved(to)],
        );
        frame_of(&ctx, &rs, &mut widths, None, &view, &[pressed(to, false)]);

        assert!(widths[2] > widths[0], "`c` widened, not `a`: {widths:?}");
    }

    // `Hide column` belongs to the header the user clicked, and only to a tab whose columns the
    // view can leave out: offered for a table tab, it hides a column nothing can bring back.
    #[test]
    fn a_header_menu_offers_to_hide_that_column() {
        let ctx = egui::Context::default();
        let rs = table(&["left", "right"], &[Some("1"), Some("2")]);
        let mut widths = vec![80.0, 80.0];
        let view = GridView {
            filterable: true,
            hidable: true,
            ..GridView::default()
        };
        let header = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("right");

        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(header));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(menu.texts().contains(&HIDE_COLUMN));

        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(menu.center(HIDE_COLUMN)),
        )
        .asked;
        assert_eq!(asked, Some(GridAction::HideColumn(1)));

        let plain = GridView {
            filterable: true,
            ..GridView::default()
        };
        let header = frame_of(&ctx, &rs, &mut widths, None, &plain, &[]).center("right");
        frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &plain,
            &right_click_in(header),
        );
        let menu = frame_of(&ctx, &rs, &mut widths, None, &plain, &[]);
        assert!(menu.texts().contains(&FILTER_ON_COLUMN));
        assert!(!menu.texts().contains(&HIDE_COLUMN));
    }

    // a column that leads to another tab: the click that selects its cell asks for the row behind it
    // too, and a click in another column asks for nothing the selection did not already say.
    #[test]
    fn clicking_a_cell_of_the_open_column_asks_for_its_row() {
        let rs = table(
            &["key", "name"],
            &[
                Some("shop:customer:1"),
                Some("Klant 1"),
                Some("shop:customer:2"),
                Some("Klant 2"),
            ],
        );
        let mut widths = vec![120.0, 80.0];
        let view = GridView {
            open: Some(0),
            ..GridView::default()
        };

        let ctx = egui::Context::default();
        let drawn = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(drawn.center("shop:customer:2")),
        );
        assert_eq!(asked.asked, Some(GridAction::Open { row: 1 }));
        assert_eq!(
            asked.selected,
            Some(Selection { row: 1, col: 0 }),
            "the cell is selected as every other cell is"
        );

        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &click_in(drawn.center("Klant 2")),
        );
        assert_eq!(
            asked.asked, None,
            "a column that leads nowhere stays a cell"
        );
    }

    // a grid whose caller cannot filter must not offer it: the chip its menu adds goes nowhere, so
    // the entry reads as broken.
    #[test]
    fn without_filterable_no_menu_offers_filtering() {
        let ctx = egui::Context::default();
        let rs = table(&["left"], &[Some("one")]);
        let mut widths = vec![80.0];
        let drawn = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);

        for wanted in [drawn.center("one"), drawn.center("left")] {
            frame_of(
                &ctx,
                &rs,
                &mut widths,
                None,
                &GridView::default(),
                &right_click_in(wanted),
            );
            let menu = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);
            assert!(
                !menu.texts().iter().any(|text| text.contains("Filter")),
                "right-clicking {wanted:?} opens no filter menu"
            );
        }
    }

    // Shift+arrow grows the block from the selected cell instead of moving the cell: moving it
    // would lose the corner the block grows from.
    #[test]
    fn shift_arrow_extends_the_block_and_keeps_the_selected_cell() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("1"), Some("2"), Some("3"), Some("4")]);
        let mut widths = vec![40.0, 40.0];
        let first = Selection { row: 0, col: 0 };

        let drawn = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(first),
            &[
                egui::Event::ModifiersChanged(egui::Modifiers::SHIFT),
                hover(),
                key(egui::Key::ArrowDown, egui::Modifiers::SHIFT),
            ],
        );
        assert_eq!(drawn.selected, Some(first));
        assert_eq!(
            drawn.asked,
            Some(GridAction::Extend(Some(Selection { row: 1, col: 0 })))
        );
    }

    // a plain click while a block is selected has to end the block: the caller keeps summing a
    // block the user has left.
    #[test]
    fn a_plain_click_ends_the_block() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("1"), Some("2"), Some("3"), Some("4")]);
        let mut widths = vec![40.0, 40.0];
        let view = GridView {
            extent: Some(Selection { row: 1, col: 1 }),
            ..GridView::default()
        };
        let first = Some(Selection { row: 0, col: 0 });

        let at = frame_of(&ctx, &rs, &mut widths, first, &view, &[]).center("2");
        let drawn = frame_of(&ctx, &rs, &mut widths, first, &view, &click_in(at));
        assert_eq!(drawn.asked, Some(GridAction::Extend(None)));
        assert_eq!(drawn.selected, Some(Selection { row: 0, col: 1 }));
    }

    // Shift-click names the far corner of the block and leaves the selected cell where it is.
    #[test]
    fn shift_click_extends_the_block() {
        let ctx = egui::Context::default();
        let rs = table(&["a", "b"], &[Some("1"), Some("2"), Some("3"), Some("4")]);
        let mut widths = vec![40.0, 40.0];
        let first = Some(Selection { row: 0, col: 0 });

        let at = frame(&ctx, &rs, &mut widths, first, &[]).center("4");
        let mut events = vec![egui::Event::ModifiersChanged(egui::Modifiers::SHIFT)];
        events.extend(click_in(at));
        let drawn = frame(&ctx, &rs, &mut widths, first, &events);
        assert_eq!(drawn.selected, first);
        assert_eq!(
            drawn.asked,
            Some(GridAction::Extend(Some(Selection { row: 1, col: 1 })))
        );
    }

    // Shift+arrow with a block already selected grows it from the far corner: growing from the
    // selected cell again never gets past one step. A plain arrow moves the selected cell itself.
    #[test]
    fn arrows_with_a_block_start_from_the_right_corner() {
        let ctx = egui::Context::default();
        let cells: Vec<Option<&str>> = (0..9).map(|_| Some("1")).collect();
        let rs = table(&["a", "b", "c"], &cells);
        let mut widths = vec![40.0; 3];
        let view = GridView {
            extent: Some(Selection { row: 1, col: 1 }),
            ..GridView::default()
        };
        let first = Some(Selection { row: 0, col: 0 });

        let drawn = frame_of(
            &ctx,
            &rs,
            &mut widths,
            first,
            &view,
            &[
                egui::Event::ModifiersChanged(egui::Modifiers::SHIFT),
                hover(),
                key(egui::Key::ArrowDown, egui::Modifiers::SHIFT),
            ],
        );
        assert_eq!(
            drawn.asked,
            Some(GridAction::Extend(Some(Selection { row: 2, col: 1 })))
        );

        let drawn = frame_of(
            &ctx,
            &rs,
            &mut widths,
            first,
            &view,
            &[
                egui::Event::ModifiersChanged(egui::Modifiers::NONE),
                hover(),
                key(egui::Key::ArrowRight, egui::Modifiers::NONE),
            ],
        );
        assert_eq!(drawn.selected, Some(Selection { row: 0, col: 1 }));
        assert_eq!(drawn.asked, Some(GridAction::Extend(None)));
    }

    /// A one-row set of `count` columns named `c0`, `c1`, … whose cells read `v0`, `v1`, ….
    fn wide(count: usize) -> ResultSet {
        let names: Vec<String> = (0..count).map(|col| format!("c{col}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let cells: Vec<String> = (0..count).map(|col| format!("v{col}")).collect();
        let cells: Vec<Option<&str>> = cells.iter().map(|cell| Some(cell.as_str())).collect();
        table(&names, &cells)
    }

    /// The grid once a scroll asked for in the frame before has played out: the scroll area moves
    /// to its target over the next two frames.
    fn settled(
        ctx: &egui::Context,
        rs: &ResultSet,
        widths: &mut [f32],
        selected: Option<Selection>,
    ) -> Drawn {
        frame(ctx, rs, widths, selected, &[]);
        frame(ctx, rs, widths, selected, &[])
    }

    /// An arrow key pressed while the pointer is over the grid.
    fn arrow(key_pressed: egui::Key) -> Vec<egui::Event> {
        vec![hover(), key(key_pressed, egui::Modifiers::NONE)]
    }

    // an off-by-one at either end leaves a partly visible edge column out and a blank strip on screen.
    #[test]
    fn visible_columns_include_the_partly_visible_edges() {
        // three columns of 100 with 10 between: 0..100, 110..210, 220..320.
        let lefts = column_lefts(&[100.0, 100.0, 100.0], 10.0);
        assert_eq!(lefts, [0.0, 110.0, 220.0, 330.0]);
        let view = |min, max| visible_columns(&lefts, egui::Rangef::new(min, max));
        assert_eq!(view(0.0, 50.0), 0..1, "inside the first column");
        assert_eq!(view(50.0, 150.0), 0..2, "partly visible at both edges");
        assert_eq!(
            view(110.0, 210.0),
            1..2,
            "starting and ending on a boundary"
        );
        assert_eq!(
            view(110.0, 220.0),
            1..2,
            "ending where the next column starts"
        );
        assert_eq!(
            view(105.0, 215.0),
            0..2,
            "a gap counts with the column before it"
        );
        assert_eq!(view(319.0, 400.0), 2..3, "one point of the last column");
        assert_eq!(view(400.0, 500.0), 3..3, "past the last column");
        assert_eq!(
            visible_columns(&column_lefts(&[], 10.0), egui::Rangef::new(0.0, 100.0)),
            0..0,
            "no columns"
        );
        assert_eq!(
            column_lefts(&[1.0], 0.0),
            [0.0, MIN_COLUMN_WIDTH],
            "a column narrower than the minimum takes the minimum"
        );
    }

    /// Drags the right edge of the first column `dx` points sideways over three frames.
    fn drag_first_edge(ctx: &egui::Context, rs: &ResultSet, widths: &mut [f32], dx: f32) {
        let drawn = frame(ctx, rs, widths, None, &[]);
        let pressed = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let from = egui::pos2(drawn.rules[0], drawn.center("c0").y);
        let to = from + egui::vec2(dx, 0.0);
        frame(
            ctx,
            rs,
            widths,
            None,
            &[egui::Event::PointerMoved(from), pressed(from, true)],
        );
        frame(ctx, rs, widths, None, &[egui::Event::PointerMoved(to)]);
        frame(ctx, rs, widths, None, &[pressed(to, false)]);
    }

    // an unclamped drag stores a width under the minimum, and the next drag wider seems stuck.
    #[test]
    fn a_drag_narrower_than_the_minimum_stops_at_the_minimum() {
        let ctx = egui::Context::default();
        let rs = wide(3);
        let mut widths = vec![100.0; 3];
        drag_first_edge(&ctx, &rs, &mut widths, -1000.0);
        assert_eq!(widths[0], MIN_COLUMN_WIDTH);
    }

    // a double click that only sorts, or fits to the stretched width, leaves a long value cut.
    #[test]
    fn double_clicking_the_header_edge_widens_the_column_to_its_longest_value() {
        let ctx = egui::Context::default();
        let long = "calendar-timespend-command-connect_acl-backsync-link";
        let rs = table(&["c0", "c1"], &[Some(long), Some("x")]);
        let mut widths = vec![100.0; 2];
        drag_first_edge(&ctx, &rs, &mut widths, -1000.0);
        let narrow = frame(&ctx, &rs, &mut widths, None, &[]);
        assert!(!narrow.texts().contains(&long), "cut: {:?}", narrow.texts());
        let edge = egui::pos2(narrow.rules[0], narrow.center("c0").y);
        let click = |pressed| egui::Event::PointerButton {
            pos: edge,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &ctx,
            &rs,
            &mut widths,
            None,
            &[
                egui::Event::PointerMoved(edge),
                click(true),
                click(false),
                click(true),
                click(false),
            ],
        );
        assert!(widths[0] > MIN_COLUMN_WIDTH, "{widths:?}");
        let fitted = frame(&ctx, &rs, &mut widths, None, &[]);
        assert!(fitted.texts().contains(&long), "{:?}", fitted.texts());
    }

    // a width kept by the table per laid-out column is lost once the visible columns change.
    #[test]
    fn a_dragged_width_survives_scrolling_the_column_out_and_back() {
        let ctx = egui::Context::default();
        let rs = wide(30);
        let mut widths = vec![100.0; 30];
        let at = |row, col| Some(Selection { row, col });

        let drawn = frame(&ctx, &rs, &mut widths, None, &[]);
        let gap = drawn.center("c1").x - drawn.center("c0").x;
        drag_first_edge(&ctx, &rs, &mut widths, 60.0);
        assert_eq!(widths[0], 160.0, "the drag widened the first column");

        frame(
            &ctx,
            &rs,
            &mut widths,
            at(0, 28),
            &arrow(egui::Key::ArrowRight),
        );
        let away = settled(&ctx, &rs, &mut widths, at(0, 29));
        assert!(
            !away.texts().contains(&"c0"),
            "the first column scrolled out"
        );

        frame(
            &ctx,
            &rs,
            &mut widths,
            at(0, 1),
            &arrow(egui::Key::ArrowLeft),
        );
        let back = settled(&ctx, &rs, &mut widths, at(0, 0));
        assert_eq!(widths[0], 160.0);
        assert_eq!(
            back.center("c1").x - back.center("c0").x,
            gap + 60.0,
            "the first column is drawn at its dragged width again"
        );
    }

    // a column outside the view is not laid out, so scrolling to its cell's rect never moves the view.
    #[test]
    fn an_arrow_to_a_column_out_of_view_scrolls_it_into_view() {
        let ctx = egui::Context::default();
        let rs = wide(30);
        let mut widths = vec![100.0; 30];
        let start = Some(Selection { row: 0, col: 10 });

        let before = frame(&ctx, &rs, &mut widths, start, &[]);
        assert!(
            !before.texts().contains(&"v11"),
            "column 11 starts out of view"
        );

        let moved = frame(&ctx, &rs, &mut widths, start, &arrow(egui::Key::ArrowRight)).selected;
        assert_eq!(moved, Some(Selection { row: 0, col: 11 }));
        let after = settled(&ctx, &rs, &mut widths, moved);
        let header = after.center("c11").x;
        let right_edge = after.rules.iter().copied().find(|x| *x > header);
        assert!(
            right_edge.is_some_and(|x| x <= 1_200.0),
            "the right edge of column 11 is on screen, its edge rule is at {right_edge:?}"
        );
    }

    /// Cells `a1 b1 a2 b2 …` of `rows` rows, for a table with the columns `a` and `b`.
    fn two_columns(rows: usize) -> ResultSet {
        let names: Vec<String> = (1..=rows)
            .flat_map(|row| [format!("a{row}"), format!("b{row}")])
            .collect();
        let cells: Vec<Option<&str>> = names.iter().map(|name| Some(name.as_str())).collect();
        table(&["a", "b"], &cells)
    }

    /// A click on the row-number cell showing `number`, with `modifiers` held; returns the frame
    /// that drew the grid before the click, then clicks, so a later frame sees the result.
    fn click_number(
        ctx: &egui::Context,
        rs: &ResultSet,
        view: &GridView<'_>,
        number: &str,
        modifiers: egui::Modifiers,
    ) {
        let mut widths = vec![40.0, 40.0];
        let at = frame_of(ctx, rs, &mut widths, None, view, &[]).center(number);
        let mut events = vec![egui::Event::ModifiersChanged(modifiers)];
        events.extend(click_in(at));
        frame_of(ctx, rs, &mut widths, None, view, &events);
        frame_of(
            ctx,
            rs,
            &mut widths,
            None,
            view,
            &[egui::Event::ModifiersChanged(egui::Modifiers::NONE)],
        );
    }

    /// What Ctrl+C copies now, with the pointer over the grid.
    fn copy_now(ctx: &egui::Context, rs: &ResultSet, view: &GridView<'_>) -> String {
        let mut widths = vec![40.0, 40.0];
        frame_of(
            ctx,
            rs,
            &mut widths,
            None,
            view,
            &[hover(), egui::Event::Copy],
        )
        .copied
    }

    // a click on the number cell picks the row and Shift-click the range to it; Ctrl+C then copies
    // the header and exactly those rows: copying the cell, or leaving the header out, loses what the
    // user asked for.
    #[test]
    fn number_clicks_pick_a_range_that_copies_with_its_header() {
        let ctx = egui::Context::default();
        let rs = two_columns(5);
        let view = GridView::default();
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "4", egui::Modifiers::SHIFT);
        assert_eq!(copy_now(&ctx, &rs, &view), "a\tb\na2\tb2\na3\tb3\na4\tb4");
    }

    // Ctrl-click adds a row and a second Ctrl-click removes it again: a toggle that only adds keeps
    // rows the user dropped, and a plain click after it must start over.
    #[test]
    fn command_click_toggles_a_row_in_and_out() {
        let ctx = egui::Context::default();
        let rs = two_columns(5);
        let view = GridView::default();
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "4", egui::Modifiers::COMMAND);
        assert_eq!(copy_now(&ctx, &rs, &view), "a\tb\na2\tb2\na4\tb4");
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::COMMAND);
        assert_eq!(copy_now(&ctx, &rs, &view), "a\tb\na4\tb4");
        click_number(&ctx, &rs, &view, "1", egui::Modifiers::NONE);
        assert_eq!(copy_now(&ctx, &rs, &view), "a\tb\na1\tb1");
    }

    // picked rows are display rows: on a grid sorted descending the copy must hold the rows as
    // shown, not the stored rows with the same numbers.
    #[test]
    fn copying_picked_rows_under_an_order_copies_what_is_shown() {
        let ctx = egui::Context::default();
        let rs = two_columns(3);
        let order = [2, 1, 0];
        let view = GridView {
            order: Some(&order),
            sorted: Some((0, true)),
            ..GridView::default()
        };
        click_number(&ctx, &rs, &view, "1", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::SHIFT);
        assert_eq!(copy_now(&ctx, &rs, &view), "a\tb\na3\tb3\na2\tb2");
    }

    // a block copies only its own cells and no header, and one cell only its text: a block that
    // copies whole rows, or a cell that copies the row, pastes more than was selected.
    #[test]
    fn a_block_copies_its_cells_without_header_and_a_cell_only_its_text() {
        let ctx = egui::Context::default();
        let names: Vec<String> = (1..=2)
            .flat_map(|row| ["a", "b", "c"].map(|col| format!("{col}{row}")))
            .collect();
        let cells: Vec<Option<&str>> = names.iter().map(|name| Some(name.as_str())).collect();
        let rs = table(&["a", "b", "c"], &cells);
        let mut widths = vec![40.0; 3];
        let first = Selection { row: 0, col: 1 };
        let events = [hover(), egui::Event::Copy];

        let view = GridView {
            extent: Some(Selection { row: 1, col: 2 }),
            ..GridView::default()
        };
        let block = frame_of(&ctx, &rs, &mut widths, Some(first), &view, &events).copied;
        assert_eq!(block, "b1\tc1\nb2\tc2");

        let cell = frame_of(
            &ctx,
            &rs,
            &mut widths,
            Some(first),
            &GridView::default(),
            &events,
        )
        .copied;
        assert_eq!(cell, "b1");
    }

    /// A `bigint` and a `date` of two rows, the second one's number NULL.
    fn typed_two() -> ResultSet {
        let rs = [("n", "bigint"), ("day", "date")]
            .map(|(name, type_name)| ColumnMeta {
                name: name.to_owned(),
                type_name: type_name.to_owned(),
            })
            .to_vec();
        let mut set = ResultSet::new(rs);
        for cell in [
            Some("1234567"),
            Some("2026-11-16"),
            None,
            Some("2026-12-01"),
        ] {
            set.push_cell(|text| match cell {
                Some(value) => {
                    text.push_str(value);
                    true
                }
                None => false,
            })
            .unwrap();
        }
        set
    }

    // the plain copy hands over what the grid shows, in the formats the user picked; a NULL is an
    // empty field even while the grid draws `∅`, so a spreadsheet never gets the drawn symbol.
    #[test]
    fn the_plain_copy_of_a_selection_uses_the_formats_and_copies_null_as_an_empty_field() {
        let ctx = egui::Context::default();
        let rs = typed_two();
        let view = GridView {
            formats: CellFormat {
                numbers: NumberFormat::Dot,
                dates: DateFormat::DayMonthYear,
                null: NullDisplay::Symbol,
            },
            ..GridView::default()
        };
        click_number(&ctx, &rs, &view, "1", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::SHIFT);
        assert_eq!(
            copy_now(&ctx, &rs, &view),
            "n\tday\n1.234.567\t16/11/2026\n\t01/12/2026"
        );
    }

    /// The formats a Belgian user picks, with `null` standing for a cell the server left empty.
    fn european(null: NullDisplay) -> CellFormat {
        CellFormat {
            numbers: NumberFormat::Dot,
            dates: DateFormat::DayMonthYear,
            null,
        }
    }

    // the single picked cell is the most common selection: it copies the form the grid shows, and a
    // NULL cell copies an empty field whatever the grid draws for it — `∅` pasted into a spreadsheet
    // is a value.
    #[test]
    fn a_single_cell_copies_the_chosen_format_and_null_copies_an_empty_field() {
        let ctx = egui::Context::default();
        let rs = typed_two();
        for null in NullDisplay::ALL {
            let view = GridView {
                formats: european(null),
                ..GridView::default()
            };
            let mut widths = vec![80.0, 80.0];
            let mut copied = |row: usize, col: usize| {
                frame_of(
                    &ctx,
                    &rs,
                    &mut widths,
                    Some(Selection { row, col }),
                    &view,
                    &[hover(), egui::Event::Copy],
                )
                .copied
            };
            assert_eq!(copied(0, 0), "1.234.567", "a picked `bigint` cell");
            assert_eq!(copied(0, 1), "16/11/2026", "a picked `date` cell");
            assert_eq!(copied(1, 0), "", "a NULL copies an empty field");
        }
    }

    // Ctrl+Shift+C copies the whole row in the chosen formats, and the row's line is the line the
    // TSV export writes for it.
    #[test]
    fn the_row_copy_uses_the_formats_and_row_tsv_follows_them() {
        let ctx = egui::Context::default();
        let rs = typed_two();
        let view = GridView {
            formats: european(NullDisplay::Symbol),
            ..GridView::default()
        };
        let mut widths = vec![80.0, 80.0];
        let copied = frame_of(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &view,
            &[
                hover(),
                key(
                    egui::Key::C,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                ),
            ],
        )
        .copied;
        assert_eq!(copied, "1.234.567\t16/11/2026");
        assert_eq!(row_tsv(&rs, 0, view.formats), copied);
        assert_eq!(row_tsv(&rs, 1, view.formats), "\t01/12/2026");
    }

    // the choice says what stands for a NULL: `NULL` and `∅` are drawn, `empty` draws nothing at all.
    #[test]
    fn the_chosen_null_text_is_drawn_and_empty_draws_nothing() {
        let ctx = egui::Context::default();
        let rs = typed_two();
        for (null, drawn) in [
            (NullDisplay::Null, "NULL"),
            (NullDisplay::Symbol, "∅"),
            (NullDisplay::Empty, ""),
        ] {
            let view = GridView {
                formats: european(null),
                ..GridView::default()
            };
            let mut widths = vec![80.0, 80.0];
            let frame = frame_of(&ctx, &rs, &mut widths, None, &view, &[hover()]);
            let texts = frame.texts();
            if drawn.is_empty() {
                assert!(
                    !texts.contains(&"NULL") && !texts.contains(&"∅"),
                    "{null:?} draws nothing, got {texts:?}"
                );
            } else {
                assert!(
                    texts.contains(&drawn),
                    "{null:?} draws `{drawn}`, got {texts:?}"
                );
            }
        }
    }

    // a width is measured on the text the grid draws: a grouped number is wider than the text the
    // server sent, and a column of nothing but NULL is as wide as whatever stands for NULL.
    #[test]
    fn a_width_measures_the_formatted_text_and_the_text_drawn_for_null() {
        let rs = typed_two();
        let widths = column_widths(
            &rs,
            10,
            1.0,
            0.0,
            1_000.0,
            european(NullDisplay::Null),
            false,
        );
        assert_eq!(
            widths[0], 9.0,
            "`1.234.567` is nine characters where the arena holds seven"
        );
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false)[0],
            7.0,
            "the default format measures the arena's own text"
        );
        let nulls = table(&["n"], &[None, None]);
        assert_eq!(
            column_widths(
                &nulls,
                10,
                1.0,
                0.0,
                1_000.0,
                european(NullDisplay::Symbol),
                false
            )[0],
            1.0,
            "`∅` is one character"
        );
        assert_eq!(
            column_widths(
                &nulls,
                10,
                1.0,
                0.0,
                1_000.0,
                european(NullDisplay::Empty),
                false
            )[0],
            1.0,
            "nothing at all for NULL leaves the header's width"
        );
    }

    // a focused text edit owns Ctrl+C: a grid that also answers overwrites what the edit copied
    // with a cell the user never meant to copy.
    #[test]
    fn a_focused_text_edit_keeps_ctrl_c() {
        let ctx = egui::Context::default();
        let rs = two_columns(2);
        let mut widths = vec![40.0, 40.0];
        let mut text = String::new();
        let edit = egui::Id::unique("edit");
        let mut run = |events: Vec<egui::Event>, focus: bool| {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1_200.0, 800.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.add(egui::TextEdit::singleline(&mut text).id(edit));
                    if focus {
                        ui.memory_mut(|memory| memory.request_focus(edit));
                    }
                    show_grid(
                        ui,
                        &rs,
                        &mut widths,
                        Some(Selection { row: 0, col: 0 }),
                        &GridView::default(),
                        &mut Forms::default(),
                    );
                },
            );
            let copies = out
                .platform_output
                .commands
                .iter()
                .filter(|command| matches!(command, egui::OutputCommand::CopyText(_)))
                .count();
            out.drop_without_applying_deltas();
            copies
        };
        run(Vec::new(), true);
        run(Vec::new(), false);
        assert_eq!(run(vec![hover_grid(), egui::Event::Copy], false), 0);
    }

    /// A click on the cell showing `text`.
    fn click_cell(ctx: &egui::Context, rs: &ResultSet, view: &GridView<'_>, text: &str) {
        let mut widths = vec![40.0, 40.0];
        let at = frame_of(ctx, rs, &mut widths, None, view, &[]).center(text);
        frame_of(ctx, rs, &mut widths, None, view, &click_in(at));
    }

    // a plain Shift-click replaces the range from the anchor, Ctrl+Shift-click adds to the pick, and
    // a Ctrl-click moves the anchor: an accumulating Shift range, a Ctrl+Shift that replaces or a
    // stale anchor copies rows the user did not pick.
    #[test]
    fn shift_replaces_ctrl_shift_adds_and_ctrl_click_moves_the_anchor() {
        let ctx = egui::Context::default();
        let rs = two_columns(7);
        let view = GridView::default();
        let rows = |picked: &[usize]| {
            let mut lines = vec!["a\tb".to_owned()];
            lines.extend(picked.iter().map(|row| format!("a{row}\tb{row}")));
            lines.join("\n")
        };

        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "4", egui::Modifiers::SHIFT);
        click_number(&ctx, &rs, &view, "1", egui::Modifiers::SHIFT);
        assert_eq!(copy_now(&ctx, &rs, &view), rows(&[1, 2]));

        click_number(&ctx, &rs, &view, "5", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "1", egui::Modifiers::COMMAND);
        let both = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        click_number(&ctx, &rs, &view, "3", both);
        assert_eq!(copy_now(&ctx, &rs, &view), rows(&[1, 2, 3, 5]));
    }

    // a click on a cell or an arrow key ends the row pick: Ctrl+C would otherwise copy rows the
    // user no longer sees selected, instead of the cell they just chose.
    #[test]
    fn a_cell_click_or_an_arrow_key_drops_the_row_pick() {
        let ctx = egui::Context::default();
        let rs = two_columns(3);
        let view = GridView::default();
        let mut widths = vec![40.0, 40.0];

        click_cell(&ctx, &rs, &view, "a1");
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        click_cell(&ctx, &rs, &view, "b3");
        assert_eq!(copy_now(&ctx, &rs, &view), "b3");

        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &view,
            &[hover(), key(egui::Key::ArrowUp, egui::Modifiers::NONE)],
        );
        assert_eq!(copy_now(&ctx, &rs, &view), "b2");
    }

    // a pick is a set of display rows: after a re-sort they are other rows, so it must be gone
    // rather than copy rows nobody picked.
    #[test]
    fn a_pick_does_not_survive_a_new_sort() {
        let ctx = egui::Context::default();
        let rs = two_columns(3);
        click_number(&ctx, &rs, &GridView::default(), "2", egui::Modifiers::NONE);
        let order = [2, 1, 0];
        let sorted = GridView {
            order: Some(&order),
            sorted: Some((0, true)),
            ..GridView::default()
        };
        assert_eq!(copy_now(&ctx, &rs, &sorted), "");
    }

    // the menu's Copy leaves the header out and Copy with header puts it first, for the picked rows.
    #[test]
    fn the_row_menu_copies_with_and_without_header() {
        let ctx = egui::Context::default();
        let rs = two_columns(3);
        let view = GridView::default();
        let mut widths = vec![40.0, 40.0];
        click_number(&ctx, &rs, &view, "2", egui::Modifiers::NONE);
        click_number(&ctx, &rs, &view, "3", egui::Modifiers::SHIFT);

        for (entry, expected) in [
            ("Copy", "a2\tb2\na3\tb3"),
            ("Copy with header", "a\tb\na2\tb2\na3\tb3"),
        ] {
            let number = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("2");
            frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(number));
            let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
            let copied = frame_of(
                &ctx,
                &rs,
                &mut widths,
                None,
                &view,
                &click_in(menu.center(entry)),
            )
            .copied;
            assert_eq!(copied, expected, "{entry}");
        }
    }

    /// The pointer over the grid's body, below the text edit.
    fn hover_grid() -> egui::Event {
        egui::Event::PointerMoved(egui::pos2(20.0, 60.0))
    }

    // a search hit must show where it matched: the matched field's cell tinted, the match column
    // drawn and copied without the control markers, a match past the first line of a value shown.
    #[test]
    fn matched_cells_are_tinted_and_no_marker_is_drawn() {
        use crate::model::result::{MATCH_END, MATCH_START};
        let rs = hits();
        let ctx = egui::Context::default();
        let mut widths = vec![160.0; rs.columns().len()];
        let drawn = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &[hover(), egui::Event::Copy],
        );

        for text in drawn.texts() {
            assert!(!text.contains([MATCH_START, MATCH_END]), "{text:?}");
        }
        assert!(drawn.texts().contains(&"note: first then paid"));
        assert_eq!(drawn.copied, "note: first then paid");
        let row = frame(
            &ctx,
            &rs,
            &mut widths,
            Some(Selection { row: 0, col: 0 }),
            &[
                hover(),
                key(
                    egui::Key::C,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                ),
            ],
        )
        .copied;
        assert!(row.starts_with("note: first then paid\t"), "{row:?}");
        let tint = ctx
            .global_style()
            .visuals
            .selection
            .bg_fill
            .gamma_multiply(MATCH_TINT);
        let tinted = |text: &str| {
            let at = drawn.center(text);
            drawn
                .fills
                .iter()
                .any(|(rect, fill)| *fill == tint && rect.contains(at))
        };
        assert!(tinted("first…"), "the note of the first hit matched");
        assert!(tinted("paid"), "city.keyword falls in the city column");
        assert!(!tinted("Ghent"));
        assert!(!tinted("x"));
    }

    // `match` is no field of the index: sorting or filtering on it sends a query ES rejects.
    #[test]
    fn the_match_column_neither_sorts_nor_filters() {
        let rs = hits();
        let mut widths = vec![160.0; rs.columns().len()];
        let view = GridView {
            filterable: true,
            ..GridView::default()
        };
        let ctx = egui::Context::default();
        let header = frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("match");
        let asked = frame_of(&ctx, &rs, &mut widths, None, &view, &click_in(header)).asked;
        assert_eq!(asked, None);
        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(header));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(
            !menu.texts().contains(&FILTER_ON_COLUMN),
            "{:?}",
            menu.texts()
        );

        let ctx = egui::Context::default();
        let cell =
            frame_of(&ctx, &rs, &mut widths, None, &view, &[]).center("note: first then paid");
        frame_of(&ctx, &rs, &mut widths, None, &view, &right_click_in(cell));
        let menu = frame_of(&ctx, &rs, &mut widths, None, &view, &[]);
        assert!(menu.texts().contains(&COPY_AS), "the menu is open");
        assert!(!menu.texts().contains(&FILTER_ON_VALUE));
        assert!(!menu.texts().contains(&EXCLUDE_VALUE));
    }

    /// The hits set of two search hits: the first matched in `note` past its first line, the
    /// second in the `city.keyword` sub-field.
    fn hits() -> ResultSet {
        use crate::es::console::{EsRequest, Method};
        let req = EsRequest {
            method: Method::Get,
            path: "/orders/_search".to_owned(),
            body: None,
        };
        crate::es::reply::shape(
            &req,
            &serde_json::json!({"hits": {"hits": [
                {"_index": "orders", "_id": "1", "_score": 1.0,
                 "_source": {"city": "Ghent", "note": "first\nthen paid"},
                 "highlight": {"note": ["first\nthen \u{E000}paid\u{E001}"]}},
                {"_index": "orders", "_id": "2", "_score": 1.0,
                 "_source": {"city": "paid", "note": "x"},
                 "highlight": {"city.keyword": ["\u{E000}paid\u{E001}"]}}
            ]}}),
        )
        .remove(0)
    }

    // a JSON cell drawn on one line is parsed when the grid first draws it and never again: a grid
    // that re-detects every visible cell on every frame parses a hundred documents sixty times a
    // second.
    #[test]
    fn a_json_cell_is_detected_once_over_ten_frames() {
        let mut rs = ResultSet::new(vec![ColumnMeta {
            name: "doc".to_owned(),
            type_name: String::new(),
        }]);
        for index in 0..100 {
            rs.push_cell(|text| {
                text.push_str(&format!("{{\n  \"n\": {index}\n}}"));
                true
            })
            .expect("a cell inside the arena");
        }
        let ctx = egui::Context::default();
        let mut widths = vec![200.0];
        let mut forms = Forms::default();
        let mut seen = Vec::new();
        for _ in 0..10 {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1_200.0, 4_000.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    show_grid(ui, &rs, &mut widths, None, &GridView::default(), &mut forms);
                },
            );
            seen = text_of_shapes(&out.shapes);
            out.drop_without_applying_deltas();
        }
        assert!(
            seen.iter().any(|text| text == "{\"n\":99}"),
            "the cells are drawn on one line: {seen:?}"
        );
        assert_eq!(forms.built, 100, "one detection per visible cell");
    }

    // a grid scrolled through a dozen screens keeps forms for the window of screens it draws: a
    // cache that never lets go holds one entry per cell ever drawn, which grows the app by half a
    // gigabyte on a million rows and stutters while it rehashes.
    #[test]
    fn scrolling_keeps_forms_for_a_window_of_screens() {
        let mut rs = ResultSet::new(vec![ColumnMeta {
            name: "n".to_owned(),
            type_name: "int".to_owned(),
        }]);
        for row in 0..20_000 {
            rs.push_cell(|text| {
                text.push_str(&format!("{}", 1_234_567 - row));
                true
            })
            .expect("a cell inside the arena");
        }
        let view = GridView {
            formats: CellFormat {
                numbers: NumberFormat::Comma,
                ..CellFormat::default()
            },
            ..GridView::default()
        };
        let ctx = egui::Context::default();
        let mut widths = vec![200.0];
        let mut forms = Forms::default();
        let mut screen = 0;
        for frame in 0..12 {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1_200.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    if frame > 0 {
                        ui.scroll_with_delta_animation(
                            egui::vec2(0.0, -800.0),
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    show_grid(ui, &rs, &mut widths, None, &view, &mut forms);
                },
            );
            out.drop_without_applying_deltas();
            if frame == 0 {
                screen = forms.cells.len();
            }
        }
        assert!(screen > 0, "the first frame draws a screen of cells");
        assert!(
            forms.built > screen,
            "the scroll reached new cells: {} forms built against a screen of {screen}",
            forms.built,
        );
        assert!(
            forms.cells.len() <= FORM_SCREENS * screen,
            "a dozen screens of scrolling kept {} forms, more than the {} of {FORM_SCREENS} screens",
            forms.cells.len(),
            FORM_SCREENS * screen,
        );
    }

    // egui keeps a rect for every focus-interested id it has ever seen, and only prunes that map
    // when the user walks the ui with Tab or the arrows: a grid that names a cell by its row leaves
    // one behind for every row it scrolls past, which costs hundreds of megabytes over a million
    // rows and a hundred-millisecond frame whenever the map rehashes.
    #[test]
    fn scrolling_a_million_rows_asks_egui_for_no_new_focus_ids() {
        let mut rs = ResultSet::new(vec![
            ColumnMeta {
                name: "n".to_owned(),
                type_name: "int".to_owned(),
            },
            ColumnMeta {
                name: "m".to_owned(),
                type_name: "int".to_owned(),
            },
        ]);
        for row in 0..1_000_000 {
            for _ in 0..2 {
                rs.push_cell(|text| {
                    text.push_str(&row.to_string());
                    true
                })
                .expect("a cell inside the arena");
            }
        }
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut widths = vec![200.0, 200.0];
        let mut forms = Forms::default();
        let mut first: HashSet<egui::accesskit::NodeId> = HashSet::new();
        let mut seen: HashSet<egui::accesskit::NodeId> = HashSet::new();
        let mut per_frame: Vec<usize> = Vec::new();
        for frame in 0..200 {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1_200.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    if frame > 0 {
                        ui.scroll_with_delta_animation(
                            egui::vec2(0.0, -800.0),
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    show_grid(ui, &rs, &mut widths, None, &GridView::default(), &mut forms);
                },
            );
            let ids = focus_ids(&out);
            if frame == 0 {
                first = ids.iter().copied().collect();
            }
            per_frame.push(ids.len());
            seen.extend(ids.iter().copied());
            out.drop_without_applying_deltas();
        }
        assert!(
            first.len() > 20,
            "the grid draws cells egui can focus: {} ids on the first screen",
            first.len(),
        );
        assert!(
            seen.len() <= first.len() + 8,
            "two hundred screens of a million rows handed egui {} ids, more than the {} of the \
             first screen plus the handful egui keeps for its own chrome",
            seen.len(),
            first.len(),
        );
        // the ids of a frame name the places it draws: the row-number target and one per visible
        // cell, so a frame asks for the same number of them however far it has scrolled.
        let least = per_frame.iter().min().copied().unwrap_or(0);
        let most = per_frame.iter().max().copied().unwrap_or(0);
        assert!(
            most - least <= 4,
            "a frame of the grid asks egui for {} ids at the top and {most} at the most, {least} \
             at the least, over {} frames",
            per_frame[0],
            per_frame.len(),
        );
    }

    // the grid's click targets are named by the place on screen they are drawn in, so a click after
    // a scroll has to reach the row the frame draws there now and not the row that first filled
    // that slot.
    #[test]
    fn a_click_after_a_scroll_selects_the_row_drawn_there() {
        let values: Vec<String> = (0..400)
            .flat_map(|row| [format!("a{row}"), format!("b{row}")])
            .collect();
        let cells: Vec<Option<&str>> = values.iter().map(|value| Some(value.as_str())).collect();
        let rs = table(&["left", "right"], &cells);
        let mut widths = vec![120.0, 120.0];
        let ctx = egui::Context::default();

        let first = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);
        // the wheel over the grid slides its rows up under the pointer
        let over = first.center("a0");
        frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView::default(),
            &wheel_over(over, -400.0),
        );
        // the area keeps gliding to where the wheel asked it to go: a frame of its own settles it.
        let mut scrolled = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);
        for _ in 0..8 {
            scrolled = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);
        }
        let fresh: Vec<&str> = scrolled
            .texts()
            .iter()
            .filter(|text| text.starts_with('a') && !first.texts().contains(text))
            .copied()
            .collect();
        assert!(
            !fresh.is_empty(),
            "the scroll drew rows the first screen did not: {:?}",
            scrolled.texts()
        );

        let wanted = fresh[fresh.len() / 2];
        let row: usize = wanted[1..]
            .parse()
            .unwrap_or_else(|_| panic!("{wanted} names a row"));
        let asked = frame_of(
            &ctx,
            &rs,
            &mut widths,
            None,
            &GridView::default(),
            &click_in(scrolled.center(wanted)),
        );
        assert_eq!(
            asked.selected,
            Some(Selection { row, col: 0 }),
            "the click lands on the row drawn at that place now",
        );
    }

    /// The text drawn in `shapes`.
    fn text_of_shapes(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// A set of one hit: a nested array of objects, an array of scalars, a `date` field and the hit's
    /// id, the columns an index tab draws.
    fn hit(columns: &[(&str, &str)], cells: &[&str]) -> ResultSet {
        let mut rs = ResultSet::new(
            columns
                .iter()
                .map(|(name, type_name)| ColumnMeta {
                    name: (*name).to_owned(),
                    type_name: (*type_name).to_owned(),
                })
                .collect(),
        );
        for cell in cells {
            rs.push_cell(|text| {
                text.push_str(cell);
                true
            })
            .expect("a cell inside the arena");
        }
        rs
    }

    /// A grid of an index tab: document cells are summarised and the column `id` names is drawn weak.
    fn documents(id: usize) -> GridView<'static> {
        GridView {
            documents: true,
            weak: Some(id),
            ..GridView::default()
        }
    }

    /// A grid of an index tab with no weak column: every column holds a document field.
    fn doc_grid() -> GridView<'static> {
        GridView {
            documents: true,
            ..GridView::default()
        }
    }

    /// What the grid draws for one cell of `cell` in a column named `name` of server type `type_name`.
    fn drawn_cell(name: &str, type_name: &str, cell: &str) -> Drawn {
        let rs = hit(&[(name, type_name)], &[cell]);
        let ctx = egui::Context::default();
        let mut widths = vec![400.0];
        frame_of(&ctx, &rs, &mut widths, None, &doc_grid(), &[])
    }

    /// The texts on screen once the pointer has rested on the cell showing `shown`.
    fn hovered(
        ctx: &egui::Context,
        rs: &ResultSet,
        widths: &mut [f32],
        view: &GridView<'_>,
        shown: &str,
    ) -> Vec<String> {
        let at = frame_of(ctx, rs, widths, None, view, &[]).center(shown);
        ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
        let mut texts = Vec::new();
        for step in 1..9 {
            let out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_max(
                        egui::Pos2::ZERO,
                        egui::pos2(1_200.0, 800.0),
                    )),
                    time: Some(f64::from(step) * 0.5),
                    focused: true,
                    events: vec![egui::Event::PointerMoved(at)],
                    ..Default::default()
                },
                |ui| {
                    show_grid(ui, rs, widths, None, view, &mut Forms::default());
                },
            );
            texts = text_of_shapes(&out.shapes);
            out.drop_without_applying_deltas();
        }
        texts
    }

    // a nested array of objects shows as a count of the field it is, and the hit's id reads weak as the
    // row numbers do: a grid of 20 000 orders that shows every `lines` array in full is unreadable,
    // and a summary written into the set would export documents nobody stored.
    #[test]
    fn a_nested_array_shows_its_count_and_copies_its_json() {
        let raw = r#"[{"sku":"A-1","qty":2},{"sku":"B-2","qty":1}]"#;
        let rs = hit(&[("lines", "keyword"), ("_id", "keyword")], &[raw, "o-1"]);
        let ctx = egui::Context::default();
        let mut widths = vec![200.0; 2];
        let drawn = frame_of(&ctx, &rs, &mut widths, None, &documents(1), &[]);
        assert!(drawn.texts().contains(&"2 lines"), "{:?}", drawn.texts());
        assert_eq!(
            drawn.color("2 lines"),
            drawn.color("1"),
            "the count reads as the row numbers beside the grid"
        );
        assert_eq!(
            drawn.color("o-1"),
            drawn.color("1"),
            "the hit's id names a document, it is not a value"
        );
        assert!(
            !drawn.texts().iter().any(|text| text.contains("sku")),
            "the JSON is not drawn: {:?}",
            drawn.texts()
        );
        assert_eq!(rs.cell(0, 0), Some(raw), "the set keeps the raw JSON");
        assert_eq!(
            row_tsv(&rs, 0, CellFormat::default()),
            format!("{raw}\to-1"),
            "the copy stays canonical"
        );
        let mut json = Vec::new();
        export(&rs, (0..1).into(), None, Format::Json, "", &mut json).expect("an export");
        let json = String::from_utf8(json).expect("utf-8");
        assert!(
            json.contains("A-1"),
            "the export carries the document: {json}"
        );
        assert!(!json.contains("2 lines"), "never the summary: {json}");
        let hovered = hovered(&ctx, &rs, &mut widths, &documents(1), "2 lines");
        assert!(
            hovered.iter().any(|text| text == raw),
            "a hover shows what the cell holds: {hovered:?}"
        );
    }

    // the summary of a document cell names the field it is and counts what it holds: a dotted column
    // names its last part, a field that is no regular plural keeps its own spelling, an array that
    // holds more than objects shows those values, and a cell that only starts like JSON keeps its text.
    #[test]
    fn a_document_summary_names_its_field_and_counts_what_it_holds() {
        for (column, cell, shown) in [
            ("lines", r#"[{"a":1}]"#, "1 line"),
            ("lines", r#"[{"a":1},{"a":2}]"#, "2 lines"),
            ("order.lines", r#"[{"a":1}]"#, "1 line"),
            ("item", r#"[{"a":1}]"#, "1 item"),
            ("item", r#"[{"a":1},{"a":2}]"#, "2 items"),
            ("status", r#"[{"a":1}]"#, "1 status"),
            ("status", r#"[{"a":1},{"a":2}]"#, "2 statuses"),
            ("address", r#"[{"a":1}]"#, "1 address"),
            ("city", r#"[{"a":1},{"a":2}]"#, "2 cities"),
            ("cities", r#"[{"a":1}]"#, "1 city"),
            ("box", r#"[{"a":1},{"a":2}]"#, "2 boxes"),
            ("tags", r#"["a",{"b":1}]"#, r#"a, {"b":1}"#),
            ("rows", "[[1,2],[3]]", "[1,2], [3]"),
            ("settings", r#"{"a":1}"#, "{1 field}"),
            ("settings", "{}", "{0 fields}"),
            ("broken", "[abc", "[abc"),
            ("note", "plain", "plain"),
        ] {
            let drawn = drawn_cell(column, "keyword", cell);
            assert!(
                drawn.texts().contains(&shown),
                "{column} {cell}: {:?}",
                drawn.texts()
            );
        }
    }

    // an array of scalars shows its values, whole while they fit and cut with an ellipsis past
    // SUMMARY_CHARS: a hundred tags would push every other column out of the window, and a cut that
    // ignores character boundaries turns the cell into replacement characters.
    #[test]
    fn an_array_of_scalars_shows_its_values_cut_at_sixty() {
        for (cell, shown) in [
            (r#"["a","b","c"]"#, "a, b, c"),
            (r#"[1,true,null,"x"]"#, "1, true, null, x"),
        ] {
            let drawn = drawn_cell("tags", "keyword", cell);
            assert!(
                drawn.texts().contains(&shown),
                "{cell}: {:?}",
                drawn.texts()
            );
        }
        for (items, letter) in [(20, "x"), (21, "x"), (21, "é")] {
            let cell = scalar_cell(items, letter);
            let drawn = drawn_cell("tags", "keyword", &cell);
            let shown = drawn
                .texts()
                .into_iter()
                .find(|text| !text.is_empty() && text.chars().count() > 10)
                .expect("the tags are drawn");
            let whole = 3 * items - 2;
            assert_eq!(
                shown.chars().count(),
                whole.min(SUMMARY_CHARS) + usize::from(whole > SUMMARY_CHARS),
                "{items} tags of {letter}: {shown}"
            );
            assert_eq!(shown.ends_with('…'), whole > SUMMARY_CHARS, "{shown}");
        }
    }

    /// A JSON array of `items` copies of `letter`, as one cell.
    fn scalar_cell(items: usize, letter: &str) -> String {
        let list: Vec<String> = (0..items).map(|_| format!("\"{letter}\"")).collect();
        format!("[{}]", list.join(","))
    }

    // an Elasticsearch `date` cell holds an ISO instant with seconds, a fraction and a zone: the grid
    // shows the minute the user reads, and a `date` field holding a plain day, free text or a date not
    // spelled as an instant is drawn as it came — as does an instant in a column that is no date,
    // where nothing says what the text means. The near-misses matter on their own: the minute is cut
    // out of the text by byte position, which is only safe where the shape proved those bytes ASCII.
    #[test]
    fn a_date_column_shows_an_instant_without_its_seconds_or_zone() {
        for (type_name, cell, shown) in [
            ("date", "2026-01-15T08:30:00Z", "2026-01-15 08:30"),
            ("date", "2026-01-15T08:30:45.123456Z", "2026-01-15 08:30"),
            ("date", "2026-01-15T08:30:00+01:00", "2026-01-15 08:30"),
            ("date_nanos", "2026-01-15T08:30:00Z", "2026-01-15 08:30"),
            ("date", "2026-02-03", "2026-02-03"),
            ("date", "gisteren", "gisteren"),
            ("date", "2026-1-15T08:30:00Z", "2026-1-15T08:30:00Z"),
            ("date", "2026-01-15T08:300Z", "2026-01-15T08:300Z"),
            ("date", "2026-01-15T08:3", "2026-01-15T08:3"),
            ("date", "2026-01-15T08:30:0", "2026-01-15T08:30:0"),
            ("date", "2026-01-15T08:3é", "2026-01-15T08:3é"),
            ("keyword", "2026-01-15T08:30:00Z", "2026-01-15T08:30:00Z"),
        ] {
            let drawn = drawn_cell("created", type_name, cell);
            assert!(
                drawn.texts().contains(&shown),
                "{type_name} {cell}: {:?}",
                drawn.texts()
            );
        }
        let rs = hit(&[("created", "date")], &["2026-01-15T08:30:00Z"]);
        let ctx = egui::Context::default();
        let mut widths = vec![200.0];
        let hovered = hovered(
            &ctx,
            &rs,
            &mut widths,
            &GridView::default(),
            "2026-01-15 08:30",
        );
        assert!(
            hovered.iter().any(|text| text == "2026-01-15T08:30:00Z"),
            "a hover shows the whole instant: {hovered:?}"
        );
        assert_eq!(rs.cell(0, 0), Some("2026-01-15T08:30:00Z"));
    }

    // a grid that shows no documents keeps its JSON cells as JSON: a `varchar` holding an array is
    // the text of that array, and nothing was ever counted for it.
    #[test]
    fn a_grid_without_documents_keeps_its_json_cells_as_json() {
        let rs = hit(
            &[("payload", "nvarchar")],
            &[r#"[{"sku":"A-1"},{"sku":"B-2"}]"#],
        );
        let ctx = egui::Context::default();
        let mut widths = vec![400.0];
        let drawn = frame_of(&ctx, &rs, &mut widths, None, &GridView::default(), &[]);
        assert!(
            drawn
                .texts()
                .iter()
                .any(|text| text.starts_with(r#"[{"sku":"A-1"}"#)),
            "{:?}",
            drawn.texts()
        );
    }

    // a column width is measured on the summary, not on the JSON behind it: a `lines` column sampled
    // at its raw text takes the whole window for three characters of count.
    #[test]
    fn a_document_column_is_as_wide_as_its_summary() {
        let rs = hit(
            &[("lines", "keyword")],
            &[r#"[{"sku":"A-1","qty":2},{"sku":"B-2","qty":1}]"#],
        );
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), true),
            vec![7.0],
            "`2 lines` is seven characters, the header is five"
        );
        assert_eq!(
            column_widths(&rs, 10, 1.0, 0.0, 1_000.0, CellFormat::default(), false)[0],
            45.0,
            "without documents the JSON itself is measured"
        );
    }
}
