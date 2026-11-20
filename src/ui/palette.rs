//! Quick search over the objects of the current database: a few letters, then the object.

use std::ops::Range;

use crate::db::catalog::{CatalogObject, DbObject, MatchIn, ObjectKind, SearchHit, quote_ident};
use crate::ui::complete::kind_name;
use crate::ui::explorer::{find_ignore_case, mark_kind};
use crate::ui::icons;
use crate::ui::theme;

/// Objects the palette lists at most.
const LIMIT: usize = 20;

/// Names the palette window, so its state survives across frames.
const WINDOW: &str = "quick-object-search";

/// Width of the palette window.
const WIDTH: f32 = 420.0;

/// What the empty search box says, and the key that shows the found object in the tree.
const HINT: &str = "table, view, procedure… · Alt+Enter shows it in the tree";

/// What a diagnostic row says before its title.
const DIAGNOSTICS: &str = "Diagnostics: ";

/// What the empty search box of the everywhere search says.
const EVERYWHERE_HINT: &str = "text in a name, column or source — Enter searches";

/// Height the list of hits takes before it scrolls.
const HITS_HEIGHT: f32 = 400.0;

/// Hits the everywhere search lists at most.
const HIT_LIMIT: usize = 200;

/// The Ctrl+P palette: a search box, the objects of the catalog matching it, then the diagnostic
/// scripts matching it. Opened as the everywhere search it lists the places a text occurs instead.
pub struct Palette {
    open: bool,
    query: String,
    selected: usize,
    /// The diagnostic rows, `Diagnostics: <title>`.
    diagnostics: Vec<String>,
    /// The everywhere search, while the palette is open as one.
    everywhere: Option<Everywhere>,
}

/// The state of the everywhere search: what it asked for and what has come back.
#[derive(Default)]
struct Everywhere {
    /// Whether every database is searched, not only the current one.
    all_databases: bool,
    /// The term of the search asked for last.
    searched: Option<String>,
    /// The places found so far, database by database.
    hits: Vec<SearchHit>,
    /// Whether hits past [`HIT_LIMIT`] were dropped.
    truncated: bool,
    /// The databases that could not be searched, with the reason.
    failures: Vec<String>,
    /// The database being searched now; `None` when the search is done or cancelled.
    searching: Option<String>,
}

/// What choosing an object in the palette asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum PaletteAction {
    /// Read the first rows of this table or view.
    SelectTop {
        /// Schema the object lives in.
        schema: String,
        /// Object to read from.
        name: String,
    },
    /// Search this text in the names, columns and sources of the current database, or of all.
    Search {
        /// The text to look for.
        term: String,
        /// Whether every database is searched.
        all_databases: bool,
    },
    /// Stop the running search; the databases it has not reached stay unsearched.
    CancelSearch,
    /// Show the source of a hit of the everywhere search, at the first place the term occurs.
    OpenHit {
        /// Database the object lives in.
        database: String,
        /// Schema the object lives in.
        schema: String,
        /// Object to show the source of.
        name: String,
        /// The text the search looked for.
        term: String,
    },
    /// Show the source of this object.
    Definition {
        /// Schema the object lives in.
        schema: String,
        /// Object to show the source of.
        name: String,
    },
    /// `[schema].[object]`, for the editor at the cursor.
    InsertName(String),
    /// Open and run the diagnostic script with this title.
    Diagnostic(String),
    /// Show this object in the object tree: its branches open, its row scrolled into view and lit.
    Reveal {
        /// Schema the object lives in.
        schema: String,
        /// Object to show.
        name: String,
        /// Which kind it is: the tree only lists a kind whose chip is lit.
        kind: ObjectKind,
    },
}

/// One row of the palette: a catalog object or a diagnostic row, `Diagnostics: <title>`.
#[derive(Clone, Copy)]
enum Row<'a> {
    Object(&'a CatalogObject),
    Diagnostic(&'a str),
}

impl Palette {
    /// A closed palette with an empty query.
    pub fn new() -> Self {
        Self {
            open: false,
            query: String::new(),
            selected: 0,
            diagnostics: Vec::new(),
            everywhere: None,
        }
    }

    /// The titles of the diagnostic scripts the palette lists as `Diagnostics: <title>`, after the
    /// objects.
    pub fn set_diagnostics(&mut self, titles: Vec<String>) {
        self.diagnostics = titles
            .into_iter()
            .map(|title| format!("{DIAGNOSTICS}{title}"))
            .collect();
    }

    /// Shows the palette on the next frame, as a fresh search.
    pub fn open(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.everywhere = None;
        self.open = true;
    }

    /// Shows the palette on the next frame as the everywhere search, with no results.
    pub fn open_everywhere(&mut self) {
        self.open();
        self.everywhere = Some(Everywhere::default());
    }

    /// A search of `first` starts: the results of the last one go.
    pub fn search_started(&mut self, first: String) {
        if let Some(search) = self.everywhere.as_mut() {
            search.searched = Some(self.query.trim().to_owned());
            search.hits.clear();
            search.truncated = false;
            search.failures.clear();
            search.searching = Some(first);
            self.selected = 0;
        }
    }

    /// One database answered: its `hits`, or why it could not be searched, and the database being
    /// searched next, if any.
    pub fn search_answered(
        &mut self,
        hits: Vec<SearchHit>,
        failure: Option<String>,
        next: Option<String>,
    ) {
        if let Some(search) = self.everywhere.as_mut() {
            search.hits.extend(hits);
            if search.hits.len() > HIT_LIMIT {
                search.hits.truncate(HIT_LIMIT);
                search.truncated = true;
            }
            search.failures.extend(failure);
            search.searching = next;
        }
    }

    /// The running search was cancelled: nothing is being searched any more.
    pub fn search_stopped(&mut self) {
        if let Some(search) = self.everywhere.as_mut() {
            search.searching = None;
        }
    }

    /// Draws the centered palette while it is open: the search box, focused, and up to [`LIMIT`]
    /// matching objects with their kind and schema. Up and Down move the selection, Enter chooses
    /// it (a table or view is read, a procedure or function shows its source), Shift+Enter asks for
    /// the source of any object, Ctrl+Enter hands over `[schema].[name]`, Alt+Enter shows the object
    /// in the object tree, Esc closes the palette.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        catalog: &[CatalogObject],
    ) -> Option<PaletteAction> {
        if !self.open {
            return None;
        }
        let was_searching = self
            .everywhere
            .as_ref()
            .is_some_and(|search| search.searching.is_some());
        let mut chosen = egui::Window::new(WINDOW)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .title_bar(false)
            .movable(false)
            .resizable(false)
            .default_width(WIDTH)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                if self.everywhere.is_some() {
                    self.draw_everywhere(ui)
                } else {
                    self.draw(ui, catalog)
                }
            })
            .and_then(|response| response.inner.flatten());
        if chosen.is_none() && !self.open && was_searching {
            chosen = Some(PaletteAction::CancelSearch);
        }
        if chosen.as_ref().is_some_and(keeps_palette) {
            return chosen;
        }
        if chosen.is_some() {
            self.open = false;
        }
        chosen
    }

    /// The window's content as the everywhere search: the box, the scope, the progress and one row
    /// per place found, `database.schema.object` with its kind and where the text occurs. Enter
    /// searches a new text, and opens the selected hit when the text is the one searched.
    fn draw_everywhere(&mut self, ui: &mut egui::Ui) -> Option<PaletteAction> {
        let hits = self
            .everywhere
            .as_ref()
            .map_or(0, |search| search.hits.len());
        self.selected = self.selected.min(hits.saturating_sub(1));
        let pressed = self.keys(ui, hits);

        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text(EVERYWHERE_HINT)
                .desired_width(f32::INFINITY),
        )
        .request_focus();
        let search = self.everywhere.as_mut()?;
        ui.horizontal(|ui| {
            ui.checkbox(&mut search.all_databases, "All databases");
        });
        let mut chosen = None;
        if let Some(database) = search.searching.as_deref() {
            ui.horizontal(|ui| {
                ui.label(format!("Searching {database}…"));
                if ui.button("Cancel").clicked() {
                    chosen = Some(PaletteAction::CancelSearch);
                }
            });
        }
        if search.truncated {
            ui.label(format!(
                "Showing the first {HIT_LIMIT} hits — narrow the text."
            ));
        }
        for failure in &search.failures {
            ui.colored_label(ui.visuals().error_fg_color, failure);
        }
        ui.separator();

        let mut clicked = None;
        egui::ScrollArea::vertical()
            .max_height(HITS_HEIGHT)
            .show(ui, |ui| {
                for (index, hit) in search.hits.iter().enumerate() {
                    if ui
                        .selectable_label(index == self.selected, hit_label(ui, hit))
                        .clicked()
                    {
                        clicked = Some(index);
                    }
                }
            });
        let term = self.query.trim();
        let searched = search.searched.as_deref();
        let open_hit = |index: usize| {
            search.hits.get(index).map(|hit| PaletteAction::OpenHit {
                database: hit.database.clone(),
                schema: hit.schema.clone(),
                name: hit.object.clone(),
                term: searched.unwrap_or_default().to_owned(),
            })
        };
        if let Some(index) = clicked {
            chosen = open_hit(index);
        } else if pressed.is_some() && !term.is_empty() && searched != Some(term) {
            chosen = Some(PaletteAction::Search {
                term: term.to_owned(),
                all_databases: search.all_databases,
            });
        } else if pressed.is_some() {
            chosen = open_hit(self.selected);
        }
        chosen
    }

    /// The window's content: the keys of this frame, then the search box and the rows matching
    /// the query.
    fn draw(&mut self, ui: &mut egui::Ui, catalog: &[CatalogObject]) -> Option<PaletteAction> {
        // taken out for the frame, so its rows can borrow it while the keys and the box change self.
        let diagnostics = std::mem::take(&mut self.diagnostics);
        let results: Vec<Row<'_>> = rank(&self.query, catalog, LIMIT)
            .into_iter()
            .map(Row::Object)
            .chain(
                matching_diagnostics(&self.query, &diagnostics)
                    .into_iter()
                    .map(Row::Diagnostic),
            )
            .collect();
        self.selected = self.selected.min(results.len().saturating_sub(1));
        let pressed = self.keys(ui, results.len());

        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text(HINT)
                .desired_width(f32::INFINITY),
        )
        .request_focus();
        ui.separator();

        let mut chosen: Option<(egui::Modifiers, Row<'_>)> = None;
        for (index, row) in results.iter().copied().enumerate() {
            if ui
                .selectable_label(index == self.selected, row_label(ui, row))
                .clicked()
            {
                chosen = Some((egui::Modifiers::NONE, row));
            }
        }
        if let Some(modifiers) = pressed {
            chosen = results
                .get(self.selected)
                .copied()
                .map(|row| (modifiers, row));
        }
        let chosen = chosen.map(|(modifiers, row)| match row {
            Row::Object(object) => action(modifiers, object),
            Row::Diagnostic(label) => {
                PaletteAction::Diagnostic(label[DIAGNOSTICS.len()..].to_owned())
            }
        });
        self.diagnostics = diagnostics;
        chosen
    }

    /// The keys answered this frame: the modifiers Enter came with, when it was pressed. Up and
    /// Down move the selection and Esc closes the palette, so they answer nothing. The keys go
    /// before the search box is drawn, so they never reach it.
    fn keys(&mut self, ui: &mut egui::Ui, choices: usize) -> Option<egui::Modifiers> {
        let last = choices.saturating_sub(1);
        let mut pressed = None;
        ui.input_mut(|input| {
            // most specific first: `consume_key` ignores an Alt and a Shift it was not told about.
            for modifiers in [
                egui::Modifiers::CTRL,
                egui::Modifiers::SHIFT,
                egui::Modifiers::ALT,
                egui::Modifiers::NONE,
            ] {
                if input.consume_key(modifiers, egui::Key::Enter) {
                    pressed = Some(modifiers);
                    break;
                }
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                self.open = false;
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                self.selected = (self.selected + 1).min(last);
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                self.selected = self.selected.saturating_sub(1);
            }
        });
        pressed
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new()
    }
}

/// One object a search ranks: the name it is matched on, and the schema a `schema.name` query
/// matches against.
pub trait Searched {
    /// The object's own name.
    fn name(&self) -> &str;
    /// The schema the object lives in.
    fn schema(&self) -> &str;
}

impl Searched for CatalogObject {
    fn name(&self) -> &str {
        &self.name
    }

    fn schema(&self) -> &str {
        &self.schema
    }
}

impl Searched for DbObject {
    fn name(&self) -> &str {
        &self.name
    }

    fn schema(&self) -> &str {
        &self.schema
    }
}

/// Objects matching `query` best first: exact name, prefix, word-start ("ord li" → order_lines),
/// substring; a query holding a `.` matches `schema.name`. Ties by shorter name, then schema, then
/// name. At most `limit`.
pub fn rank<'a, T: Searched>(query: &str, objects: &'a [T], limit: usize) -> Vec<&'a T> {
    let query = query.trim();
    let words: Vec<&str> = query.split_whitespace().collect();
    let qualified = Qualified::new(query);
    let mut found: Vec<(Match, &T)> = objects
        .iter()
        .filter_map(|object| {
            classify(object.name(), query, &words)
                .or_else(|| {
                    let qualified = qualified.as_ref()?;
                    starts_with(object.schema(), qualified.schema)
                        .then(|| classify(object.name(), qualified.name, &qualified.words))
                        .flatten()
                })
                .map(|matched| (matched, object))
        })
        .collect();
    found.sort_by(|(left, object), (right, other)| {
        left.cmp(right)
            .then(object.name().len().cmp(&other.name().len()))
            .then(object.schema().cmp(other.schema()))
            .then(object.name().cmp(other.name()))
    });
    found.truncate(limit);
    found.into_iter().map(|(_, object)| object).collect()
}

/// Where `query` hits the object `name` of `schema`, as byte offsets in `name`: in the name itself,
/// or, for a `schema.name` query, in the part of the name after its `.`; `None` when it misses.
pub fn matched_span(query: &str, schema: &str, name: &str) -> Option<Range<usize>> {
    let query = query.trim();
    find_ignore_case(name, query).or_else(|| {
        let qualified = Qualified::new(query)?;
        starts_with(schema, qualified.schema).then(|| find_ignore_case(name, qualified.name))?
    })
}

/// A query holding a `.`: the schema its objects live in, and the name searched there.
struct Qualified<'a> {
    /// What the schema has to start with.
    schema: &'a str,
    /// What the name is matched on.
    name: &'a str,
    /// The words of `name`.
    words: Vec<&'a str>,
}

impl<'a> Qualified<'a> {
    /// The query split at its last `.`; `None` when it holds none.
    fn new(query: &'a str) -> Option<Self> {
        let (schema, name) = query.rsplit_once('.')?;
        let name = name.trim();
        Some(Self {
            schema: schema.trim(),
            words: name.split_whitespace().collect(),
            name,
        })
    }
}

/// Whether the palette stays open after `action`: asking for a search, or cancelling it, leaves the
/// results on screen.
fn keeps_palette(action: &PaletteAction) -> bool {
    matches!(
        action,
        PaletteAction::Search { .. } | PaletteAction::CancelSearch
    )
}

/// The text of a hit row: the glyph of its kind in the colour the tree draws it in,
/// `database.schema.object`, then where the text occurs.
fn hit_label(ui: &egui::Ui, hit: &SearchHit) -> egui::WidgetText {
    let place = match hit.matched {
        MatchIn::Name => "name".to_owned(),
        MatchIn::Column => format!("column {}", hit.column),
        MatchIn::Source => "source".to_owned(),
    };
    let kind = kind_name(hit.kind);
    marked(
        ui,
        hit.kind,
        &format!(
            "{}.{}.{}  ·  {kind}  ·  {place}",
            hit.database, hit.schema, hit.object
        ),
    )
}

/// How well a name matches, worst last: the order of the variants is the order of the tiers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    /// The whole name.
    Exact,
    /// The name starts with the query.
    Prefix,
    /// Every query word starts a part of the name, in order.
    WordStart,
    /// The query appears somewhere in the name.
    Substring,
}

/// The tier at which `name` matches `query` and its `words`, or `None` when it does not match.
fn classify(name: &str, query: &str, words: &[&str]) -> Option<Match> {
    if same(name, query) {
        Some(Match::Exact)
    } else if starts_with(name, query) {
        Some(Match::Prefix)
    } else if word_start(name, words) {
        Some(Match::WordStart)
    } else if contains(name, query) {
        Some(Match::Substring)
    } else {
        None
    }
}

/// The diagnostic rows, `Diagnostics: <title>`, matching `query`, in the order they came.
fn matching_diagnostics<'a>(query: &str, labels: &'a [String]) -> Vec<&'a str> {
    let query = query.trim();
    let words: Vec<&str> = query.split_whitespace().collect();
    labels
        .iter()
        .map(String::as_str)
        .filter(|label| classify(label, query, &words).is_some())
        .collect()
}

/// Every query word starts a part of `name`, in the order the words come.
fn word_start(name: &str, words: &[&str]) -> bool {
    let mut parts = parts(name);
    words
        .iter()
        .all(|word| parts.any(|part| starts_with(part, word)))
}

/// The parts of `name`: cut at `_` and where a camel-case word starts.
fn parts(name: &str) -> impl Iterator<Item = &str> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut previous: Option<char> = None;
    let mut chars = name.char_indices().peekable();
    while let Some((index, letter)) = chars.next() {
        let camel = letter.is_uppercase()
            && previous.is_some_and(|before| {
                !before.is_uppercase() || chars.peek().is_some_and(|(_, next)| next.is_lowercase())
            });
        if letter == '_' {
            if index > start {
                found.push(&name[start..index]);
            }
            start = index + letter.len_utf8();
        } else if camel {
            if index > start {
                found.push(&name[start..index]);
            }
            start = index;
        }
        previous = Some(letter);
    }
    if start < name.len() {
        found.push(&name[start..]);
    }
    found.into_iter()
}

/// `text` and `other` hold the same letters, ignoring case.
fn same(text: &str, other: &str) -> bool {
    lower(text).eq(lower(other))
}

/// `text` starts with `prefix`, ignoring case.
fn starts_with(text: &str, prefix: &str) -> bool {
    let mut text = lower(text);
    lower(prefix).all(|letter| text.next() == Some(letter))
}

/// `text` holds `needle` somewhere, ignoring case.
fn contains(text: &str, needle: &str) -> bool {
    text.char_indices()
        .any(|(index, _)| starts_with(&text[index..], needle))
}

/// The letters of `text`, lowercased: one `char` can lowercase to more than one.
fn lower(text: &str) -> impl Iterator<Item = char> {
    text.chars().flat_map(char::to_lowercase)
}

/// The text of a result row: the glyph of the object's kind in the colour the tree draws it in,
/// then `schema.name`; a diagnostic is `Diagnostics: <title>`.
fn row_label(ui: &egui::Ui, row: Row<'_>) -> egui::WidgetText {
    match row {
        Row::Object(object) => marked(
            ui,
            object.kind,
            &format!("{}.{}", object.schema, object.name),
        ),
        Row::Diagnostic(label) => format!("{} {label}", icons::HARD_DRIVES).into(),
    }
}

/// A row that names an object: the glyph of its kind in the colour the tree gives that kind, then
/// `text` in the colour of ordinary text — one job, so the row reads as one line.
fn marked(ui: &egui::Ui, kind: ObjectKind, text: &str) -> egui::WidgetText {
    let (glyph, tone) = mark_kind(kind);
    let body = egui::TextStyle::Body.resolve(ui.style());
    let format = |color| egui::TextFormat {
        font_id: body.clone(),
        color,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(glyph, 0.0, format(theme::tone_color(tone)));
    job.append(" ", 0.0, format(ui.visuals().text_color()));
    job.append(text, 0.0, format(ui.visuals().text_color()));
    job.into()
}

/// What choosing `object` with `modifiers` asks the app to do.
fn action(modifiers: egui::Modifiers, object: &CatalogObject) -> PaletteAction {
    if modifiers.ctrl {
        return PaletteAction::InsertName(format!(
            "{}.{}",
            quote_ident(&object.schema),
            quote_ident(&object.name)
        ));
    }
    if modifiers.alt {
        return PaletteAction::Reveal {
            schema: object.schema.clone(),
            name: object.name.clone(),
            kind: object.kind,
        };
    }
    let readable = matches!(object.kind, ObjectKind::Table | ObjectKind::View);
    if modifiers.shift || !readable {
        return PaletteAction::Definition {
            schema: object.schema.clone(),
            name: object.name.clone(),
        };
    }
    PaletteAction::SelectTop {
        schema: object.schema.clone(),
        name: object.name.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the tiers are the point of the palette: an exact hit has to beat the longer name starting with it.
    #[test]
    fn an_exact_name_beats_a_name_starting_with_it() {
        let catalog = [
            object("dbo", "orders_archive", ObjectKind::Table),
            object("dbo", "orders", ObjectKind::Table),
        ];
        assert_eq!(
            names(&rank("orders", &catalog, 20)),
            ["orders", "orders_archive"]
        );
    }

    // a name starting with the query outranks one where the query only starts a word of it.
    #[test]
    fn a_prefix_beats_a_word_start() {
        let catalog = [
            object("dbo", "order_lines", ObjectKind::Table),
            object("dbo", "line_item", ObjectKind::Table),
        ];
        assert_eq!(
            names(&rank("li", &catalog, 20)),
            ["line_item", "order_lines"]
        );
    }

    // "ord li" has to find both order_lines and OrderLines: matching only whole names, or only
    // `_`-separated ones, misses one of them.
    #[test]
    fn words_match_the_parts_of_a_name() {
        let catalog = [
            object("dbo", "lines", ObjectKind::Table),
            object("dbo", "OrderLines", ObjectKind::Table),
            object("dbo", "order_lines", ObjectKind::Table),
        ];
        assert_eq!(
            names(&rank("ord li", &catalog, 20)),
            ["OrderLines", "order_lines"]
        );
    }

    // the words match in order: letting every word match any part finds order_lines for "li ord".
    #[test]
    fn the_words_have_to_match_in_order() {
        let catalog = [object("dbo", "order_lines", ObjectKind::Table)];
        assert!(rank("li ord", &catalog, 20).is_empty());
    }

    // a name merely holding the query still counts, but comes last: without that tier the user
    // typing the middle of a name sees nothing.
    #[test]
    fn a_substring_still_matches_and_comes_last() {
        let catalog = [
            object("dbo", "order_lines", ObjectKind::Table),
            object("dbo", "dermis", ObjectKind::Table),
        ];
        assert_eq!(names(&rank("der", &catalog, 20)), ["dermis", "order_lines"]);
    }

    // one tier, two names: the shorter one first, and the schema decides between equal lengths, or
    // the order of two databases decides what the user sees.
    #[test]
    fn ties_go_to_the_shorter_name_then_the_schema() {
        let catalog = [
            object("sales", "orders", ObjectKind::Table),
            object("dbo", "orders", ObjectKind::Table),
            object("dbo", "orders_x", ObjectKind::Table),
        ];
        assert_eq!(
            names(&rank("ord", &catalog, 20)),
            ["orders", "orders", "orders_x"]
        );
    }

    // one tier, two names of equal length in one schema: without a tiebreak on the name, the order
    // the server listed the objects decides which of two tables the user lands on.
    #[test]
    fn equal_names_rank_by_name() {
        let catalog = [
            object("dbo", "GBVPAA52", ObjectKind::Table),
            object("dbo", "GBVPAA51", ObjectKind::Table),
        ];
        assert_eq!(names(&rank("paa5", &catalog, 20)), ["GBVPAA51", "GBVPAA52"]);
    }

    // a query holding a `.` names `schema.name`: typing the schema of a table the bare name would
    // miss has to find it, and one naming another schema has to hit nothing.
    #[test]
    fn a_dotted_query_names_the_schema_and_the_name() {
        let catalog = [
            object("dbo", "GBVPAA51", ObjectKind::Table),
            object("pay", "GBVPAA52", ObjectKind::Table),
        ];
        assert_eq!(names(&rank("pay.paa", &catalog, 20)), ["GBVPAA52"]);
        assert!(rank("sales.paa", &catalog, 20).is_empty());
    }

    // mid-typing a qualified name the query is only half there: `dbo.` names a schema and no name
    // yet, so it hits every object of that schema and marks no letters; `.paa` names only the name.
    // A span taken from the schema side, or a half query hitting nothing, fails here.
    #[test]
    fn a_half_typed_qualified_name_hits_the_schema_or_the_name() {
        let catalog = [
            object("dbo", "GBVPAA51", ObjectKind::Table),
            object("pay", "GBVPAA52", ObjectKind::Table),
        ];
        assert_eq!(names(&rank("dbo.", &catalog, 20)), ["GBVPAA51"]);
        assert_eq!(
            matched_span("dbo.", "dbo", "GBVPAA51"),
            None,
            "no letter of the name was typed, so nothing is marked"
        );
        assert_eq!(
            names(&rank(".paa", &catalog, 20)),
            ["GBVPAA51", "GBVPAA52"],
            "a query starting in `.` names the name in every schema"
        );
        assert_eq!(matched_span(".paa", "pay", "GBVPAA52"), Some(3..6));
    }

    // the span a query marks is in the name, not in the schema: taken from the wrong side of the `.`,
    // the row lights the wrong letters or none of them.
    #[test]
    fn a_query_marks_the_letters_of_the_name_it_hits() {
        assert_eq!(matched_span("paa", "dbo", "GBVPAA51"), Some(3..6));
        assert_eq!(matched_span("pay.paa", "pay", "GBVPAA51"), Some(3..6));
        assert_eq!(matched_span("dbo.paa", "pay", "GBVPAA51"), None);
    }

    // a common letter in a large database has to cost twenty rows, not thousands.
    #[test]
    fn rank_stops_at_the_limit() {
        let catalog: Vec<CatalogObject> = (0..50)
            .map(|index| object("dbo", &format!("orders{index}"), ObjectKind::Table))
            .collect();
        assert_eq!(rank("orders", &catalog, 20).len(), 20);
    }

    // the box has to hold the focus from the first frame: without it the letters typed before the
    // first click are lost and the list stays unfiltered.
    #[test]
    fn typing_after_opening_filters_the_list() {
        let action = choose(
            &catalog(),
            "vw",
            &[key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(
            action,
            Some(PaletteAction::SelectTop {
                schema: "dbo".to_owned(),
                name: "vw_orders".to_owned(),
            })
        );
    }

    // Up and Down move the selection; without them Enter always picks the first row, which is how
    // the user reads the wrong table.
    #[test]
    fn up_and_down_move_the_selection() {
        let events = [
            key(egui::Key::ArrowDown, egui::Modifiers::NONE),
            key(egui::Key::ArrowUp, egui::Modifiers::NONE),
            key(egui::Key::ArrowDown, egui::Modifiers::NONE),
            key(egui::Key::Enter, egui::Modifiers::NONE),
        ];
        assert_eq!(
            choose(&catalog(), "orders", &events),
            Some(PaletteAction::SelectTop {
                schema: "sales".to_owned(),
                name: "orders".to_owned(),
            })
        );
    }

    // Enter reads a table or a view; a procedure has no rows to read, so Enter shows its source
    // instead of answering nothing.
    #[test]
    fn enter_reads_a_table_and_shows_the_source_of_a_procedure() {
        assert_eq!(
            choose(
                &catalog(),
                "",
                &[key(egui::Key::Enter, egui::Modifiers::NONE)]
            ),
            Some(PaletteAction::SelectTop {
                schema: "dbo".to_owned(),
                name: "orders".to_owned(),
            })
        );
        assert_eq!(
            choose(
                &catalog(),
                "usp",
                &[key(egui::Key::Enter, egui::Modifiers::NONE)]
            ),
            Some(PaletteAction::Definition {
                schema: "dbo".to_owned(),
                name: "usp_orders".to_owned(),
            })
        );
    }

    // Shift+Enter asks for the source of any object, a table included: swapped with plain Enter the
    // user reads a table when they wanted its definition.
    #[test]
    fn shift_enter_asks_for_the_definition() {
        assert_eq!(
            choose(
                &catalog(),
                "",
                &[key(egui::Key::Enter, egui::Modifiers::SHIFT)],
            ),
            Some(PaletteAction::Definition {
                schema: "dbo".to_owned(),
                name: "orders".to_owned(),
            })
        );
    }

    // Ctrl+Enter hands over the quoted name: unquoted, a name holding a space or a `]` breaks the
    // script it is inserted into.
    #[test]
    fn ctrl_enter_inserts_the_quoted_name() {
        assert_eq!(
            choose(
                &catalog(),
                "lines",
                &[key(egui::Key::Enter, egui::Modifiers::CTRL)],
            ),
            Some(PaletteAction::InsertName(
                "[sales].[order lines]".to_owned()
            ))
        );
        assert_eq!(
            choose(
                &[object("dbo", "we]ird", ObjectKind::Table)],
                "we",
                &[key(egui::Key::Enter, egui::Modifiers::CTRL)],
            ),
            Some(PaletteAction::InsertName("[dbo].[we]]ird]".to_owned()))
        );
    }

    // Esc closes the palette: an answer of `None` alone leaves the window over the editor, where it
    // swallows every key.
    #[test]
    fn esc_closes_the_palette() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        frame(&ctx, &mut palette, &catalog, &[]);
        let (answer, _) = frame(
            &ctx,
            &mut palette,
            &catalog,
            &[key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert_eq!(answer, None);
        assert!(drawn(&frame(&ctx, &mut palette, &catalog, &[]).1).is_empty());
    }

    // choosing answers once and closes: a palette that stays open answers the same Enter again.
    #[test]
    fn choosing_closes_the_palette() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        frame(&ctx, &mut palette, &catalog, &[]);
        frame(
            &ctx,
            &mut palette,
            &catalog,
            &[key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert!(drawn(&frame(&ctx, &mut palette, &catalog, &[]).1).is_empty());
    }

    // a row says which kind of object it is and which schema it belongs to: two schemas name a
    // table alike, and without the icon a view reads as a table.
    #[test]
    fn a_row_shows_its_kind_and_its_qualified_name() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        let text = drawn(&shown(&ctx, &mut palette, &catalog));
        assert!(
            text.iter()
                .any(|row| row == &format!("{} dbo.orders", icons::TABLE)),
            "{text:?}"
        );
        assert!(
            text.iter()
                .any(|row| row == &format!("{} dbo.usp_orders", icons::TERMINAL)),
            "{text:?}"
        );
    }

    // the tree and the search name a kind alike: a view listed with a list glyph in the palette and
    // an eye in the tree reads as two kinds of object, and one of them is not what the user opens.
    #[test]
    fn a_row_draws_the_glyph_and_the_colour_the_tree_gives_its_kind() {
        let ctx = egui::Context::default();
        let catalog = [
            object("dbo", "orders", ObjectKind::Table),
            object("dbo", "vw_orders", ObjectKind::View),
            object("dbo", "usp_orders", ObjectKind::Procedure),
            object("dbo", "total", ObjectKind::Function),
        ];
        let mut palette = Palette::new();
        palette.open();
        let painted = painted(&shown(&ctx, &mut palette, &catalog));

        for (name, kind) in [
            ("dbo.orders", ObjectKind::Table),
            ("dbo.vw_orders", ObjectKind::View),
            ("dbo.usp_orders", ObjectKind::Procedure),
            ("dbo.total", ObjectKind::Function),
        ] {
            let (glyph, tone) = mark_kind(kind);
            let row = painted
                .iter()
                .find(|(text, _)| text == &format!("{glyph} {name}"))
                .unwrap_or_else(|| panic!("a {name} row with the tree's glyph: {painted:?}"));
            assert_eq!(
                row.1,
                theme::tone_color(tone),
                "the {name} row carries the tree's colour for {kind:?}"
            );
        }
    }

    // Alt+Enter asks for the tree: without it the palette only ever reads the object, and the user
    // never sees the schema it lives in or what sits beside it.
    #[test]
    fn alt_enter_asks_to_show_the_object_in_the_tree() {
        assert_eq!(
            choose(
                &catalog(),
                "vw",
                &[key(egui::Key::Enter, egui::Modifiers::ALT)],
            ),
            Some(PaletteAction::Reveal {
                schema: "dbo".to_owned(),
                name: "vw_orders".to_owned(),
                kind: ObjectKind::View,
            })
        );

        // and the palette is gone: one left open over the editor answers the same keys again
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        frame(&ctx, &mut palette, &catalog, &[]);
        frame(
            &ctx,
            &mut palette,
            &catalog,
            &[egui::Event::Text("vw".to_owned())],
        );
        frame(
            &ctx,
            &mut palette,
            &catalog,
            &[key(egui::Key::Enter, egui::Modifiers::ALT)],
        );
        assert!(drawn(&frame(&ctx, &mut palette, &catalog, &[]).1).is_empty());
    }

    // the box names the key: an Alt+Enter nobody has heard of is a key nobody tries.
    #[test]
    fn the_hint_line_names_alt_enter() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        assert!(
            drawn(&shown(&ctx, &mut palette, &catalog))
                .iter()
                .any(|row| row.contains("Alt+Enter")),
            "the empty box says what Alt+Enter does"
        );
    }

    // Enter on a new text searches it and keeps the palette open for the streaming hits; Enter on the
    // text already searched opens the selected hit, and each hit names database.schema.object and its
    // kind. Swapped, Enter would re-run the search forever or open nothing.
    #[test]
    fn everywhere_enter_searches_then_opens_the_hit_with_its_place_shown() {
        let ctx = egui::Context::default();
        let mut palette = Palette::new();
        palette.open_everywhere();
        let enter = [key(egui::Key::Enter, egui::Modifiers::NONE)];
        frame(&ctx, &mut palette, &[], &[]);
        frame(
            &ctx,
            &mut palette,
            &[],
            &[egui::Event::Text("needle".to_owned())],
        );

        let (answer, _) = frame(&ctx, &mut palette, &[], &enter);
        assert_eq!(
            answer,
            Some(PaletteAction::Search {
                term: "needle".to_owned(),
                all_databases: false,
            })
        );

        palette.search_started("shop".to_owned());
        palette.search_answered(
            vec![SearchHit {
                database: "shop".to_owned(),
                schema: "dbo".to_owned(),
                object: "usp_total".to_owned(),
                kind: ObjectKind::Procedure,
                matched: MatchIn::Source,
                column: String::new(),
            }],
            None,
            None,
        );
        let text = drawn(&shown(&ctx, &mut palette, &[]));
        assert!(
            text.iter().any(|row| row
                == &format!(
                    "{} shop.dbo.usp_total  ·  procedure  ·  source",
                    icons::TERMINAL
                )),
            "{text:?}"
        );
        let (answer, _) = frame(&ctx, &mut palette, &[], &enter);
        assert_eq!(
            answer,
            Some(PaletteAction::OpenHit {
                database: "shop".to_owned(),
                schema: "dbo".to_owned(),
                name: "usp_total".to_owned(),
                term: "needle".to_owned(),
            })
        );
    }

    // Esc while a search runs must say so, or the databases not reached yet are still scanned; Enter
    // with no text or no hits asks for nothing; and a search keeps the palette open so streaming hits
    // have somewhere to appear.
    #[test]
    fn everywhere_esc_cancels_a_running_search_and_enter_without_input_does_nothing() {
        let ctx = egui::Context::default();
        let mut palette = Palette::new();
        palette.open_everywhere();
        frame(&ctx, &mut palette, &[], &[]);
        let enter = [key(egui::Key::Enter, egui::Modifiers::NONE)];
        assert_eq!(frame(&ctx, &mut palette, &[], &enter).0, None);

        frame(
            &ctx,
            &mut palette,
            &[],
            &[egui::Event::Text("x".to_owned())],
        );
        let (answer, _) = frame(&ctx, &mut palette, &[], &enter);
        assert!(matches!(answer, Some(PaletteAction::Search { .. })));
        palette.search_started("shop".to_owned());
        assert!(
            drawn(&frame(&ctx, &mut palette, &[], &[]).1)
                .iter()
                .any(|row| row == "Searching shop…"),
            "a search leaves the palette open"
        );
        assert_eq!(
            frame(&ctx, &mut palette, &[], &enter).0,
            None,
            "no hits to open"
        );

        let esc = [key(egui::Key::Escape, egui::Modifiers::NONE)];
        assert_eq!(
            frame(&ctx, &mut palette, &[], &esc).0,
            Some(PaletteAction::CancelSearch)
        );
    }

    // The scope box decides what the search covers, a click on a hit opens it like Enter, the column
    // of a column hit is named, and only the first HIT_LIMIT hits are kept, said so.
    #[test]
    fn everywhere_scope_click_labels_and_the_hit_cap() {
        let hit = |object: &str, matched: MatchIn, column: &str| SearchHit {
            database: "shop".to_owned(),
            schema: "dbo".to_owned(),
            object: object.to_owned(),
            kind: ObjectKind::Table,
            matched,
            column: column.to_owned(),
        };
        let ctx = egui::Context::default();
        let mut palette = Palette::new();
        palette.open_everywhere();
        frame(&ctx, &mut palette, &[], &[]);
        frame(
            &ctx,
            &mut palette,
            &[],
            &[egui::Event::Text("x".to_owned())],
        );
        if let Some(search) = palette.everywhere.as_mut() {
            search.all_databases = true;
        }
        let enter = [key(egui::Key::Enter, egui::Modifiers::NONE)];
        assert_eq!(
            frame(&ctx, &mut palette, &[], &enter).0,
            Some(PaletteAction::Search {
                term: "x".to_owned(),
                all_databases: true,
            })
        );

        palette.search_started("shop".to_owned());
        palette.search_answered(
            vec![
                hit("orders", MatchIn::Column, "total"),
                hit("x_log", MatchIn::Name, ""),
            ],
            None,
            None,
        );
        let output = shown(&ctx, &mut palette, &[]);
        let text = drawn(&output);
        let column = format!(
            "{} shop.dbo.orders  ·  table  ·  column total",
            icons::TABLE
        );
        assert!(text.contains(&column), "{text:?}");
        assert!(
            text.contains(&format!(
                "{} shop.dbo.x_log  ·  table  ·  name",
                icons::TABLE
            )),
            "{text:?}"
        );
        let center = row_center(&output, &column);
        let click = |pressed| egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(
            frame(&ctx, &mut palette, &[], &[click(true), click(false)]).0,
            Some(PaletteAction::OpenHit {
                database: "shop".to_owned(),
                schema: "dbo".to_owned(),
                name: "orders".to_owned(),
                term: "x".to_owned(),
            })
        );

        palette.open_everywhere();
        palette.search_started("shop".to_owned());
        palette.search_answered(
            (0..HIT_LIMIT + 5)
                .map(|n| hit(&format!("t{n}"), MatchIn::Name, ""))
                .collect(),
            None,
            None,
        );
        let text = drawn(&shown(&ctx, &mut palette, &[]));
        assert_eq!(
            palette.everywhere.as_ref().map(|s| s.hits.len()),
            Some(HIT_LIMIT)
        );
        assert!(
            text.iter().any(|row| row.starts_with("Showing the first")),
            "{text:?}"
        );
    }

    // the palette sits where the user looks: a window left where egui puts it lands in a corner of
    // the screen, over the panel the user was reading.
    #[test]
    fn the_palette_is_drawn_in_the_middle_of_the_screen() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        let window = window_rect(&shown(&ctx, &mut palette, &catalog));
        assert!((window.center().x - 600.0).abs() < 2.0, "{window}");
        assert!((window.center().y - 400.0).abs() < 2.0, "{window}");
    }

    // a row answers a click like Enter: keyboard-only results leave a mouse user unable to choose.
    #[test]
    fn clicking_a_row_chooses_it() {
        let ctx = egui::Context::default();
        let catalog = catalog();
        let mut palette = Palette::new();
        palette.open();
        let center = row_center(
            &shown(&ctx, &mut palette, &catalog),
            &format!("{} dbo.vw_orders", icons::EYE),
        );
        let (answer, _) = frame(
            &ctx,
            &mut palette,
            &catalog,
            &[
                egui::Event::PointerButton {
                    pos: center,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: center,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            answer,
            Some(PaletteAction::SelectTop {
                schema: "dbo".to_owned(),
                name: "vw_orders".to_owned(),
            })
        );
    }

    /// The objects the palette tests pick from.
    fn catalog() -> Vec<CatalogObject> {
        vec![
            object("dbo", "orders", ObjectKind::Table),
            object("sales", "orders", ObjectKind::Table),
            object("sales", "order lines", ObjectKind::Table),
            object("dbo", "orders_archive", ObjectKind::Table),
            object("dbo", "vw_orders", ObjectKind::View),
            object("dbo", "usp_orders", ObjectKind::Procedure),
        ]
    }

    /// One catalog object with no columns.
    fn object(schema: &str, name: &str, kind: ObjectKind) -> CatalogObject {
        CatalogObject {
            schema: schema.to_owned(),
            name: name.to_owned(),
            kind,
            columns: Vec::new(),
        }
    }

    /// The names of ranked objects, in the order they came back.
    fn names<'a>(ranked: &[&'a CatalogObject]) -> Vec<&'a str> {
        ranked.iter().map(|object| object.name.as_str()).collect()
    }

    /// Opens the palette, types `query`, sends `events`, and returns what it answered.
    fn choose(
        catalog: &[CatalogObject],
        query: &str,
        events: &[egui::Event],
    ) -> Option<PaletteAction> {
        let ctx = egui::Context::default();
        let mut palette = Palette::new();
        palette.open();
        frame(&ctx, &mut palette, catalog, &[]);
        if !query.is_empty() {
            frame(
                &ctx,
                &mut palette,
                catalog,
                &[egui::Event::Text(query.to_owned())],
            );
        }
        frame(&ctx, &mut palette, catalog, events).0
    }

    /// One frame of the palette: its answer and the output a backend would consume.
    fn frame(
        ctx: &egui::Context,
        palette: &mut Palette,
        catalog: &[CatalogObject],
        events: &[egui::Event],
    ) -> (Option<PaletteAction>, egui::FullOutput) {
        let mut answer = None;
        let mut output = ctx.run_pass(raw_input(events), |ctx| answer = palette.show(ctx, catalog));
        output.textures_delta.clear();
        (answer, output)
    }

    /// Frames an open palette until it is on screen: egui paints a freshly opened window one frame
    /// late.
    fn shown(
        ctx: &egui::Context,
        palette: &mut Palette,
        catalog: &[CatalogObject],
    ) -> egui::FullOutput {
        frame(ctx, palette, catalog, &[]);
        frame(ctx, palette, catalog, &[]).1
    }

    /// The rect of the window frame a frame painted: the largest shape without a shadow.
    fn window_rect(output: &egui::FullOutput) -> egui::Rect {
        output
            .shapes
            .iter()
            .flat_map(|clipped| match &clipped.shape {
                egui::Shape::Vec(shapes) => shapes.clone(),
                shape => vec![shape.clone()],
            })
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.blur_width == 0.0 => Some(rect.rect),
                _ => None,
            })
            .max_by_key(|rect| (rect.width() * rect.height()) as i64)
            .expect("the drawn window")
    }

    /// The centre of the drawn row labelled `label`.
    fn row_center(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                }
                _ => None,
            })
            .expect("the drawn row")
    }

    /// The text one frame painted, each run with the colour its first part is painted in.
    fn painted(output: &egui::FullOutput) -> Vec<(String, egui::Color32)> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.job.text.clone(),
                    text.galley.job.sections.first()?.format.color,
                )),
                _ => None,
            })
            .collect()
    }

    /// The text one frame painted, one entry per run of text.
    fn drawn(output: &egui::FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Presses `key` with `modifiers`.
    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// A frame on a screen of a fixed size, with `events` as the only input.
    fn raw_input(events: &[egui::Event]) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_max(
                egui::Pos2::ZERO,
                egui::pos2(1200.0, 800.0),
            )),
            events: events.to_vec(),
            ..Default::default()
        }
    }
}
