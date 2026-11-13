//! The modal that asks for a profile's password when the keychain cannot give it.

use crate::store::profiles::Profile;

/// Names the modal so its state survives across frames.
const MODAL: &str = "password-prompt";

/// Tells the user why the app asks and that nothing is saved: the keychain failed.
pub(crate) const NO_KEYCHAIN: &str = "Not stored: no keychain on this system";

/// Tells the user why the app asks and that nothing is saved: passwords are kept for the session.
pub(crate) const SESSION_ONLY: &str = "Kept in memory for this session only";

/// What the user did with the prompt in this frame.
pub(crate) enum PromptAction {
    /// Enter: connect with this password.
    Connect(String),
    /// Esc: leave the profile unconnected.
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
}

impl PasswordPrompt {
    /// A prompt for `profile` with nothing typed, saying `note` on why it asks.
    pub(crate) fn new(profile: Profile, note: &'static str) -> Self {
        Self {
            profile,
            input: String::new(),
            note,
        }
    }

    /// Draws the modal; the answer once the user pressed Enter or Esc.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> Option<PromptAction> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| {
            ui.heading(format!("Password for {}", self.profile.name));
            ui.label(self.note);
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .password(true)
                    .desired_width(260.0),
            );
            field.request_focus();
            field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
        });
        if modal.inner {
            return Some(PromptAction::Connect(std::mem::take(&mut self.input)));
        }
        modal.should_close().then_some(PromptAction::Cancel)
    }
}
