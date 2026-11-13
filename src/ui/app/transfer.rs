//! Moving connection profiles between machines: the export and import dialogs, the thread that
//! seals or opens the passwords, and what an import writes. Passwords are read from and written to
//! the store chosen on this machine; a locked vault is unlocked once first.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use zeroize::Zeroizing;

use super::App;
use super::passwords::{AfterUnlock, Lookup};
use crate::store::profiles::Auth;
use crate::store::secrets::account;
use crate::store::settings::SecretStore;
use crate::store::transfer::{
    self, Applied, Bundle, EXTENSION, Entry, PasswordChange, TransferError,
};
use crate::ui::transfer::{ExportAction, ExportDialog, ImportAction, ImportDialog};

/// Entry of the File menu that opens the export dialog.
pub(super) const EXPORT_PROFILES: &str = "Export profiles…";

/// Entry of the File menu that imports a profiles file.
pub(super) const IMPORT_PROFILES: &str = "Import profiles…";

/// Said when the thread working on the export password ended without an answer.
const STOPPED: &str = "profiles file: the work on the export password stopped";

/// A save dialog suggesting a file name.
type SaveFile = Box<dyn Fn(&str) -> Option<PathBuf>>;

/// The file dialogs of the profiles files; the app tests replace them with fixed answers.
pub(super) struct Dialog {
    /// The open dialog: None when the user closes it.
    pub(super) open_file: Box<dyn Fn() -> Option<PathBuf>>,
    /// The save dialog, suggesting `name`: None when the user closes it.
    pub(super) save_file: SaveFile,
}

impl Default for Dialog {
    /// The native dialogs, which is what every app started by `App::new` shows.
    fn default() -> Self {
        Self {
            open_file: Box::new(|| {
                rfd::FileDialog::new()
                    .add_filter("Osprey profiles", &[EXTENSION])
                    .pick_file()
            }),
            save_file: Box::new(|name| {
                rfd::FileDialog::new()
                    .set_file_name(name)
                    .add_filter("Osprey profiles", &[EXTENSION])
                    .save_file()
            }),
        }
    }
}

/// A thread working on an export password, and what it hands back.
enum Job {
    /// Writing a file: what the status line says, or why it failed.
    Export(Receiver<Result<String, String>>),
    /// Opening the sealed passwords of the import: the bundle back, and whether they opened.
    Unseal(Receiver<(Bundle, Result<(), TransferError>)>),
}

/// The export and import dialogs and the work behind them.
#[derive(Default)]
pub(super) struct Transfer {
    /// The export dialog, while it is open.
    pub(super) export: Option<ExportDialog>,
    /// The import dialog, while it is open.
    pub(super) import: Option<ImportDialog>,
    /// The thread working on an export password, if any.
    job: Option<Job>,
    /// Where the app asks for a profiles file.
    pub(super) dialog: Dialog,
    /// What the last export or import did, for the status line.
    pub(super) notice: Option<String>,
    /// The window, asked to repaint when a thread ends; known after the first frame.
    ctx: Option<egui::Context>,
}

impl Transfer {
    /// Whether a thread is working on an export password.
    pub(super) fn busy(&self) -> bool {
        self.job.is_some()
    }
}

impl App {
    /// Opens the export dialog with `picked` checked.
    pub(super) fn open_export(&mut self, picked: Vec<i64>) {
        self.transfer.notice = None;
        self.transfer.export = Some(ExportDialog::new(picked));
    }

    /// Asks for a profiles file and opens the import dialog on it.
    pub(super) fn open_import(&mut self) {
        if let Some(path) = (self.transfer.dialog.open_file)() {
            self.import_file(&path);
        }
    }

    /// Opens the import dialog on the profiles file at `path`. A file that cannot be read, or is
    /// not a profiles file this build reads, opens nothing and says why in the status line.
    pub(super) fn import_file(&mut self, path: &Path) {
        self.transfer.notice = None;
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let read = std::fs::read(path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| transfer::read(&bytes).map_err(|error| error.to_string()));
        match read {
            Ok(bundle) => {
                let sealed = bundle.sealed();
                self.transfer.import = Some(ImportDialog::new(name, bundle));
                if !sealed {
                    self.preview_import();
                }
            }
            Err(error) => self.profile_error = Some(format!("{name}: {error}")),
        }
    }

    /// Draws the export and import dialogs, takes in a finished thread, and carries out what the
    /// user answered.
    pub(super) fn show_transfer_dialogs(&mut self, ctx: &egui::Context) {
        self.transfer.ctx = Some(ctx.clone());
        self.poll_transfer_job();
        let busy = self.transfer.busy();
        let profiles = &self.profiles;
        if let Some(answer) = self
            .transfer
            .export
            .as_mut()
            .and_then(|dialog| dialog.show(ctx, profiles, busy))
        {
            self.answer_export(answer);
        }
        if let Some(answer) = self
            .transfer
            .import
            .as_mut()
            .and_then(|dialog| dialog.show(ctx, busy))
        {
            self.answer_import(answer);
        }
    }

    /// Carries out the answer to the export dialog: a locked vault is unlocked first when
    /// passwords go along.
    pub(super) fn answer_export(&mut self, answer: ExportAction) {
        let ExportAction::Export { ids, password } = answer else {
            self.transfer.export = None;
            return;
        };
        if let Some(password) = password {
            let from_vault = self.profiles.iter().any(|profile| {
                profile.auth == Auth::Password
                    && profile.id.is_some_and(|id| {
                        ids.contains(&id) && !self.session_passwords.contains_key(&id)
                    })
            });
            if from_vault && self.secrets.locked() {
                self.ask_unlock(AfterUnlock::Export(ids, password));
                return;
            }
            self.write_profiles_file(ids, Some(password));
        } else {
            self.write_profiles_file(ids, None);
        }
    }

    /// Asks where to save, then writes profiles `ids` there on a thread of its own; with
    /// `password`, the passwords that can be read now sealed with it. A profile whose password is
    /// not stored goes without one and is named in the status line.
    pub(super) fn write_profiles_file(
        &mut self,
        ids: Vec<i64>,
        password: Option<Zeroizing<String>>,
    ) {
        let Some(path) = (self.transfer.dialog.save_file)(&format!("profiles.{EXTENSION}")) else {
            return;
        };
        let Some(store) = self.store.as_ref() else {
            let error = self.store_error.clone().unwrap_or_default();
            self.export_failed(error);
            return;
        };
        let mut entries = Vec::new();
        let mut without = Vec::new();
        for profile in &self.profiles {
            let Some(id) = profile.id.filter(|id| ids.contains(id)) else {
                continue;
            };
            let secret = if password.is_some() && profile.auth == Auth::Password {
                let found = self.export_password(id);
                if found.is_none() {
                    without.push(profile.name.clone());
                }
                found
            } else {
                None
            };
            match Entry::of(store, profile, secret) {
                Ok(entry) => entries.push(entry),
                Err(error) => {
                    self.export_failed(error.to_string());
                    return;
                }
            }
        }
        let cost = self.secrets.cost;
        let ctx = self.transfer.ctx.clone();
        let (sender, result) = mpsc::channel();
        std::thread::spawn(move || {
            let seal = password.as_ref().map(|password| (password.as_str(), cost));
            let written = transfer::write(&entries, seal)
                .map_err(|error| error.to_string())
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(|error| error.to_string()))
                .map(|()| exported_text(entries.len(), &path, &without));
            let _ = sender.send(written);
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        });
        self.transfer.job = Some(Job::Export(result));
    }

    /// The password of profile `id` as it can be read now: typed this session, or stored.
    fn export_password(&self, id: i64) -> Option<Zeroizing<String>> {
        if let Some(password) = self.session_passwords.get(&id) {
            return Some(Zeroizing::new(password.clone()));
        }
        match self.read_password(id) {
            Lookup::Found(Some(password)) => Some(Zeroizing::new(password)),
            Lookup::Found(None) | Lookup::Ask { .. } | Lookup::Locked => None,
        }
    }

    /// Shows why the export failed in its dialog, or in the status line when it is closed.
    fn export_failed(&mut self, error: String) {
        match self.transfer.export.as_mut() {
            Some(dialog) => dialog.fail(error),
            None => self.profile_error = Some(error),
        }
    }

    /// Carries out the answer to the import dialog.
    pub(super) fn answer_import(&mut self, answer: ImportAction) {
        match answer {
            ImportAction::Cancel => self.transfer.import = None,
            ImportAction::Unseal(password) => self.unseal_import(password),
            ImportAction::Import => {
                let carries = self.transfer.import.as_ref().is_some_and(|dialog| {
                    dialog
                        .bundle
                        .entries
                        .iter()
                        .any(|entry| entry.password.is_some())
                });
                if carries && self.secrets.locked() {
                    self.ask_unlock(AfterUnlock::Import);
                    return;
                }
                if let Err(error) = self.finish_import() {
                    self.profile_error = Some(error);
                }
            }
        }
    }

    /// Opens the sealed passwords of the import with `password` on a thread of its own.
    fn unseal_import(&mut self, password: Zeroizing<String>) {
        let Some(dialog) = self.transfer.import.as_mut() else {
            return;
        };
        let mut bundle = std::mem::take(&mut dialog.bundle);
        let ctx = self.transfer.ctx.clone();
        let (sender, result) = mpsc::channel();
        std::thread::spawn(move || {
            let opened = bundle.unseal(&password);
            let _ = sender.send((bundle, opened));
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        });
        self.transfer.job = Some(Job::Unseal(result));
    }

    /// Takes in the answer of a thread that has finished, and does what it was for.
    pub(super) fn poll_transfer_job(&mut self) {
        match self.transfer.job.take() {
            None => {}
            Some(Job::Export(result)) => match result.try_recv() {
                Err(TryRecvError::Empty) => self.transfer.job = Some(Job::Export(result)),
                Ok(Ok(text)) => {
                    self.transfer.export = None;
                    self.transfer.notice = Some(text);
                }
                Ok(Err(error)) => self.export_failed(error),
                Err(TryRecvError::Disconnected) => self.export_failed(STOPPED.to_owned()),
            },
            Some(Job::Unseal(result)) => match result.try_recv() {
                Err(TryRecvError::Empty) => self.transfer.job = Some(Job::Unseal(result)),
                Ok((bundle, opened)) => {
                    let Some(dialog) = self.transfer.import.as_mut() else {
                        return;
                    };
                    dialog.bundle = bundle;
                    match opened {
                        Ok(()) => self.preview_import(),
                        Err(error) => dialog.fail(error.to_string()),
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.transfer.import = None;
                    self.profile_error = Some(STOPPED.to_owned());
                }
            },
        }
    }

    /// Shows the preview of the import: which profiles are new here.
    fn preview_import(&mut self) {
        let Some(dialog) = self.transfer.import.as_mut() else {
            return;
        };
        let Some(store) = self.store.as_ref() else {
            dialog.fail(self.store_error.clone().unwrap_or_default());
            return;
        };
        match transfer::preview(store, &dialog.bundle.entries) {
            Ok(statuses) => dialog.preview(statuses),
            Err(error) => dialog.fail(error.to_string()),
        }
    }

    /// Saves the previewed profiles by their choices in one transaction, then their passwords in
    /// the chosen store. The error is what the user is told.
    pub(super) fn finish_import(&mut self) -> Result<(), String> {
        let Some(dialog) = self.transfer.import.take() else {
            return Ok(());
        };
        let Some(store) = self.store.as_ref() else {
            return Err(self.store_error.clone().unwrap_or_default());
        };
        let choices = dialog.choices();
        let applied =
            transfer::apply(store, dialog.bundle.entries, &choices).map_err(|e| e.to_string())?;
        self.reload_profiles();
        self.transfer.notice = Some(format!("imported {} profiles", applied.len()));
        let failed = self.store_imported_passwords(applied);
        if failed.is_empty() {
            Ok(())
        } else {
            Err(format!("Password not stored: {}", failed.join("; ")))
        }
    }

    /// Writes or erases the passwords of the imported profiles in the chosen store: an unlocked
    /// vault in one write. A password typed this session yields to the one written or erased, as a
    /// saved profile's does. Returns what failed, by profile name.
    fn store_imported_passwords(&mut self, applied: Vec<Applied>) -> Vec<String> {
        let mut failed = Vec::new();
        let mut writes = Vec::new();
        for Applied { id, name, password } in applied {
            match password {
                PasswordChange::Write(password) => {
                    self.session_passwords.remove(&id);
                    writes.push((id, name, password));
                }
                PasswordChange::Keep => {}
                PasswordChange::Erase => {
                    if let Err(error) = self.erase_password(id) {
                        failed.push(format!("{name}: {error}"));
                    }
                }
            }
        }
        if writes.is_empty() {
            return failed;
        }
        let vault = self
            .secrets
            .vault
            .as_ref()
            .filter(|_| self.secrets.chosen() == SecretStore::Vault);
        if let Some(vault) = vault {
            let accounts: Vec<String> = writes.iter().map(|(id, _, _)| account(*id)).collect();
            let entries: Vec<(&str, &str)> = accounts
                .iter()
                .zip(&writes)
                .map(|(account, (_, _, password))| (account.as_str(), password.as_str()))
                .collect();
            if let Err(error) = vault.store(&entries) {
                failed.push(error.to_string());
            }
            return failed;
        }
        for (id, name, password) in writes {
            if let Err(error) = self.write_password(id, password.to_string()) {
                failed.push(format!("{name}: {error}"));
            }
        }
        failed
    }
}

/// What the status line says after an export: how many profiles went where, and which went
/// without the password they were asked to carry.
fn exported_text(count: usize, path: &Path, without: &[String]) -> String {
    let text = format!("exported {count} profiles to {}", path.display());
    if without.is_empty() {
        text
    } else {
        format!("{text}; without password: {}", without.join(", "))
    }
}
