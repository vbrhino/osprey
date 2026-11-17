//! Schema compare: the window's reads go to the DB threads of the two connections it compares.

use super::{App, link_id};
use crate::db::protocol::Command;
use crate::ui::link::Backend;
use crate::ui::schema_compare::Connection;

/// Entry of the File menu that opens the schema compare window.
pub(super) const COMPARE_SCHEMAS: &str = "Compare schemas…";

/// What a side says when the connection it reads from closed before the read went out.
const NOT_CONNECTED: &str = "not connected";

impl App {
    /// Opens the compare window, its empty sides pointing at the connection and database of the tab
    /// on screen.
    pub(super) fn open_schema_compare(&mut self) {
        let profile_id = self.sync_active_tab();
        let database = self.current_database().unwrap_or_default();
        self.schema_compare.open_on(profile_id, &database);
    }

    /// Draws the compare window and sends the reads it asks for to the DB threads of its sides.
    /// While the window is closed nothing of the connections is read for it: a frame of an idle app
    /// copies nothing per open connection.
    pub(super) fn show_schema_compare(&mut self, ctx: &egui::Context) {
        if !self.schema_compare.shown() {
            return;
        }
        let connections: Vec<Connection> = self
            .links
            .iter()
            .filter(|link| matches!(link.backend, Backend::Sql(_)))
            .map(|link| Connection {
                profile_id: link_id(link),
                name: link.profile.name.clone(),
                databases: link.tree.databases(),
            })
            .collect();
        let Some(asks) = self.schema_compare.show(ctx, &connections) else {
            return;
        };
        for ask in asks {
            if connections
                .iter()
                .any(|connection| connection.profile_id == ask.profile_id)
            {
                self.send_to(
                    ask.profile_id,
                    Command::ReadSchema {
                        request_id: ask.request_id,
                        database: ask.database,
                    },
                );
            } else {
                self.schema_compare
                    .file(ask.request_id, Err(NOT_CONNECTED.to_owned()));
            }
        }
    }
}
