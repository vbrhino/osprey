//! The modal that asks for a profile's password when the keychain cannot give it.

use crate::store::profiles::Profile;

/// Names the modal so its state survives across frames.
const MODAL: &str = "password-prompt";

/// Tells the user why the app asks and that nothing is saved.
const NOTE: &str = "Not stored: no keychain on this system";

/// What the user did with the prompt in this frame.
#[derive(PartialEq)]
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
}

impl PasswordPrompt {
    /// A prompt for `profile` with nothing typed.
    pub(crate) fn new(profile: Profile) -> Self {
        Self {
            profile,
            input: String::new(),
        }
    }

    /// Draws the modal; the answer once the user pressed Enter or Esc.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> Option<PromptAction> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| {
            ui.heading(format!("Password for {}", self.profile.name));
            ui.label(NOTE);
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
