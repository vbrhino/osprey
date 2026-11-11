//! Plans in `.sqlplan` files: saving the showplan XML a tab holds as it was received, and opening a
//! file as a plan tab, with no connection involved.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::model::plan::{Plan, parse_showplan};

use super::{App, ResultsTab};

/// Extension of a plan file.
const EXTENSION: &str = "sqlplan";

/// Entry of the File menu that opens a plan file.
pub(super) const OPEN_PLAN: &str = "Open plan…";

/// Button above the plans that saves them to a file.
pub(super) const SAVE_PLAN: &str = "Save plan…";

/// The file dialogs of the plan files; the app tests replace them with fixed answers.
pub(super) struct Dialog {
    /// The open dialog: None when the user closes it.
    pub(super) open_file: fn() -> Option<PathBuf>,
    /// The save dialog, suggesting `name`: None when the user closes it.
    pub(super) save_file: fn(&str) -> Option<PathBuf>,
}

impl Default for Dialog {
    /// The native dialogs, which is what every app started by `App::new` shows.
    fn default() -> Self {
        Self {
            open_file: || {
                rfd::FileDialog::new()
                    .add_filter("Execution plan", &[EXTENSION])
                    .pick_file()
            },
            save_file: |name| {
                rfd::FileDialog::new()
                    .set_file_name(name)
                    .add_filter("Execution plan", &[EXTENSION])
                    .save_file()
            },
        }
    }
}

/// The plan files of the app: the showplan documents behind the plans of each tab, byte for byte as
/// they came, and the dialogs that name the files.
#[derive(Default)]
pub(super) struct PlanFiles {
    /// The documents behind the plans of a tab, by tab id.
    pub(super) documents: HashMap<u64, Vec<Vec<u8>>>,
    /// Where the app asks for a file.
    pub(super) dialog: Dialog,
}

impl PlanFiles {
    /// Remembers the documents the plans of tab `tab` were read from.
    pub(super) fn keep(&mut self, tab: u64, documents: Vec<Vec<u8>>) {
        self.documents.insert(tab, documents);
    }
}

impl App {
    /// Drops the documents of tabs that are closed.
    pub(super) fn forget_closed_plans(&mut self) {
        let open: Vec<u64> = self.tabs.ids().collect();
        self.plan_files.documents.retain(|id, _| open.contains(id));
    }

    /// Asks for a plan file and opens it.
    pub(super) fn open_plan_dialog(&mut self) {
        if let Some(path) = (self.plan_files.dialog.open_file)() {
            self.open_plan_file(&path);
        }
    }

    /// Opens every `.sqlplan` file dropped on the window, each in a tab of its own.
    pub(super) fn open_dropped_plans(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_owned())
                .collect::<Vec<_>>()
        });
        for path in dropped.iter().filter(|path| is_plan_file(path)) {
            self.open_plan_file(path);
        }
    }

    /// Shows the plan in `path` in a tab of its own. A file that cannot be read, or holds no plan,
    /// opens nothing and says why in the status line.
    pub(super) fn open_plan_file(&mut self, path: &Path) {
        let name = path.file_name().map_or_else(
            || "plan".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        let opened = read_plans(path);
        match opened {
            Ok((bytes, plans)) => {
                self.tabs.add();
                self.show_tab_results();
                let tab = self.tabs.active();
                tab.title = name;
                tab.plans = plans;
                let id = tab.id;
                self.plan_files.keep(id, vec![bytes]);
                self.tab = ResultsTab::Plan;
                self.plan_error = None;
            }
            Err(message) => {
                self.plan_error = Some(format!("{name} is not a readable plan: {message}"));
            }
        }
    }

    /// Whether the tab on screen holds plans that can be saved.
    pub(super) fn plan_is_savable(&mut self) -> bool {
        let tab = self.tabs.active();
        !tab.plans.is_empty()
            && self
                .plan_files
                .documents
                .get(&tab.id)
                .is_some_and(|documents| !documents.is_empty())
    }

    /// Asks where to save the plans of the tab on screen and writes them.
    pub(super) fn save_plan_dialog(&mut self) {
        let Some(path) = (self.plan_files.dialog.save_file)(&format!("plan.{EXTENSION}")) else {
            return;
        };
        self.save_plan_to(&path);
    }

    /// Writes the documents of the tab on screen as they were received: the first to `path`, the
    /// others beside it with `-2`, `-3` … before the extension. A write that fails says why in the
    /// status line.
    pub(super) fn save_plan_to(&mut self, path: &Path) {
        let id = self.tabs.active().id;
        let mut failure = None;
        for (index, bytes) in self
            .plan_files
            .documents
            .get(&id)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let target = numbered(path, index);
            if let Err(error) = std::fs::write(&target, bytes) {
                failure = Some(format!(
                    "saving the plan to {} failed: {error}",
                    target.display()
                ));
                break;
            }
        }
        self.plan_error = failure;
    }
}

/// The bytes of the plan file at `path` and the plans in them; an unreadable file, or one without
/// a statement that has a plan, says why.
pub(super) fn read_plans(path: &Path) -> Result<(Vec<u8>, Vec<Plan>), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let plans = parse_showplan(&decode(&bytes)?)?;
    if plans.is_empty() {
        return Err("it holds no statement with a plan".to_owned());
    }
    Ok((bytes, plans))
}

/// The plans in showplan documents kept as received; a document that no longer reads is skipped.
pub(super) fn plans_in(documents: &[Vec<u8>]) -> Vec<Plan> {
    documents
        .iter()
        .filter_map(|bytes| parse_showplan(&decode(bytes).ok()?).ok())
        .flatten()
        .collect()
}

/// Whether `path` names a plan file.
fn is_plan_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
}

/// The path of document `index`: `path` itself for the first, `stem-2.ext` for the second.
fn numbered(path: &Path, index: usize) -> PathBuf {
    if index == 0 {
        return path.to_owned();
    }
    let stem = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let name = match path.extension() {
        Some(extension) => format!("{stem}-{}.{}", index + 1, extension.to_string_lossy()),
        None => format!("{stem}-{}", index + 1),
    };
    path.with_file_name(name)
}

/// The text of a plan file: UTF-8, or UTF-16 as SSMS writes it, with or without a byte order mark.
fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, String> {
    let utf8 = |rest| {
        std::str::from_utf8(rest)
            .map(Cow::Borrowed)
            .map_err(|e| e.to_string())
    };
    let utf16 = |rest: &[u8], big_endian: bool| {
        let (units, odd) = rest.as_chunks::<2>();
        if !odd.is_empty() {
            return Err("UTF-16 text ends in half a character".to_owned());
        }
        let units = units.iter().map(|pair| {
            if big_endian {
                u16::from_be_bytes(*pair)
            } else {
                u16::from_le_bytes(*pair)
            }
        });
        char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .map(Cow::Owned)
            .map_err(|error| error.to_string())
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, false),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, true),
        [0xEF, 0xBB, 0xBF, rest @ ..] => utf8(rest),
        _ => utf8(bytes),
    }
}
