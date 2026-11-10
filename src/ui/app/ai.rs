//! The AI request: the context it carries, the provider it may use, and what its answer does.

use crate::ai::context::{AiContext, ContextInput, build};
use crate::ai::runner::AiCommand;
use crate::ai::tasks::{Task, prompt};
use crate::store::ai::AiProvider;
use crate::store::db::Store;
use crate::ui::ai_panel::AiAction;
use crate::ui::session::Status;
use crate::ui::settings::SettingsAction;

use super::{App, objects_of};

/// What the status line says about a profile that only allows AI commands running on this machine.
pub(super) const LOCAL_ONLY: &str = "this profile only allows an AI command that runs here";

/// What the status line says about a request for a provider the store no longer holds.
pub(super) const PROVIDER_GONE: &str = "that AI provider is not configured";

/// What the status line says when the AI thread is gone.
pub(super) const AI_THREAD_STOPPED: &str = "the AI thread stopped";

impl App {
    /// The AI panel: the providers this profile may ask, and whether the session has an error for
    /// `Fix error` to answer; what the panel asks for is carried out against the AI thread, the
    /// buffer and the run gate.
    pub(super) fn show_ai_panel(&mut self, ui: &mut egui::Ui) {
        let local_only = self
            .connected
            .as_ref()
            .is_some_and(|profile| profile.ai_local_only);
        let providers = allowed_providers(&self.ai_providers, local_only);
        let has_error = self.last_error().is_some();
        if let Some(action) = self.ai_panel.show(ui, &providers, has_error) {
            self.apply_ai_action(action);
        }
    }

    /// Carries out what the AI panel asked for: a request goes to the AI thread, `Cancel` stops the
    /// one being followed, and the SQL of an answer goes to the buffer or through the run gate.
    pub(super) fn apply_ai_action(&mut self, action: AiAction) {
        match action {
            AiAction::Request {
                task,
                include_rows,
                provider_id,
            } => self.ask_ai(task, include_rows, provider_id),
            AiAction::Cancel => self.send_ai(AiCommand::Cancel),
            AiAction::Insert(sql) => self.insert_at_cursor(&sql),
            AiAction::Replace(sql) => self.tabs.active().editor.set_text(sql),
            AiAction::Run(sql) => {
                self.tabs.active().editor.set_text(sql.clone());
                self.run(sql);
            }
        }
    }

    /// Asks `provider_id` to do `task` for the tab on screen. A provider the profile may not use is
    /// refused before a context is read or a command started, so nothing of this session reaches it.
    pub(super) fn ask_ai(&mut self, task: Task, include_rows: bool, provider_id: i64) {
        let local_only = self
            .connected
            .as_ref()
            .is_some_and(|profile| profile.ai_local_only);
        let Some(provider) = self
            .ai_providers
            .iter()
            .find(|provider| provider.id == Some(provider_id))
        else {
            self.ai_error = Some(PROVIDER_GONE.to_owned());
            return;
        };
        if local_only && !provider.local {
            self.ai_error = Some(LOCAL_ONLY.to_owned());
            return;
        }
        let provider = provider.clone();
        let context = self.ai_context(include_rows);
        let prompt = prompt(&task, &context);
        self.ai_request_id += 1;
        let request_id = self.ai_request_id;
        self.ai_panel.started(request_id);
        self.ai_error = None;
        self.send_ai(AiCommand::Run {
            request_id,
            provider,
            prompt,
        });
    }

    /// Sends `command` to the AI thread; a closed channel means that thread stopped, which is said
    /// in the status line because the panel would otherwise keep following a request that will
    /// never be answered.
    fn send_ai(&mut self, command: AiCommand) {
        if self.ai.commands.send(command).is_err() {
            self.ai_error = Some(AI_THREAD_STOPPED.to_owned());
        }
    }

    /// The context of the tab on screen: its SQL and the selection in it, the error the session
    /// holds, its first result set, and the objects of the database queries run in that its SQL
    /// names.
    fn ai_context(&mut self, include_rows: bool) -> AiContext {
        let environment = self.connected.as_ref().map(|profile| profile.environment);
        let read_only = self
            .connected
            .as_ref()
            .is_some_and(|profile| profile.cfg.read_only);
        let catalog = &self.catalog;
        let context = self.session.context.as_ref();
        let selection = self.editor_selection.as_deref();
        let last_error = match &self.session.status {
            Status::Failed(message) => Some(message.as_str()),
            _ => None,
        };
        let tab = self.tabs.active();
        build(&ContextInput {
            database: context,
            environment,
            read_only,
            sql: &tab.editor.text,
            selection,
            last_error,
            catalog: objects_of(catalog, context),
            result: tab.sets.first(),
            include_rows,
        })
    }

    /// The error an AI request is told about and `Fix error` can answer: why the last query failed.
    fn last_error(&self) -> Option<&str> {
        match &self.session.status {
            Status::Failed(message) => Some(message),
            _ => None,
        }
    }

    /// The settings window, and what it asked the store to do.
    pub(super) fn show_settings(&mut self, ui: &egui::Ui) {
        let action = self.settings.show(ui.ctx(), &mut self.settings_open);
        if let Some(action) = action {
            self.apply_settings_action(action);
        }
    }

    /// Writes what the settings window asked to the store, then shows the window and the panel what
    /// the store took; a store that refuses says so in the status line.
    pub(super) fn apply_settings_action(&mut self, action: SettingsAction) {
        let written = match (self.store.as_ref(), &action) {
            (Some(store), SettingsAction::Save(provider)) => {
                Some(store.save_ai_provider(provider).map(|_| ()))
            }
            (Some(store), SettingsAction::Delete(id)) => Some(store.delete_ai_provider(*id)),
            (None, _) => None,
        };
        self.reload_ai_providers();
        if let Some(Err(error)) = written {
            self.ai_error = Some(format!("the AI provider is not saved: {error}"));
        }
    }

    /// Reads the configured providers back into the settings window and the panel's list; a store
    /// that cannot be read says so in the status line.
    pub(super) fn reload_ai_providers(&mut self) {
        match self.store.as_ref().map(Store::ai_providers) {
            Some(Ok(providers)) => {
                self.settings.set_providers(providers.clone());
                self.ai_providers = providers;
                self.ai_error = None;
            }
            Some(Err(error)) => {
                self.ai_error = Some(format!("AI providers are not shown: {error}"));
            }
            None => {}
        }
    }
}

/// The providers this profile may ask: only the ones that run on this machine when the profile
/// says so, in the order the store lists them.
fn allowed_providers(providers: &[AiProvider], local_only: bool) -> Vec<&AiProvider> {
    providers
        .iter()
        .filter(|provider| !local_only || provider.local)
        .collect()
}
