//! "Explain with AI" on a plan: the prompt is shown before anything is sent.

use crate::ai::plan::plan_summary;
use crate::ai::tasks::{Task, prompt};
use crate::model::plan::Plan;

use super::{App, Side};

/// Button below a plan that prepares its prompt for the AI.
pub(super) const EXPLAIN_WITH_AI: &str = "Explain with AI";

/// Title of the window that shows the prompt before it is sent.
pub(super) const PROMPT_TITLE: &str = "AI prompt";

/// Button of the prompt window that sends it.
pub(super) const SEND: &str = "Send";

/// Button of the prompt window that drops it.
pub(super) const DISCARD: &str = "Cancel";

/// What the provider is asked about a plan.
const EXPLAIN_PLAN: &str = "Explain this execution plan in plain words: what makes the query slow \
                            and the most likely fix. Base it on the summary below only.";

/// A prompt waiting for the user's go: the whole text and the provider that would get it.
pub(super) struct PlanPrompt {
    /// The prompt as the provider would read it.
    pub(super) text: String,
    /// The provider it goes to.
    pub(super) provider_id: i64,
    /// Name of that provider, for the window.
    pub(super) provider_name: String,
    /// Whether that provider runs on this machine.
    pub(super) local: bool,
}

impl App {
    /// Prepares the prompt that explains `plan`; nothing is sent until the user confirms in the
    /// window it opens.
    pub(super) fn explain_plan_with_ai(&mut self, plan: &Plan) {
        let Some(provider) = self.default_provider() else {
            return;
        };
        let Some(provider_id) = provider.id else {
            return;
        };
        let task = Task::Ask(format!("{EXPLAIN_PLAN}\n\n{}", plan_summary(plan)));
        self.plan_prompt = Some(PlanPrompt {
            text: prompt(&task, &self.plan_context(&provider)),
            provider_id,
            provider_name: provider.name,
            local: provider.local,
        });
    }

    /// The window with the prompt of a plan and its Send and Cancel buttons.
    pub(super) fn show_plan_prompt(&mut self, ctx: &egui::Context) {
        let Some(waiting) = &self.plan_prompt else {
            return;
        };
        let mut text = waiting.text.as_str();
        let mut send = false;
        let mut discard = false;
        egui::Window::new(PROMPT_TITLE).show(ctx, |ui| {
            ui.label(format!(
                "To {} ({})",
                waiting.provider_name,
                if waiting.local { "local" } else { "remote" }
            ));
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
            ui.horizontal(|ui| {
                send = ui.button(SEND).clicked();
                discard = ui.button(DISCARD).clicked();
            });
        });
        if send {
            self.send_plan_prompt();
        } else if discard {
            self.plan_prompt = None;
        }
    }

    /// Sends the waiting prompt to its provider, if the profile still allows that provider, and
    /// brings the AI panel to the front to follow the answer.
    pub(super) fn send_plan_prompt(&mut self) {
        let Some(waiting) = self.plan_prompt.take() else {
            return;
        };
        let Some(provider) = self.permitted_provider(waiting.provider_id) else {
            return;
        };
        self.start_ai_request(provider, waiting.text);
        self.side = Side::Ai;
    }
}
