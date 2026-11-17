//! One Elasticsearch hit as the document it is: its `_id`, its fields in the order the grid has
//! them, an array of objects as a small table, an object as a group, scalars as the value view
//! reads them.
//!
//! The hits set carries the document flat: one column per dotted path of `_source`, an array left
//! as the JSON text of the cell. Reading it back is what puts `lines` under `lines` again.

use std::sync::{Arc, Weak};

use egui::RichText;
use serde_json::{Map, Value};

use crate::es::reply::ID_COLUMN;
use crate::model::result::ResultSet;
use crate::model::sort::{ValueKind, value_kind};
use crate::ui::theme::{self, Tone};
use crate::ui::value_view::{self, MAX_ARRAY_ITEMS};

/// The columns a hits set carries around the document rather than in it.
const META_COLUMNS: [&str; 3] = ["match", "_index", "_score"];

/// What a pane keeps the document it last showed under.
const CACHE: &str = "document view cache";

/// One hit as the pane shows it: the id the server answered and the fields of its `_source`.
pub struct Document {
    /// The `_id` of the hit as the set carries it; empty when the set names none.
    id: String,
    /// The fields of its `_source`, in the order the set has its columns.
    fields: Vec<Entry>,
}

impl Document {
    /// The document of `row` of `set`: the hit's `_id` and the fields its columns carry, read back
    /// into the shape they had in `_source`. None for a row there is no such row of, and for a set
    /// that names no document at all — an aggregation or a `_cat` answer is no hit.
    pub fn of(set: &ResultSet, row: usize) -> Option<Self> {
        let id_of = set
            .columns()
            .iter()
            .position(|column| column.name == ID_COLUMN)?;
        if row >= set.row_count() {
            return None;
        }
        let id = set.cell(row, id_of).unwrap_or_default().to_owned();
        let mut fields: Vec<Entry> = Vec::new();
        for (col, column) in set.columns().iter().enumerate() {
            if col == id_of {
                continue;
            }
            if META_COLUMNS.contains(&column.name.as_str()) {
                continue;
            }
            let Some(text) = set.cell(row, col) else {
                // a field this hit does not carry: the set has the column because another hit does
                continue;
            };
            let value = cell(text, &column.type_name);
            let path: Vec<&str> = column.name.split('.').collect();
            insert(&mut fields, &path, value);
        }
        Some(Self { id, fields })
    }

    /// The `_id` the server answered for this hit.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The `_source` of this hit as JSON text: what `Copy as JSON` puts on the clipboard.
    pub fn json(&self) -> String {
        let mut source = Map::new();
        for entry in &self.fields {
            source.insert(entry.name.clone(), entry.value.value());
        }
        serde_json::to_string(&Value::Object(source)).unwrap_or_else(|_| "{}".to_owned())
    }
}

/// One field of a document: the name its column names it with, and what it holds.
struct Entry {
    /// The field's own name, without the path that leads to it.
    name: String,
    /// What the field holds.
    value: Field,
}

/// What a field of a document holds, in the shape the pane draws it.
enum Field {
    /// A scalar: a string, a number, a flag or a null.
    Leaf(Value),
    /// An object: its fields, in the order the set has them.
    Group(Vec<Entry>),
    /// An array of objects: one column per key, one row per item.
    Table(Table),
    /// An array of anything else: its items.
    List(Vec<Field>),
}

/// A nested array as a small table: the keys of its items, and the fields under them.
struct Table {
    /// The keys of its items, in first-seen order.
    columns: Vec<String>,
    /// One row per item: a field under every column, None where the item holds no such key.
    rows: Vec<Vec<Option<Field>>>,
}

impl Field {
    /// The JSON value this field holds, its nested shape put back the way the set flattened it.
    fn value(&self) -> Value {
        match self {
            Self::Leaf(value) => value.clone(),
            Self::Group(fields) => {
                let mut object = Map::new();
                for entry in fields {
                    object.insert(entry.name.clone(), entry.value.value());
                }
                Value::Object(object)
            }
            Self::Table(table) => Value::Array(
                table
                    .rows
                    .iter()
                    .map(|row| {
                        let mut item = Map::new();
                        for (name, cell) in table.columns.iter().zip(row) {
                            if let Some(field) = cell {
                                item.insert(name.clone(), field.value());
                            }
                        }
                        Value::Object(item)
                    })
                    .collect(),
            ),
            Self::List(items) => Value::Array(items.iter().map(Self::value).collect()),
        }
    }
}

/// The text of a cell as the JSON value it holds: an array or an object is what the set kept as
/// JSON text; anything else follows the kind the column's server type says it is, so a keyword that
/// reads as a number stays the text it was.
fn cell(text: &str, type_name: &str) -> Value {
    if let Ok(value @ (Value::Array(_) | Value::Object(_))) = serde_json::from_str(text) {
        return value;
    }
    match value_kind(type_name) {
        ValueKind::Number => {
            serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned()))
        }
        ValueKind::Bit => match text {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            other => Value::String(other.to_owned()),
        },
        _ => Value::String(text.to_owned()),
    }
}

/// Adds the field `path` names to `fields`, opening the group every segment but the last names and
/// keeping the order the set has its columns in.
fn insert(fields: &mut Vec<Entry>, path: &[&str], value: Value) {
    let Some(head) = path.first().copied() else {
        return;
    };
    let rest = &path[1..];
    if rest.is_empty() {
        push(fields, head, shaped(value));
        return;
    }
    match fields.iter_mut().find(|entry| entry.name == *head) {
        // the group is already open: the rest of the path goes into it
        Some(entry) => {
            if let Field::Group(children) = &mut entry.value {
                insert(children, rest, value);
            }
        }
        // no field of that name yet: open the group the path runs through and put the field in it
        None => {
            let mut group: Vec<Entry> = Vec::new();
            insert(&mut group, rest, value);
            push(fields, head, Field::Group(group));
        }
    }
}

/// Appends `name` and what it holds, or writes over the field of that name that is already there.
fn push(fields: &mut Vec<Entry>, name: &str, value: Field) {
    match fields.iter_mut().find(|entry| entry.name == name) {
        Some(entry) => entry.value = value,
        None => fields.push(Entry {
            name: name.to_owned(),
            value,
        }),
    }
}

/// The field a JSON value becomes: an array of objects a table, any other array a list, an object a
/// group, a scalar itself.
fn shaped(value: Value) -> Field {
    match value {
        Value::Array(items) if items.iter().all(Value::is_object) && !items.is_empty() => {
            Field::Table(table(items))
        }
        Value::Array(items) => Field::List(items.into_iter().map(shaped).collect()),
        Value::Object(object) => Field::Group(
            object
                .into_iter()
                .map(|(name, child)| Entry {
                    name,
                    value: shaped(child),
                })
                .collect(),
        ),
        leaf => Field::Leaf(leaf),
    }
}

/// The rows of an array of objects as a table: every key the items carry becomes a column, in the
/// order the items first carry it.
fn table(items: Vec<Value>) -> Table {
    let mut columns: Vec<String> = Vec::new();
    for item in &items {
        for name in item.as_object().into_iter().flatten().map(|(name, _)| name) {
            if !columns.contains(name) {
                columns.push(name.to_owned());
            }
        }
    }
    let rows = items
        .iter()
        .map(|item| {
            columns
                .iter()
                .map(|name| {
                    item.get(name.as_str())
                        .map(|value| shaped(value.clone()))
                        .filter(|field| !matches!(field, Field::Leaf(Value::Null)))
                })
                .collect()
        })
        .collect();
    Table { columns, rows }
}

/// The document of `row` of `set`, read once for that row and handed back to every frame that shows
/// it; None when the set has no such row.
pub fn cached(ui: &egui::Ui, set: &Arc<ResultSet>, row: usize) -> Option<Arc<Document>> {
    let id = ui.scope_id().with(CACHE);
    ui.ctx().data_mut(|data| {
        let held = data.get_temp_mut_or_insert_with(id, Held::default);
        if !held.holds(set, row) {
            *held = Held::of(set, row);
        }
        held.document.as_ref().map(Arc::clone)
    })
}

/// What a pane holds: the document of one row, and a handle on the set it was read from that is
/// enough to tell that set from the next one and never enough to keep its rows alive. The pane
/// lives in egui's data, which gives nothing back, so a closed tab would otherwise leave its whole
/// result set held here.
#[derive(Clone, Default)]
struct Held {
    /// The set the document was read from; it answers only while a tab still holds that set.
    set: Option<Weak<ResultSet>>,
    /// The row of that set it was read from.
    row: usize,
    /// The document a frame draws.
    document: Option<Arc<Document>>,
}

impl Held {
    /// The entry for `row` of `set`.
    fn of(set: &Arc<ResultSet>, row: usize) -> Self {
        Self {
            set: Some(Arc::downgrade(set)),
            row,
            document: Document::of(set, row).map(Arc::new),
        }
    }

    /// Whether this is the document of exactly this row of exactly this set: a search run again
    /// answers with another set, and the document of the old one says nothing about the new. The
    /// handle is raised to a set before its address is compared, so a set that is gone cannot be
    /// mistaken for a later one that took its memory.
    fn holds(&self, set: &Arc<ResultSet>, row: usize) -> bool {
        self.row == row
            && self
                .set
                .as_ref()
                .is_some_and(|held| held.upgrade().is_some_and(|held| Arc::ptr_eq(&held, set)))
    }
}

/// Draws the fields of `document`: a scalar on a line of its own, an object as a group, a nested
/// array as a small table.
pub fn show(ui: &mut egui::Ui, document: &Document) {
    egui::ScrollArea::vertical()
        .id_salt("document")
        .show(ui, |ui| show_fields(ui, &document.fields, ""));
}

/// Draws the fields of one group, each of them salted with the `path` that leads to it so two groups
/// of the same name open on their own.
fn show_fields(ui: &mut egui::Ui, fields: &[Entry], path: &str) {
    for entry in fields {
        let at = if path.is_empty() {
            entry.name.clone()
        } else {
            format!("{path}.{}", entry.name)
        };
        match &entry.value {
            Field::Leaf(value) => {
                ui.horizontal(|ui| {
                    ui.colored_label(theme::tone_color(Tone::Key), format!("{}:", entry.name));
                    value_view::show_scalar(ui, value);
                });
            }
            Field::Group(children) => {
                egui::CollapsingHeader::new(format!(
                    "{} {{{} fields}}",
                    entry.name,
                    children.len()
                ))
                .id_salt(&at)
                .show(ui, |ui| show_fields(ui, children, &at));
            }
            Field::Table(table) => show_table(ui, &entry.name, &at, table),
            Field::List(items) => {
                egui::CollapsingHeader::new(format!("{} [{} items]", entry.name, items.len()))
                    .id_salt(&at)
                    .show(ui, |ui| {
                        for (index, item) in items.iter().enumerate().take(MAX_ARRAY_ITEMS) {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    theme::tone_color(Tone::Comment),
                                    format!("{index}:"),
                                );
                                show_inline(ui, item);
                            });
                        }
                        if items.len() > MAX_ARRAY_ITEMS {
                            ui.weak(format!("… {} more items", items.len() - MAX_ARRAY_ITEMS));
                        }
                    });
            }
        }
    }
}

/// Draws a nested array as a small table: its keys as columns, its items as rows, every row the
/// height a row is everywhere else in the app.
fn show_table(ui: &mut egui::Ui, name: &str, at: &str, table: &Table) {
    ui.label(RichText::new(format!("{name} [{} items]", table.rows.len())).strong());
    let row_height = ui.text_style_height(&egui::TextStyle::Body);
    let header_height = row_height + 2.0 * ui.spacing().button_padding.y;
    let mut builder = egui_extras::TableBuilder::new(ui).id_salt(at).striped(true);
    for _ in &table.columns {
        builder = builder.column(egui_extras::Column::auto());
    }
    builder
        .header(header_height, |mut header| {
            for column in &table.columns {
                header.col(|ui| {
                    ui.strong(column);
                });
            }
        })
        .body(|body| {
            body.rows(row_height, table.rows.len(), |mut row| {
                for cell in &table.rows[row.index()] {
                    row.col(|ui| {
                        if let Some(field) = cell {
                            show_inline(ui, field);
                        }
                    });
                }
            });
        });
}

/// Draws a field where no line of its own fits: a scalar as the value view draws it, anything else
/// as the JSON it holds.
fn show_inline(ui: &mut egui::Ui, field: &Field) {
    match field {
        Field::Leaf(value) => value_view::show_scalar(ui, value),
        nested => {
            ui.label(nested.value().to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;
    use serde_json::json;

    use super::*;
    use crate::model::result::ColumnMeta;

    /// A hits set of one row: these (`name`, `type`) columns with these cells, row-major; an empty
    /// cell is NULL, the way the thread writes a field the hit does not carry.
    fn hit(columns: &[(&str, &str)], cells: &[&str]) -> ResultSet {
        let mut set = ResultSet::new(
            columns
                .iter()
                .map(|(name, type_name)| ColumnMeta {
                    name: (*name).to_owned(),
                    type_name: (*type_name).to_owned(),
                })
                .collect(),
        );
        for cell in cells {
            set.push_cell(|text| {
                text.push_str(cell);
                !cell.is_empty()
            })
            .expect("a cell inside the arena");
        }
        set
    }

    /// A hits set of `rows` rows: a city, a status and an id per row, the way an index search
    /// answers.
    fn hits(rows: usize) -> ResultSet {
        let mut set = hit(
            &[
                ("city", "keyword"),
                ("status", "keyword"),
                ("_id", "keyword"),
            ],
            &[],
        );
        for row in 0..rows {
            for cell in [
                format!("city {row}"),
                format!("status {row}"),
                format!("hit-{row}"),
            ] {
                set.push_cell(|text| {
                    text.push_str(&cell);
                    true
                })
                .expect("a cell inside the arena");
            }
        }
        set
    }

    /// Runs one frame of the pane over the document `cached` hands back for `row` of `set`, and
    /// returns what that frame drew.
    fn frame_of(ctx: &egui::Context, set: &Arc<ResultSet>, row: usize) -> Option<Arc<Document>> {
        let mut taken = None;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(400.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let document = cached(ui, set, row);
                if let Some(document) = &document {
                    show(ui, document);
                }
                taken = document;
            },
        );
        output.drop_without_applying_deltas();
        taken
    }

    /// The text `document` draws in a pane of its own, `high` points tall.
    fn drawn(document: &Document, high: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_max(
                    egui::Pos2::ZERO,
                    egui::pos2(400.0, high),
                )),
                ..Default::default()
            },
            |ui| show(ui, document),
        );
        let drawn = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        drawn
    }

    // The pane is the document, not the row: a dotted path has to open its group again, an array
    // cell has to become a table of its items, and a number has to stay a number.
    #[test]
    fn a_hit_row_reads_back_as_its_document() {
        let set = hit(
            &[
                ("created", "keyword"),
                ("customer.city", "keyword"),
                ("customer_id", "integer"),
                ("lines", "keyword"),
                ("status", "keyword"),
                ("total", "double"),
                ("_id", "keyword"),
            ],
            &[
                "2026-01-02T00:00:00Z",
                "Antwerpen",
                "42",
                r#"[{"sku":"BK-001","qty":2},{"sku":"LK-020","qty":1}]"#,
                "paid",
                "9.5",
                "order-7",
            ],
        );
        let document = Document::of(&set, 0).expect("the first hit");
        assert_eq!(document.id(), "order-7");
        let drawn = drawn(&document, 600.0);
        for wanted in [
            "created:",
            "customer {1 fields}",
            "customer_id:",
            "status:",
            "total:",
            "\"paid\"",
        ] {
            assert!(
                drawn.iter().any(|text| text == wanted),
                "`{wanted}`: {drawn:?}"
            );
        }
        assert!(
            drawn.iter().any(|text| text == "qty") && drawn.iter().any(|text| text == "sku"),
            "the subtable names the keys of its items: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|text| text == "lines [2 items]"),
            "the nested array names itself: {drawn:?}"
        );
        assert!(
            drawn.iter().any(|text| text == "\"BK-001\"")
                && drawn.iter().any(|text| text == "\"LK-020\""),
            "the subtable draws its items: {drawn:?}"
        );
        assert!(
            !drawn
                .iter()
                .any(|text| text.contains("BK-001") && text.contains("qty")),
            "the raw JSON stays out of the pane: {drawn:?}"
        );
    }

    // `Copy as JSON` is the way to the whole document: the flat columns have to become the `_source`
    // again, with its nested objects, its numbers bare and its text quoted.
    #[test]
    fn the_document_copies_as_its_source() {
        let set = hit(
            &[
                ("customer.city", "keyword"),
                ("customer.vip", "boolean"),
                ("id", "keyword"),
                ("lines", "keyword"),
                ("total", "double"),
                ("_id", "keyword"),
            ],
            &[
                "Ghent",
                "true",
                "42",
                r#"[{"sku":"BK-001","qty":2}]"#,
                "9.5",
                "order-7",
            ],
        );
        let document = Document::of(&set, 0).expect("the first hit");
        assert_eq!(
            serde_json::from_str::<Value>(&document.json()).expect("JSON"),
            json!({
                "customer": {"city": "Ghent", "vip": true},
                "id": "42",
                "lines": [{"sku": "BK-001", "qty": 2}],
                "total": 9.5,
            }),
            "{}",
            document.json()
        );
    }

    // a hit that carries no value for a field shows no line for it, and a hit whose id is missing
    // still shows its fields: a pane that read the id column as a field would draw `_id` twice.
    #[test]
    fn a_field_the_hit_does_not_carry_shows_nothing() {
        let set = hit(
            &[
                ("city", "keyword"),
                ("status", "keyword"),
                ("_id", "keyword"),
            ],
            &["", "open", "9"],
        );
        let document = Document::of(&set, 0).expect("the first hit");
        assert_eq!(document.json(), r#"{"status":"open"}"#);
        assert_eq!(document.id(), "9");
        let drawn = drawn(&document, 300.0);
        assert!(
            !drawn.iter().any(|text| text == "_id:"),
            "the id titles the pane, it is no field: {drawn:?}"
        );
        assert!(
            !drawn.iter().any(|text| text == "city:"),
            "a NULL field has no line: {drawn:?}"
        );
    }

    // an array of scalars has no keys to make columns of, so it is a list of its items; and a long
    // one is not a wall of rows laid out for a frame that shows a few: the pane draws the cap and
    // names the rest.
    #[test]
    fn an_array_of_scalars_is_a_list_and_a_long_one_stops_at_the_cap() {
        let items: Vec<String> = (0..1_200).map(|index| format!("\"t{index}\"")).collect();
        let set = hit(
            &[("skus", "keyword"), ("tags", "keyword"), ("_id", "keyword")],
            &[
                r#"["BK-001","LK-020"]"#,
                &format!("[{}]", items.join(",")),
                "3",
            ],
        );
        let document = Document::of(&set, 0).expect("the first hit");
        // a window tall enough for every row the pane lays out: egui leaves what does not fit out,
        // so a row past the cap is only provable absent where the whole list fits
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(400.0, 40_000.0))
            .with_accessibility_check(false)
            .build_ui_state(|ui, document| show(ui, document), document);
        harness.run_steps(2);
        harness.get_by_label("skus [2 items]").click();
        harness.run_steps(2);
        harness.get_by_label("tags [1200 items]").click();
        harness.run_steps(3);

        assert!(
            harness.query_by_label("\"BK-001\"").is_some(),
            "the list draws its items"
        );
        assert!(
            harness.query_by_label("\"t999\"").is_some(),
            "the last item within the cap is drawn"
        );
        assert!(
            harness.query_by_label("\"t1000\"").is_none(),
            "and nothing past the cap"
        );
        assert!(
            harness.query_by_label("… 200 more items").is_some(),
            "the rest is named"
        );
    }

    // the pane's cache lives in egui's data, which never gives an entry back: a pane that kept the
    // set it read from keeps a hundred thousand rows after the tab that showed them is closed.
    #[test]
    fn a_closed_tab_frees_its_rows() {
        let ctx = egui::Context::default();
        let set = Arc::new(hits(100_000));
        let kept = Arc::downgrade(&set);
        assert!(frame_of(&ctx, &set, 7).is_some(), "the pane shows the hit");
        drop(set);
        assert!(kept.upgrade().is_none(), "the pane still holds the set");
    }

    // the pane repaints on every frame of its own; the document under it is read once, on the frame
    // that picks the row: a frame that read it again would build another document, so the same one
    // over ten frames is the count the card asks for.
    #[test]
    fn a_hit_shown_over_ten_frames_is_read_once() {
        let ctx = egui::Context::default();
        let set = Arc::new(hits(100_000));
        let first = frame_of(&ctx, &set, 42).expect("the hit");
        for _ in 1..10 {
            let again = frame_of(&ctx, &set, 42).expect("the hit");
            assert!(Arc::ptr_eq(&first, &again), "a frame read the hit again");
        }
    }

    // a search run again answers with another set, and its rows carry the same numbers: a pane that
    // told one set from another by address alone sees the freed set come back as the new one.
    #[test]
    fn another_set_answers_with_another_document() {
        let ctx = egui::Context::default();
        let columns = [("status", "keyword"), ("_id", "keyword")];
        let before = Arc::new(hit(&columns, &["paid", "7"]));
        assert_eq!(frame_of(&ctx, &before, 0).expect("the hit").id(), "7");
        // the freed set's memory is there for the taking by the set of the next search
        drop(before);
        let after = Arc::new(hit(&columns, &["open", "8"]));
        let second = frame_of(&ctx, &after, 0).expect("the hit");
        assert_eq!(second.id(), "8", "the pane reads the set on screen");
    }

    // a set that names no document — an aggregation, a `_cat` answer — is no hit: a pane that drew
    // its columns as fields would title itself with nothing and call a bucket a document.
    #[test]
    fn a_set_that_names_no_id_is_no_document() {
        let set = hit(
            &[("key", "keyword"), ("doc_count", "long")],
            &["paid", "12"],
        );
        assert!(Document::of(&set, 0).is_none());
    }
}
