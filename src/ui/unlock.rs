//! The modals of the Osprey vault: unlock (or set a new master password), and change the master
//! password.

use std::fmt;

use zeroize::Zeroizing;

use crate::ui::welcome::{MASTER, REPEAT, new_master_problem, password_field, working};

/// Names the unlock modal so its state survives across frames.
const UNLOCK_MODAL: &str = "vault-unlock";

/// Names the change modal so its state survives across frames.
const CHANGE_MODAL: &str = "vault-change-master";

/// The title of the unlock modal.
pub(crate) const UNLOCK_TITLE: &str = "Unlock the Osprey vault";

/// The title of the unlock modal when there is no vault file yet.
pub(crate) const CREATE_TITLE: &str = "Set a master password for the Osprey vault";

/// The button that opens the vault, or creates it.
pub(crate) const UNLOCK: &str = "Unlock";

/// The button that closes a modal and drops what was asked.
pub(crate) const CANCEL: &str = "Cancel";

/// The link that offers to delete a vault whose master password is lost.
pub(crate) const FORGOT: &str = "Forgot? Reset vault";

/// The button that confirms the reset.
pub(crate) const DELETE_VAULT: &str = "Delete vault";

/// What the reset confirm says will happen.
const RESET_NOTE: &str =
    "Delete the vault? Every password in it is lost; profiles will ask their passwords again.";

/// The field of the current master password in the change modal.
const CURRENT: &str = "Current master password";

/// The field of the new master password in the change modal.
const NEW: &str = "New master password";

/// The button that changes the master password.
pub(crate) const CHANGE: &str = "Change";

/// What the user did with the unlock modal in this frame.
pub(crate) enum UnlockAction {
    /// Open the vault with this master password, or create it with it.
    Unlock(Zeroizing<String>),
    /// Delete the vault file, confirmed.
    Reset,
    /// Drop what needed the vault.
    Cancel,
}

/// The master password question of a locked vault.
pub(crate) struct Unlock {
    /// No vault file exists: a new master password is set, typed twice.
    create: bool,
    master: Zeroizing<String>,
    repeat: Zeroizing<String>,
    /// The reset confirm is on screen.
    confirm_reset: bool,
    /// Why the last try did not open the vault.
    error: Option<String>,
}

impl fmt::Debug for Unlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Unlock")
            .field("create", &self.create)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl Unlock {
    /// The question for a vault; `create` when there is no vault file and a new one is set.
    pub(crate) fn new(create: bool) -> Self {
        Self {
            create,
            master: Zeroizing::new(String::new()),
            repeat: Zeroizing::new(String::new()),
            confirm_reset: false,
            error: None,
        }
    }

    /// Shows why the last try failed, with the fields empty for the next one.
    pub(crate) fn fail(&mut self, error: String) {
        self.master = Zeroizing::new(String::new());
        self.repeat = Zeroizing::new(String::new());
        self.error = Some(error);
    }

    /// Draws the modal, its buttons off while `busy` derives the key; the answer once the user
    /// unlocked, reset or cancelled.
    pub(crate) fn show(&mut self, ctx: &egui::Context, busy: bool) -> Option<UnlockAction> {
        let modal = egui::Modal::new(egui::Id::unique(UNLOCK_MODAL)).show(ctx, |ui| {
            if busy {
                ui.heading(UNLOCK_TITLE);
                working(ui);
                return None;
            }
            if self.confirm_reset {
                return self.reset_confirm(ui);
            }
            ui.heading(if self.create {
                CREATE_TITLE
            } else {
                UNLOCK_TITLE
            });
            let field = password_field(ui, MASTER, &mut self.master);
            if !self.create {
                field.request_focus();
            }
            let mut enter =
                field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if self.create {
                password_field(ui, REPEAT, &mut self.repeat);
                enter = false;
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            let asked = ui
                .horizontal(|ui| {
                    if ui.button(UNLOCK).clicked() || enter {
                        return self.take();
                    }
                    ui.button(CANCEL).clicked().then_some(UnlockAction::Cancel)
                })
                .inner;
            if !self.create && ui.link(FORGOT).clicked() {
                self.confirm_reset = true;
            }
            asked
        });
        if modal.inner.is_some() {
            return modal.inner;
        }
        (modal.should_close() && !busy).then_some(UnlockAction::Cancel)
    }

    /// The confirm before the vault file is deleted.
    fn reset_confirm(&mut self, ui: &mut egui::Ui) -> Option<UnlockAction> {
        ui.heading(FORGOT);
        ui.label(RESET_NOTE);
        ui.horizontal(|ui| {
            if ui.button(DELETE_VAULT).clicked() {
                return Some(UnlockAction::Reset);
            }
            if ui.button(CANCEL).clicked() {
                self.confirm_reset = false;
            }
            None
        })
        .inner
    }

    /// The typed master password, when it is acceptable; else the error says why not.
    fn take(&mut self) -> Option<UnlockAction> {
        let problem = if self.create {
            new_master_problem(&self.master, &self.repeat)
        } else {
            self.master
                .is_empty()
                .then_some("Type the master password.")
        };
        if let Some(problem) = problem {
            self.error = Some(problem.to_owned());
            return None;
        }
        self.repeat = Zeroizing::new(String::new());
        let master = std::mem::replace(&mut self.master, Zeroizing::new(String::new()));
        Some(UnlockAction::Unlock(master))
    }
}

/// What the user did with the change modal in this frame.
pub(crate) enum ChangeAction {
    /// Re-seal the vault: `current` opens it, `new` seals it from now on.
    Change {
        current: Zeroizing<String>,
        new: Zeroizing<String>,
    },
    /// Keep the master password.
    Cancel,
}

/// The change of the vault's master password: the current one and the new one twice.
pub(crate) struct ChangeMaster {
    current: Zeroizing<String>,
    new: Zeroizing<String>,
    repeat: Zeroizing<String>,
    /// Why the last try did not change it.
    error: Option<String>,
}

impl fmt::Debug for ChangeMaster {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChangeMaster")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl ChangeMaster {
    /// The modal with nothing typed.
    pub(crate) fn new() -> Self {
        Self {
            current: Zeroizing::new(String::new()),
            new: Zeroizing::new(String::new()),
            repeat: Zeroizing::new(String::new()),
            error: None,
        }
    }

    /// Shows why the change failed, keeping the modal open.
    pub(crate) fn fail(&mut self, error: String) {
        self.current = Zeroizing::new(String::new());
        self.error = Some(error);
    }

    /// Draws the modal, its buttons off while `busy` derives the keys; the answer once the user
    /// pressed Change or Cancel.
    pub(crate) fn show(&mut self, ctx: &egui::Context, busy: bool) -> Option<ChangeAction> {
        let modal = egui::Modal::new(egui::Id::unique(CHANGE_MODAL)).show(ctx, |ui| {
            ui.heading("Change master password");
            password_field(ui, CURRENT, &mut self.current);
            password_field(ui, NEW, &mut self.new);
            password_field(ui, REPEAT, &mut self.repeat);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if busy {
                working(ui);
                return None;
            }
            ui.horizontal(|ui| {
                if ui.button(CHANGE).clicked() {
                    return self.take();
                }
                ui.button(CANCEL).clicked().then_some(ChangeAction::Cancel)
            })
            .inner
        });
        if modal.inner.is_some() {
            return modal.inner;
        }
        (modal.should_close() && !busy).then_some(ChangeAction::Cancel)
    }

    /// The typed passwords, when the new one is acceptable; else the error says why not.
    fn take(&mut self) -> Option<ChangeAction> {
        if let Some(problem) = new_master_problem(&self.new, &self.repeat) {
            self.error = Some(problem.to_owned());
            return None;
        }
        self.repeat = Zeroizing::new(String::new());
        let take =
            |text: &mut Zeroizing<String>| std::mem::replace(text, Zeroizing::new(String::new()));
        Some(ChangeAction::Change {
            current: take(&mut self.current),
            new: take(&mut self.new),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A derived Debug on a dialog holding a typed master password prints it into any log or panic
    // message that formats the dialog.
    #[test]
    fn the_debug_of_the_vault_modals_shows_no_typed_password() {
        let mut unlock = Unlock::new(true);
        *unlock.master = "master-secret".to_owned();
        *unlock.repeat = "master-secret".to_owned();
        let mut change = ChangeMaster::new();
        *change.current = "master-old".to_owned();
        *change.new = "master-secret".to_owned();
        *change.repeat = "master-secret".to_owned();

        let shown = format!("{unlock:?} {change:?}");

        assert!(!shown.contains("master-secret"), "{shown}");
        assert!(!shown.contains("master-old"), "{shown}");
    }
}
