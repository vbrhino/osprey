//! Ending a session from the Activity result: the menu entry, the question that names the session,
//! and the `KILL` that goes through the run gate.

use crate::engine::Kind;
use crate::model::result::ResultSet;
use crate::ui::grid::GridLink;
use crate::ui::run_gate::ConfirmKind;
use crate::ui::tabs::Tab;

use super::follow::follows_of;
use super::{App, Asked, ResultsTab, set_of};

/// The cell-menu entry of a row of the Activity result.
pub(super) const KILL_SESSION: &str = "Kill session…";

/// What the status line says about the session the app itself runs on.
pub(super) const OWN_SESSION: &str = "the app never kills its own session";

/// What the status line says about a kill asked on a read-only connection without the override.
pub(super) const KILL_NEEDS_OVERRIDE: &str =
    "this connection is read-only: tick the write override to kill a session";

/// Characters of the statement the question shows.
const SHOWN_STATEMENT: usize = 400;

/// The index of column `name` of `set`.
fn column(set: &ResultSet, name: &str) -> Option<usize> {
    set.columns()
        .iter()
        .position(|column| column.name.eq_ignore_ascii_case(name))
}

/// The entry for a set that lists sessions: it has the `session` and `is_me` columns of the
/// Activity script. It sits in the menu of the `session` cell of every row but the app's own.
pub(super) fn kill_link(set: &ResultSet) -> Option<GridLink> {
    let me = column(set, "is_me")?;
    Some(GridLink {
        cols: vec![column(set, "session")?],
        label: KILL_SESSION.to_owned(),
        skip: (0..set.row_count())
            .filter(|&row| set.cell(row, me).is_some_and(|cell| cell.trim() == "1"))
            .collect(),
    })
}

/// The cell-menu entries of the set in `slot` of `tab`: the foreign-key entries of a table tab,
/// then the kill entry of an Activity result.
pub(super) fn grid_links(tab: &Tab, slot: ResultsTab, set: &ResultSet) -> Vec<GridLink> {
    let mut links = follows_of(tab, slot, set).grid;
    links.extend(kill_link(set));
    links
}

/// A session of the Activity result as the question names it.
struct Target {
    id: u32,
    own: bool,
    reason: String,
}

/// The session on source `row` of `set`; `None` when the row carries no session id.
fn target_of(set: &ResultSet, row: usize) -> Option<Target> {
    let cell = |name: &str| column(set, name).and_then(|col| set.cell(row, col));
    let id = cell("session")?.trim().parse().ok()?;
    let own = cell("is_me").is_some_and(|me| me.trim() == "1");
    let statement: String = cell("statement_text")
        .unwrap_or("(none running)")
        .chars()
        .take(SHOWN_STATEMENT)
        .collect();
    let reason = format!(
        "Session {id} · login {} · host {} · open transactions {}\n{statement}",
        cell("login").unwrap_or("?"),
        cell("host").unwrap_or("?"),
        cell("open_tx").unwrap_or("?"),
    );
    Some(Target { id, own, reason })
}

impl App {
    /// Whether entry `link` of the cell menu of the set in `slot` is `Kill session…`.
    pub(super) fn is_kill_entry(&mut self, slot: ResultsTab, link: usize) -> bool {
        let tab = self.tabs.active();
        set_of(tab, slot).is_some_and(|set| {
            grid_links(tab, slot, set)
                .get(link)
                .is_some_and(|entry| entry.label == KILL_SESSION)
        })
    }

    /// A click on `Kill session…` on source row `row` of the set in `slot`: asks first, naming the
    /// session, its login, host, open transactions and statement. The app's own session is
    /// refused, and so is a read-only connection without the single-use override.
    pub(super) fn kill_session(&mut self, slot: ResultsTab, row: usize) {
        let tab = self.tabs.active();
        let (Some(profile_id), Some(set)) = (tab.profile_id, set_of(tab, slot)) else {
            return;
        };
        let Some(target) = target_of(set, row) else {
            return;
        };
        if self.kind(profile_id) != Kind::Mssql || self.blocked(profile_id) {
            return;
        }
        if target.own {
            self.run_error = Some(OWN_SESSION.to_owned());
            return;
        }
        if self.refused_while_running(profile_id) {
            return;
        }
        let read_only = self.read_only(profile_id);
        if read_only && !self.override_on(profile_id) {
            self.run_error = Some(KILL_NEEDS_OVERRIDE.to_owned());
            return;
        }
        let kind = if read_only {
            ConfirmKind::Override
        } else {
            ConfirmKind::Write
        };
        let database = self.current_database().unwrap_or_default();
        self.ask(
            profile_id,
            format!("KILL {}", target.id),
            (kind, target.reason, database),
            Asked::Kill,
        );
    }

    /// Runs the confirmed `kill` in a tab of its own, so a refusal of the server is shown as it
    /// came and the Activity result stays where it is.
    pub(super) fn send_kill(&mut self, profile_id: i64, kill: String, allow_write: bool) {
        self.tabs.add_for(Some(profile_id));
        let tab = self.tabs.active();
        tab.title = kill.clone();
        tab.editor.set_text(kill.clone());
        self.send_run(profile_id, kill, allow_write);
    }
}
