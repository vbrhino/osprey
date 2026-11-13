//! The modal that asks for a profile's password when the keychain cannot give it.

use crate::store::profiles::Profile;

/// Names the modal so its state survives across frames.
const MODAL: &str = "password-prompt";

/// Tells the user why the app asks and that nothing is saved: the keychain failed.
pub(crate) const NO_KEYCHAIN: &str = "Not stored: no keychain on this system";

/// Tells the user why the app asks and that nothing is saved: passwords are kept for the session.
pub(crate) const SESSION_ONLY: &str = "Kept in memory for this session only";

/// The start of the checkbox label that saves the password; the store's name follows.
pub(crate) const SAVE_IN: &str = "Save in";

/// The label of the default button, which Enter presses.
pub(crate) const CONNECT: &str = "Connect";

/// The label of the button that leaves the profile unconnected, which Esc presses.
pub(crate) const CANCEL: &str = "Cancel";

/// What the user did with the prompt in this frame.
pub(crate) enum PromptAction {
    /// Enter or Connect: connect with this password; true when it is to be saved in the store.
    Connect(String, bool),
    /// Esc or Cancel: leave the profile unconnected.
    Cancel,
}

/// The password question of one profile and what has been typed so far.
pub(crate) struct PasswordPrompt {
    /// The profile that wants to connect.
    pub(crate) profile: Profile,
    /// The password typed so far.
    input: String,
    /// Why the app asks: [`NO_KEYCHAIN`] or [`SESSION_ONLY`].
    note: &'static str,
    /// The name of the store the password can be saved in; None when there is none to offer.
    store: Option<&'static str>,
    /// Whether the password is saved in `store` once the connection opened.
    save: bool,
}

impl PasswordPrompt {
    /// A prompt for `profile` with nothing typed, saying `note` on why it asks and offering to save
    /// the password in `store`, checked.
    pub(crate) fn new(profile: Profile, note: &'static str, store: Option<&'static str>) -> Self {
        Self {
            profile,
            input: String::new(),
            note,
            store,
            save: true,
        }
    }

    /// Draws the modal; the answer once the user pressed Enter, Esc or a button.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> Option<PromptAction> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| {
            ui.heading(format!("Password for {}", self.profile.name));
            ui.label(self.note);
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .password(true)
                    .desired_width(260.0),
            );
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if !field.has_focus() && !enter {
                field.request_focus();
            }
            if let Some(store) = self.store {
                ui.checkbox(&mut self.save, format!("{SAVE_IN} {store}"));
            }
            let mut connect = enter;
            let mut cancel = false;
            ui.horizontal(|ui| {
                connect |= ui.button(CONNECT).clicked();
                cancel = ui.button(CANCEL).clicked();
            });
            (connect, cancel)
        });
        match modal.inner {
            (true, _) => Some(PromptAction::Connect(
                std::mem::take(&mut self.input),
                self.store.is_some() && self.save,
            )),
            (false, true) => Some(PromptAction::Cancel),
            (false, false) => modal.should_close().then_some(PromptAction::Cancel),
        }
    }
}
