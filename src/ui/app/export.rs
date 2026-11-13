//! Getting a result set out of the app: the export and copy menus, and the viewer of one cell.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::model::copy_as::{CopyAs, copy_as};
use crate::model::export::{ExportOptions, Format, export, export_with};
use crate::model::result::{MATCH_TYPE, ResultSet, unmarked};
use crate::sql::batch::split_batches;
use crate::sql::lex::{Token, TokenKind, tokenize};
use crate::ui::cell_view::show_cell;
use crate::ui::icons;

use super::paused::format_count;
use super::plan_file::SAVE_PLAN;
use super::sort::{display_rows, order_of, source_row};
use super::{App, ResultsTab, set_of, slot_index};

/// Menu above the result sets that writes one out to a file.
pub(super) const EXPORT: &str = "Export";

/// Menu above the result sets that puts one on the clipboard.
pub(super) const COPY: &str = "Copy";

/// Button that closes the cell viewer.
pub(super) const CLOSE: &str = "Close";

/// Rows a copy still puts on the clipboard; above it the set is exported instead.
pub(super) const COPY_MAX_ROWS: usize = 100_000;

/// Table an `INSERT` export names when the query is not a single `SELECT … FROM x`.
pub(super) const EXPORT_TABLE: &str = "[dbo].[export]";

/// The label of a menu button: its icon, its word, and the caret that shows it opens.
pub(super) fn menu_label(icon: &str, word: &str) -> String {
    format!("{icon} {word} {}", icons::CARET_DOWN)
}

/// Checkbox of the export menu that starts CSV and TSV files with a UTF-8 byte order mark.
pub(super) const OPTION_BOM: &str = "UTF-8 BOM";

/// Checkbox of the export menu that keeps a spreadsheet from running `=…` cells as formulas.
pub(super) const OPTION_FORMULA_GUARD: &str = "Guard formulas";

/// Checkbox of the export menu that writes numbers, bits and binary unquoted in JSON and INSERT.
pub(super) const OPTION_TYPED: &str = "Typed JSON/INSERT";

/// Label of the export menu's text box for the CSV and TSV text of NULL.
pub(super) const OPTION_NULL_TOKEN: &str = "NULL as";

/// Height of the cell viewer before the user drags it.
const CELL_VIEWER_HEIGHT: f32 = 180.0;

/// What the last export did: still writing, the file it wrote, or why it did not.
pub(super) enum Export {
    /// A thread is writing the file; it reports back on the app's export channel.
    Running,
    /// The file the thread wrote, and how many rows it holds.
    Done { rows: usize, path: PathBuf },
    /// Why no file was written.
    Failed(String),
}

/// Where the app asks for the file an export writes to.
pub(super) struct Dialog {
    /// The save dialog for a set in `format` named `name`: None when the user closes it.
    pub(super) save_file: fn(Format, &str) -> Option<PathBuf>,
}

impl Default for Dialog {
    /// The native save dialog, which is what every app started by `App::new` shows.
    fn default() -> Self {
        Self {
            save_file: save_dialog,
        }
    }
}

impl App {
    /// Takes what the export threads reported since the last frame; the last answer is the one the
    /// status line shows.
    pub(super) fn drain_exports(&mut self) {
        for outcome in self.export_rx.try_iter() {
            self.export = Some(outcome);
        }
    }
    /// The export and copy menus of the set on screen, one entry per format, and what a
    /// click on one of them asked for. While the plans are on screen there is no set to take, so
    /// the menus are not drawn.
    pub(super) fn show_result_menus(&mut self, ui: &mut egui::Ui) {
        if set_of(self.tabs.active(), self.tab).is_none() {
            if self.tab == ResultsTab::Plan && self.plan_is_savable() {
                if ui.button(SAVE_PLAN).clicked() {
                    self.save_plan_dialog();
                }
                self.show_compare_menu(ui);
            }
            return;
        }
        let mut asked_export = None;
        let mut asked_copy = None;
        let paused = self.paused_rows();
        ui.menu_button(menu_label(icons::EXPORT, EXPORT), |ui| {
            if let Some(rows) = paused {
                ui.weak(format!("exports the {} loaded rows", format_count(rows)));
            }
            for format in Format::ALL {
                if ui.button(format.label()).clicked() {
                    ui.close();
                    asked_export = Some(format);
                }
            }
            ui.separator();
            let options = &mut self.export_options;
            ui.checkbox(&mut options.bom, OPTION_BOM);
            ui.checkbox(&mut options.formula_guard, OPTION_FORMULA_GUARD);
            ui.checkbox(&mut options.typed, OPTION_TYPED);
            ui.horizontal(|ui| {
                ui.label(OPTION_NULL_TOKEN);
                ui.add(egui::TextEdit::singleline(&mut options.null_token).desired_width(60.0));
            });
        });
        ui.menu_button(menu_label(icons::COPY, COPY), |ui| {
            for format in Format::ALL {
                if ui.button(format.label()).clicked() {
                    ui.close();
                    asked_copy = Some(format);
                }
            }
        });

        self.apply_asks(ui.ctx(), asked_export, asked_copy);
    }
    /// What this frame's menus asked for, carried out once the toolbar is done: an export beats a
    /// copy, so a frame that asked for both writes the file.
    pub(super) fn apply_asks(
        &mut self,
        ctx: &egui::Context,
        asked_export: Option<Format>,
        asked_copy: Option<Format>,
    ) {
        match (asked_export, asked_copy) {
            (Some(format), _) => self.start_export(ctx, format),
            (_, Some(format)) => self.copy_set(ctx, format),
            (None, None) => {}
        }
    }
    /// Asks for a file to write the set on screen to in `format`, then writes it; a dialog the
    /// user closes asks for nothing.
    fn start_export(&mut self, ctx: &egui::Context, format: Format) {
        let name = export_name(slot_index(self.tabs.active(), self.tab), format);
        if let Some(path) = (self.dialog.save_file)(format, &name) {
            self.write_export(ctx, format, path);
        }
    }
    /// Writes the set on screen to `path` on a thread of its own, with a clone of the set and the
    /// tab's row order: the status line stays on `exporting…` until that thread reports back on the
    /// channel.
    pub(super) fn write_export(&mut self, ctx: &egui::Context, format: Format, path: PathBuf) {
        // One export at a time: two threads answering on one channel would let the one that
        // started first overwrite the status of the one that is still running.
        if matches!(self.export, Some(Export::Running)) {
            return;
        }
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, self.tab).map(Arc::clone) else {
            return;
        };
        let order =
            order_of(tab, self.sorted_slot, self.filtered.as_ref(), self.tab).map(<[u32]>::to_vec);
        let table = insert_table(self.query_sql.as_deref().unwrap_or_default());
        let options = self.export_options.clone();
        let sender = self.export_tx.clone();
        let ctx = ctx.clone();
        self.export = Some(Export::Running);
        std::thread::spawn(move || {
            let _ = sender.send(export_outcome(
                &set,
                order.as_deref(),
                format,
                &table,
                &options,
                &path,
            ));
            ctx.request_repaint();
        });
    }
    /// Puts the whole set on screen on the clipboard in `format`, in the tab's row order; a set too
    /// big for a clipboard is sent to Export instead of being attempted.
    pub(super) fn copy_set(&mut self, ctx: &egui::Context, format: Format) {
        self.copy_text_of(ctx, |set, order, table| {
            let mut out = Vec::new();
            export(set, None, order, format, table, &mut out)
                .map(|()| text_of(out))
                .map_err(|error| format!("the set is not on the clipboard: {error}"))
        });
    }
    /// Puts the whole set on screen on the clipboard as `kind`, in the tab's row order; an `IN (...)`
    /// list reads column `col`. A set too big for a clipboard is sent to Export instead.
    pub(super) fn copy_set_as(&mut self, ctx: &egui::Context, kind: CopyAs, col: usize) {
        self.copy_text_of(ctx, |set, order, table| {
            copy_as(set, order, kind, col, table)
                .ok_or_else(|| "the set is not on the clipboard".to_owned())
        });
    }
    /// Copies what `text` makes of the set on screen, its row order and the `INSERT` table; a set
    /// above [`COPY_MAX_ROWS`] is refused, and `copy_error` says why nothing was copied.
    fn copy_text_of(
        &mut self,
        ctx: &egui::Context,
        text: impl FnOnce(&ResultSet, Option<&[u32]>, &str) -> Result<String, String>,
    ) {
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, self.tab) else {
            return;
        };
        let order = order_of(tab, self.sorted_slot, self.filtered.as_ref(), self.tab);
        let rows = display_rows(set, order);
        if rows > COPY_MAX_ROWS {
            self.copy_error = Some(format!(
                "{rows} rows is more than the clipboard takes: export the set instead"
            ));
            return;
        }
        let table = insert_table(self.query_sql.as_deref().unwrap_or_default());
        match text(set, order, &table) {
            Ok(text) => {
                self.copy_error = None;
                ctx.copy_text(text);
            }
            Err(error) => self.copy_error = Some(error),
        }
    }
    /// The viewer of the selected cell: a bottom panel the user resizes and closes, showing the cell
    /// of the set the results area draws, under the row order that set is shown in.
    pub(super) fn show_cell_viewer(&mut self, ui: &mut egui::Ui) {
        let (ResultsTab::Set(_) | ResultsTab::Pinned(_)) = self.tab else {
            return;
        };
        let index = slot_index(self.tabs.active(), self.tab);
        let Some(cell) = self.cell.get(index).copied().flatten() else {
            return;
        };
        let tab = self.tabs.active();
        let Some(set) = set_of(tab, self.tab) else {
            return;
        };
        let Some(row) = source_row(
            order_of(tab, self.sorted_slot, self.filtered.as_ref(), self.tab),
            cell.row,
        ) else {
            self.cell[index] = None;
            return;
        };
        if row >= set.row_count() || cell.col >= set.columns().len() {
            self.cell[index] = None;
            return;
        }
        let column = &set.columns()[cell.col];
        let value = set.cell(row, cell.col).map(|text| {
            if column.type_name == MATCH_TYPE {
                unmarked(text)
            } else {
                std::borrow::Cow::Borrowed(text)
            }
        });
        let value = value.as_deref();
        let column = &column.name;
        let mut close = false;

        egui::Panel::bottom("cell viewer")
            .resizable(true)
            .default_size(CELL_VIEWER_HEIGHT)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.weak(format!("row {}", cell.row + 1));
                    if ui.button(CLOSE).clicked() {
                        close = true;
                    }
                });
                show_cell(ui, column, value);
            });

        if close {
            self.cell[index] = None;
        }
    }
    /// What the last export and the last copy did, the failures in red.
    pub(super) fn show_export_status(&self, ui: &mut egui::Ui) {
        let color = ui.visuals().error_fg_color;
        if let Some(error) = &self.copy_error {
            ui.colored_label(color, error);
        }
        if let Some(export) = &self.export {
            let text = export_text(export);
            if matches!(export, Export::Failed(_)) {
                ui.colored_label(color, text);
            } else {
                ui.label(text);
            }
        }
    }
}

/// The name the export dialog suggests for set `index` in `format`.
pub(super) fn export_name(index: usize, format: Format) -> String {
    format!("result-{}.{}", index + 1, format.extension())
}

/// What the status line says about the last export: nothing while none was asked for.
fn export_text(export: &Export) -> String {
    match export {
        Export::Running => "exporting…".to_owned(),
        Export::Done { rows, path } => format!("exported {rows} rows to {}", path.display()),
        Export::Failed(message) => format!("export failed: {message}"),
    }
}

/// The save dialog for a set in `format`: its extension as the filter, `name` as the suggestion.
fn save_dialog(format: Format, name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter(format.label(), &[format.extension()])
        .save_file()
}

/// The text a writer produced; every writer writes UTF-8, so a lossy read is only a fallback.
fn text_of(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap_or_else(|not_utf8| String::from_utf8_lossy(not_utf8.as_bytes()).into_owned())
}

/// Writes `set` to `path` in `format` with `options`, in the row order `order` and naming `table` in an `INSERT`:
/// what the export thread reports back, over the display rows it wrote.
fn export_outcome(
    set: &ResultSet,
    order: Option<&[u32]>,
    format: Format,
    table: &str,
    options: &ExportOptions,
    path: &Path,
) -> Export {
    let rows = display_rows(set, order);
    let written = std::fs::File::create(path)
        .map(std::io::BufWriter::new)
        .and_then(|mut file| {
            export_with(set, None, order, format, table, options, &mut file)?;
            file.flush()
        });
    match written {
        Ok(()) => Export::Done {
            rows,
            path: path.to_path_buf(),
        },
        Err(error) => Export::Failed(format!("{}: {error}", path.display())),
    }
}

/// The table an `INSERT` export names: the source of a lone `SELECT … FROM x`, else
/// [`EXPORT_TABLE`].
fn insert_table(sql: &str) -> String {
    let batches = split_batches(sql);
    let [batch] = batches.as_slice() else {
        return EXPORT_TABLE.to_owned();
    };
    let Ok(tokens) = tokenize(batch) else {
        return EXPORT_TABLE.to_owned();
    };
    if !is_word(tokens.first(), "select") {
        return EXPORT_TABLE.to_owned();
    }

    let mut name: Option<String> = None;
    let mut at = 1;
    while at < tokens.len() {
        if !is_word(tokens.get(at), "from") {
            at += 1;
            continue;
        }
        // A second FROM: the rows do not come from one table, so none of them is named.
        if name.is_some() {
            return EXPORT_TABLE.to_owned();
        }
        at += 1;
        match table_name(&tokens, at) {
            Some((found, next)) => {
                name = Some(found);
                at = next;
            }
            None => return EXPORT_TABLE.to_owned(),
        }
    }
    name.unwrap_or_else(|| EXPORT_TABLE.to_owned())
}

/// Whether `token` is `word`, whatever its case.
fn is_word(token: Option<&Token<'_>>, word: &str) -> bool {
    token
        .is_some_and(|token| token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case(word))
}

/// The qualified name the tokens from `at` spell — `x`, `s.t`, `[s].[t]` — and the index of the
/// first token after it; None when they do not spell one, which is a subquery or a script that
/// stopped mid-name.
fn table_name(tokens: &[Token<'_>], at: usize) -> Option<(String, usize)> {
    let mut parts: Vec<&str> = Vec::new();
    let mut at = at;
    let mut wants_name = true;
    while let Some(token) = tokens.get(at) {
        let takes = if wants_name {
            matches!(token.kind, TokenKind::Word | TokenKind::QuotedIdent)
        } else {
            token.kind == TokenKind::Punct && token.text == "."
        };
        if !takes {
            break;
        }
        parts.push(token.text);
        wants_name = !wants_name;
        at += 1;
    }
    // The scan stopped where a dot was expected, so the last token was a name; wanting a name
    // again means it stopped on a dot with no name after it.
    (!parts.is_empty() && !wants_name).then(|| (parts.concat(), at))
}
