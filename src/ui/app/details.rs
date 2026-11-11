//! The details view of a table tab: asked for once, filed under the tab that asked.

use super::App;
use crate::db::protocol::Command;
use crate::ui::details_view::Details;

impl App {
    /// Asks the DB thread for the details of the table the active tab browses, unless the tab
    /// already has them, is waiting for them or was told they failed; a click on the Details tab
    /// forgets a failure, so the next frame asks again.
    pub(super) fn load_details(&mut self) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(table)) = (tab.profile_id, tab.table.as_ref()) else {
            return;
        };
        if matches!(
            tab.details,
            Some(Details::Loading(_) | Details::Ready(_) | Details::Failed(_))
        ) {
            return;
        }
        let (database, schema, table) = (
            table.database.clone(),
            table.schema.clone(),
            table.table.clone(),
        );
        self.details_id += 1;
        let request_id = self.details_id;
        self.tabs.active().details = Some(Details::Loading(request_id));
        self.send_to(
            profile_id,
            Command::TableDetails {
                request_id,
                database,
                schema,
                table,
            },
        );
    }

    /// Files an answer under the tab that asked for it; the answer to a tab since closed, or to a
    /// request since replaced, is dropped.
    pub(super) fn file_details(&mut self, request_id: u64, details: Details) {
        if let Some(tab) = self.tabs.awaiting_details(request_id) {
            tab.details = Some(details);
        }
    }
}
