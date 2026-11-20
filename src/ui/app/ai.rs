//! The AI request: the context it carries, the provider it may use, and what its answer does.

use crate::ai::context::{AiContext, ContextInput, build};
use crate::ai::runner::AiCommand;
use crate::ai::tasks::{Task, prompt};
use crate::store::ai::AiProvider;
use crate::store::db::Store;
use crate::ui::ai_panel::AiAction;
use crate::ui::session::Status;
use crate::ui::settings::SettingsAction;
use crate::ui::unlock::ChangeMaster;

use super::{App, chars_between, link_id, objects_of};

/// What the status line says about a profile that only allows AI commands running on this machine.
pub(super) const LOCAL_ONLY: &str = "this profile only allows an AI command that runs here";

/// What the status line says about a request for a provider the store no longer holds.
pub(super) const PROVIDER_GONE: &str = "that AI provider is not configured";

/// What the status line says when the AI thread is gone.
pub(super) const AI_THREAD_STOPPED: &str = "the AI thread stopped";

/// What the AI panel says for a tab on a Redis connection: the AI works on SQL.
pub(super) const NO_AI_FOR_REDIS: &str = "the AI works on SQL, not on Redis commands";

impl App {
    /// The AI panel: the providers this profile may ask, and whether the tab on screen has an
    /// error for `Fix error` to answer; what the panel asks for is carried out against the AI
    /// thread, the buffer and the run gate. A tab of an engine without AI has none to ask.
    pub(super) fn show_ai_panel(&mut self, ui: &mut egui::Ui) {
        if !self.tab_caps().ai {
            ui.weak(NO_AI_FOR_REDIS);
            return;
        }
        let has_error = failure(&self.tabs.active().status).is_some();
        let local_only = self.ai_local_only();
        let providers = allowed_providers(&self.ai_providers, local_only);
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
            AiAction::Cancel => {
                self.send_ai(AiCommand::Cancel);
            }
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
        let Some(provider) = self.permitted_provider(provider_id) else {
            return;
        };
        let context = self.ai_context(include_rows, &provider);
        let prompt = prompt(&task, &context);
        self.start_ai_request(provider, prompt);
    }

    /// The provider `provider_id` when the store holds it and the profile may use it; otherwise
    /// None, with the reason in the status line.
    pub(super) fn permitted_provider(&mut self, provider_id: i64) -> Option<AiProvider> {
        let local_only = self.ai_local_only();
        let provider = self
            .ai_providers
            .iter()
            .find(|provider| provider.id == Some(provider_id));
        let Some(provider) = provider else {
            self.ai_error = Some(PROVIDER_GONE.to_owned());
            return None;
        };
        if local_only && !provider.local {
            self.ai_error = Some(LOCAL_ONLY.to_owned());
            return None;
        }
        Some(provider.clone())
    }

    /// Sends `prompt` to `provider` as the request the panel follows from now on.
    pub(super) fn start_ai_request(&mut self, provider: AiProvider, prompt: String) {
        self.ai_request_id += 1;
        let request_id = self.ai_request_id;
        let sent = self.send_ai(AiCommand::Run {
            request_id,
            provider,
            prompt,
        });
        if !sent {
            return;
        }
        self.ai_panel.started(request_id);
        self.ai_error = None;
    }

    /// The provider a request from outside the panel goes to: the default of the ones this profile
    /// may ask, else the first of them; None, with the reason in the status line, when there is none.
    pub(super) fn default_provider(&mut self) -> Option<AiProvider> {
        let local_only = self.ai_local_only();
        let providers = allowed_providers(&self.ai_providers, local_only);
        let chosen = providers
            .iter()
            .find(|provider| provider.is_default)
            .or(providers.first())
            .map(|provider| (*provider).clone());
        if chosen.is_none() {
            self.ai_error = Some(
                if self.ai_providers.is_empty() {
                    PROVIDER_GONE
                } else {
                    LOCAL_ONLY
                }
                .to_owned(),
            );
        }
        chosen
    }

    /// The context of a plan: where it ran and whether that connection is read-only, nothing of the
    /// editor, the last error or the results.
    pub(super) fn plan_context(&self, provider: &AiProvider) -> AiContext {
        let link = self
            .links
            .iter()
            .find(|link| Some(link_id(link)) == self.active);
        build(&ContextInput {
            database: link.and_then(|link| link.session.context.as_ref()),
            environment: link.map(|link| link.profile.environment),
            read_only: link.is_some_and(|link| link.profile.cfg.read_only),
            sql: "",
            selection: None,
            last_error: None,
            catalog: &[],
            result: None,
            include_rows: false,
            share_server: provider.share_server,
            share_error: false,
        })
    }

    /// Sends `command` to the AI thread; false when that thread is gone, said in the status line
    /// because the panel would otherwise follow a request that is never answered.
    fn send_ai(&mut self, command: AiCommand) -> bool {
        if self.ai.commands.send(command).is_err() {
            self.ai_error = Some(AI_THREAD_STOPPED.to_owned());
            return false;
        }
        true
    }

    /// Whether the stored profile of the tab on screen only allows AI providers that run on this
    /// machine: the rule behind both what the panel may list and what a request may use. It holds
    /// after the connection closed, because the tab keeps its results; a tab without a stored
    /// profile counts as local-only.
    fn ai_local_only(&mut self) -> bool {
        let profile_id = self.tabs.active().profile_id;
        profile_id
            .and_then(|id| self.profiles.iter().find(|profile| profile.id == Some(id)))
            .is_none_or(|profile| profile.ai_local_only)
    }

    /// The context of the tab on screen: its SQL and the selection in it, why its last query
    /// failed, its first result set, and the objects of the database its connection runs in that
    /// its SQL names. `provider` decides whether the server name and the error text are in it.
    fn ai_context(&mut self, include_rows: bool, provider: &AiProvider) -> AiContext {
        let link = self
            .links
            .iter()
            .find(|link| Some(link_id(link)) == self.active);
        let (environment, read_only) = link.map_or((None, false), |link| {
            (Some(link.profile.environment), link.profile.cfg.read_only)
        });
        let database = link.and_then(|link| link.session.context.as_ref());
        let catalog = match link {
            Some(link) => objects_of(&link.catalog, link.session.context.as_ref()),
            None => &[][..],
        };
        let selected = self.editor_selection;
        let tab = self.tabs.active();
        build(&ContextInput {
            database,
            environment,
            read_only,
            sql: &tab.editor.text,
            selection: selected.map(|(from, to)| chars_between(&tab.editor.text, from, to)),
            last_error: failure(&tab.status),
            catalog,
            result: tab.sets.first().map(std::sync::Arc::as_ref),
            include_rows,
            share_server: provider.share_server,
            share_error: provider.share_error,
        })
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
        match action {
            SettingsAction::PasswordStorage => {
                self.open_welcome();
                return;
            }
            SettingsAction::ChangeMasterPassword => {
                self.secrets.change_master = Some(ChangeMaster::new());
                return;
            }
            _ => {}
        }
        let written = match (self.store.as_ref(), &action) {
            (Some(store), SettingsAction::Save(provider)) => {
                Some(store.save_ai_provider(provider).map(|_| ()))
            }
            (Some(store), SettingsAction::Delete(id)) => Some(store.delete_ai_provider(*id)),
            (Some(store), SettingsAction::HistoryRetention(days)) => {
                Some(store.set_history_retention_days(*days))
            }
            (Some(store), SettingsAction::RowLimit(rows)) => Some(store.set_row_limit(*rows)),
            (Some(store), SettingsAction::SlowRows(rows)) => Some(store.set_slow_rows(*rows)),
            (Some(store), SettingsAction::Snippets(snippets)) => Some(store.set_snippets(snippets)),
            (_, SettingsAction::PasswordStorage | SettingsAction::ChangeMasterPassword)
            | (None, _) => None,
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

/// Why `status` says the query of a tab failed: the error an AI request is told about and
/// `Fix error` can answer.
fn failure(status: &Status) -> Option<&str> {
    match status {
        Status::Failed(message) => Some(message),
        _ => None,
    }
}
