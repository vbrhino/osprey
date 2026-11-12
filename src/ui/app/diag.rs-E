//! The diagnostic library in the window: the scripts the palette lists, the tab a chosen one opens
//! and runs in, and the permission a refused one names.

use super::App;
use crate::db::protocol::Event;
use crate::diag;

/// What the status line says when a chosen script is gone from the user's directory.
pub(super) const DIAGNOSTIC_GONE: &str = "the diagnostic script is no longer there";

impl App {
    /// The titles of the diagnostic scripts of the engine the tab on screen runs on, read from disk
    /// now so a script the user just dropped is listed; none for a tab bound to no connection.
    pub(super) fn diagnostic_titles(&mut self) -> Vec<String> {
        if self.sync_active_tab().is_none() {
            return Vec::new();
        }
        diag::load(self.tab_kind(), self.diagnostics_dir.as_deref())
            .into_iter()
            .map(|script| script.title)
            .collect()
    }

    /// Opens the diagnostic script titled `title` in a new tab bound to the connection of the tab
    /// on screen, titled after the script, and runs it through the normal run gate.
    pub(super) fn open_diagnostic(&mut self, title: &str) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        let Some(script) = diag::load(self.tab_kind(), self.diagnostics_dir.as_deref())
            .into_iter()
            .find(|script| script.title == title)
        else {
            self.run_error = Some(DIAGNOSTIC_GONE.to_owned());
            return;
        };
        self.tabs.add_for(Some(profile_id));
        let tab = self.tabs.active();
        tab.title = script.title;
        tab.editor.set_text(script.text.clone());
        self.run(script.text);
    }

    /// `event`, with a failed run of a script whose header names what it needs saying so in front
    /// of a permission refusal.
    pub(super) fn explain_failure(&mut self, profile_id: i64, event: Event) -> Event {
        let Event::QueryFailed { query_id, message } = event else {
            return event;
        };
        let kind = self.kind(profile_id);
        let needs = self
            .tabs
            .running(profile_id, query_id)
            .and_then(|tab| diag::parse(&tab.editor.text, "", kind))
            .and_then(|script| script.needs);
        Event::QueryFailed {
            query_id,
            message: diag::explain_failure(&message, needs.as_deref()),
        }
    }
}
