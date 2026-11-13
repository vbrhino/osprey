//! The dialog that chooses where profile passwords are kept: on first start, and from Settings.

use std::fmt;

use zeroize::Zeroizing;

use crate::store::settings::SecretStore;

/// Names the modal so its state survives across frames.
const MODAL: &str = "password-storage";

/// The shortest master password a new vault takes.
pub(crate) const MIN_MASTER_LEN: usize = 8;

/// The title of the dialog, also its accessible name.
pub(crate) const TITLE: &str = "Password storage";

/// The button that takes the choice.
pub(crate) const CONTINUE: &str = "Continue";

/// The button that closes the dialog without a change; not offered on first start.
pub(crate) const CANCEL: &str = "Cancel";

/// What a dialog says while a vault key is derived.
pub(crate) const WORKING: &str = "Deriving the vault key…";

/// The field of the master password.
pub(crate) const MASTER: &str = "Master password";

/// The field that repeats a new master password.
pub(crate) const REPEAT: &str = "Repeat master password";

/// What the user did with the dialog in this frame.
pub(crate) enum WelcomeAction {
    /// Keep passwords in this store; a vault comes with its master password.
    Choose(SecretStore, Option<Zeroizing<String>>),
    /// Leave the choice as it is.
    Cancel,
}

/// The choice being made and the master password typed for a vault.
pub(crate) struct Welcome {
    /// Ok when the OS keychain works here; why not otherwise.
    os: Result<(), String>,
    /// Whether there is a data dir to keep a vault file in.
    vault_possible: bool,
    /// Whether a vault file exists already: its master password opens it, none is set.
    vault_file: bool,
    /// The store passwords are kept in now; None on first start.
    current: Option<SecretStore>,
    /// The store the dialog has selected.
    choice: SecretStore,
    master: Zeroizing<String>,
    repeat: Zeroizing<String>,
    /// Why Continue did not take the choice.
    error: Option<String>,
}

impl fmt::Debug for Welcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Welcome")
            .field("os", &self.os)
            .field("current", &self.current)
            .field("choice", &self.choice)
            .finish_non_exhaustive()
    }
}

impl Welcome {
    /// The dialog for a system whose keychain probe said `os`, with `current` selected, else the OS
    /// keychain when it works, else the vault when a data dir can hold one.
    pub(crate) fn new(
        os: Result<(), String>,
        current: Option<SecretStore>,
        vault_possible: bool,
        vault_file: bool,
    ) -> Self {
        let choice = match current {
            Some(store) => store,
            None if os.is_ok() => SecretStore::Os,
            None if vault_possible => SecretStore::Vault,
            None => SecretStore::Session,
        };
        Self {
            os,
            vault_possible,
            vault_file,
            current,
            choice,
            master: Zeroizing::new(String::new()),
            repeat: Zeroizing::new(String::new()),
            error: None,
        }
    }

    /// Whether this is the first start, where the dialog cannot be cancelled.
    fn first_start(&self) -> bool {
        self.current.is_none()
    }

    /// Whether the selected store asks for a master password: a vault that is not already the store.
    fn needs_master(&self) -> bool {
        self.choice == SecretStore::Vault && self.current != Some(SecretStore::Vault)
    }

    /// Draws the dialog, its buttons off while `busy` derives a vault key; the answer once the
    /// user pressed Continue or Cancel.
    pub(crate) fn show(&mut self, ctx: &egui::Context, busy: bool) -> Option<WelcomeAction> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| {
            ui.heading(TITLE);
            ui.label("Where should Osprey keep the passwords of your connections?");
            ui.add_space(6.0);
            self.options(ui);
            if self.needs_master() {
                self.master_fields(ui);
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(6.0);
            if busy {
                working(ui);
                return None;
            }
            ui.horizontal(|ui| {
                if ui.button(CONTINUE).clicked() {
                    return self.take();
                }
                if !self.first_start() && ui.button(CANCEL).clicked() {
                    return Some(WelcomeAction::Cancel);
                }
                None
            })
            .inner
        });
        if modal.inner.is_some() {
            return modal.inner;
        }
        let may_close = !busy && !self.first_start();
        (modal.should_close() && may_close).then_some(WelcomeAction::Cancel)
    }

    /// The three stores, one line each on what they do and whether they work here.
    fn options(&mut self, ui: &mut egui::Ui) {
        let os_line = match &self.os {
            Ok(()) => "The system's password store, unlocked by your login. Available.".to_owned(),
            Err(error) => format!("The system's password store. Not available here: {error}"),
        };
        ui.add_enabled_ui(self.os.is_ok(), |ui| {
            ui.radio_value(&mut self.choice, SecretStore::Os, "OS keychain");
        });
        ui.weak(os_line);
        ui.add_enabled_ui(self.vault_possible, |ui| {
            ui.radio_value(&mut self.choice, SecretStore::Vault, "Osprey vault");
        });
        ui.weak("An encrypted file, unlocked once per session with a master password.");
        ui.radio_value(&mut self.choice, SecretStore::Session, "This session only");
        ui.weak("Nothing is stored: each password is asked once per session.");
    }

    /// The master password fields: one to open an existing vault, two to set a new one.
    fn master_fields(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        password_field(ui, MASTER, &mut self.master);
        if !self.vault_file {
            password_field(ui, REPEAT, &mut self.repeat);
        }
    }

    /// The choice, when its master password is acceptable; else the error says why not.
    fn take(&mut self) -> Option<WelcomeAction> {
        if !self.needs_master() {
            return Some(WelcomeAction::Choose(self.choice, None));
        }
        let problem = if self.vault_file {
            self.master
                .is_empty()
                .then_some("Type the master password of the vault.")
        } else {
            new_master_problem(&self.master, &self.repeat)
        };
        if let Some(problem) = problem {
            self.error = Some(problem.to_owned());
            return None;
        }
        self.repeat = Zeroizing::new(String::new());
        let master = std::mem::replace(&mut self.master, Zeroizing::new(String::new()));
        Some(WelcomeAction::Choose(self.choice, Some(master)))
    }

    /// Shows why the choice could not be carried out, keeping the dialog open.
    pub(crate) fn fail(&mut self, error: String) {
        self.error = Some(error);
    }
}

/// The spinner and line a dialog shows while a vault key is derived.
pub(crate) fn working(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(WORKING);
    });
}

/// A masked field under the label `name`, which is also its accessible name.
pub(crate) fn password_field(
    ui: &mut egui::Ui,
    name: &str,
    text: &mut Zeroizing<String>,
) -> egui::Response {
    let label = ui.label(name);
    ui.add(
        egui::TextEdit::singleline(&mut **text)
            .password(true)
            .desired_width(260.0),
    )
    .labelled_by(label.id)
}

/// Why `master` and `repeat` are not an acceptable new master password; None when they are.
pub(crate) fn new_master_problem(master: &str, repeat: &str) -> Option<&'static str> {
    if master.chars().count() < MIN_MASTER_LEN {
        Some("The master password needs at least 8 characters.")
    } else if master != repeat {
        Some("The two master passwords differ.")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The first-start dialog holds the new master password typed twice; a derived Debug prints it
    // into any log or panic message that formats the dialog or the store choice.
    #[test]
    fn the_debug_of_the_welcome_and_the_store_choice_shows_no_typed_password() {
        let mut welcome = Welcome::new(Err("no store".to_owned()), None, true, false);
        *welcome.master = "master-secret".to_owned();
        *welcome.repeat = "master-secret".to_owned();

        let shown = format!("{welcome:?} {:?}", SecretStore::Vault);

        assert!(shown.contains("Vault"), "{shown}");
        assert!(!shown.contains("master-secret"), "{shown}");
    }
}
