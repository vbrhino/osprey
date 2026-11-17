//! One open connection: the profile it was made from, the thread behind it, and everything that
//! belongs to it while it is open.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;

use crate::conn::config::{ConnConfig, DbKey};
use crate::db::catalog::CatalogObject;
use crate::db::protocol::{Command, Event};
use crate::db::worker::WorkerHandle;
use crate::engine::Kind;
use crate::engine::health::Health;
use crate::es::protocol::{EsCommand, EsConfig};
use crate::es::worker::EsHandle;
use crate::kv::protocol::{KvCommand, KvConfig};
use crate::kv::worker::KvHandle;
use crate::pulsar::protocol::{PulsarCommand, PulsarConfig};
use crate::pulsar::schema::Schema;
use crate::pulsar::worker::PulsarHandle;
use crate::sql::lex::{TokenKind, tokenize};
use crate::store::favorites::{SchemaMark, TableRef};
use crate::store::profiles::Profile;
use crate::store::recents::RecentObject;
use crate::ui::session::Session;
use crate::ui::tree::Tree;

/// The thread an open connection runs on.
pub enum Backend {
    /// A SQL Server connection, on its DB thread.
    Sql(WorkerHandle),
    /// A Redis connection, on its Redis thread.
    Kv(KvHandle),
    /// An Elasticsearch connection, on its Elasticsearch thread.
    Es(EsHandle),
    /// A Pulsar connection, on its Pulsar thread.
    Pulsar(PulsarHandle),
}

/// Why a connection could not be asked to open: the engine's own words for a config it cannot use.
#[derive(Debug, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl Backend {
    /// The engine this thread runs.
    pub fn kind(&self) -> Kind {
        match self {
            Backend::Sql(_) => Kind::Mssql,
            Backend::Kv(_) => Kind::Redis,
            Backend::Es(_) => Kind::Elastic,
            Backend::Pulsar(_) => Kind::Pulsar,
        }
    }

    /// The channel the app reads this thread's events from.
    pub fn events(&self) -> &Receiver<Event> {
        match self {
            Backend::Sql(handle) => &handle.events,
            Backend::Kv(handle) => &handle.events,
            Backend::Es(handle) => &handle.events,
            Backend::Pulsar(handle) => &handle.events,
        }
    }

    /// The flag the app sets to stop the query this thread is running.
    pub fn cancel_flag(&self) -> &Arc<AtomicBool> {
        match self {
            Backend::Sql(handle) => &handle.cancel,
            Backend::Kv(handle) => &handle.cancel,
            Backend::Es(handle) => &handle.cancel,
            Backend::Pulsar(handle) => &handle.cancel,
        }
    }

    /// Asks the thread to open the connection `cfg` describes; a config the engine cannot use
    /// (a Redis database index it cannot have) or a thread that has stopped comes back as the
    /// connect failure text.
    pub fn connect(&self, cfg: ConnConfig) -> Result<(), Unsupported> {
        let stopped = || Unsupported("the connection thread stopped".to_owned());
        match self {
            Backend::Sql(handle) => handle
                .commands
                .send(Command::Connect(cfg))
                .map_err(|_| stopped()),
            Backend::Kv(handle) => {
                let config = KvConfig::from_conn(&cfg).map_err(Unsupported)?;
                handle
                    .commands
                    .send(KvCommand::Connect(config))
                    .map_err(|_| stopped())
            }
            Backend::Es(handle) => handle
                .commands
                .send(EsCommand::Connect(EsConfig::from_conn(&cfg)))
                .map_err(|_| stopped()),
            Backend::Pulsar(handle) => handle
                .commands
                .send(PulsarCommand::Connect(PulsarConfig::from_conn(&cfg)))
                .map_err(|_| stopped()),
        }
    }

    /// Runs `script` as one query under `query_id`; false when the thread has stopped. A Pulsar
    /// thread takes no write override: every request it sends goes through the read-only list.
    pub fn execute(
        &self,
        query_id: u64,
        script: String,
        allow_write: bool,
        statistics: bool,
    ) -> bool {
        match self {
            Backend::Sql(handle) => handle
                .commands
                .send(Command::Execute {
                    query_id,
                    sql: script,
                    allow_write,
                    statistics,
                })
                .is_ok(),
            Backend::Kv(handle) => handle
                .commands
                .send(KvCommand::Execute {
                    query_id,
                    script,
                    allow_write,
                })
                .is_ok(),
            Backend::Es(handle) => handle
                .commands
                .send(EsCommand::Execute {
                    query_id,
                    script,
                    allow_write,
                })
                .is_ok(),
            Backend::Pulsar(handle) => handle
                .commands
                .send(PulsarCommand::Execute { query_id, script })
                .is_ok(),
        }
    }

    /// Asks the thread for the health of its server; false when the thread has stopped or reports
    /// no health figures, which leaves the bar without them.
    pub fn health(&self) -> bool {
        match self {
            Backend::Sql(handle) => handle.commands.send(Command::Health).is_ok(),
            Backend::Kv(handle) => handle.commands.send(KvCommand::Health).is_ok(),
            Backend::Es(handle) => handle.commands.send(EsCommand::Health).is_ok(),
            Backend::Pulsar(_) => false,
        }
    }

    /// Asks the thread to close its connection.
    pub fn disconnect(&self) {
        match self {
            Backend::Sql(handle) => {
                let _ = handle.commands.send(Command::Disconnect);
            }
            Backend::Kv(handle) => {
                let _ = handle.commands.send(KvCommand::Disconnect);
            }
            Backend::Es(handle) => {
                let _ = handle.commands.send(EsCommand::Disconnect);
            }
            Backend::Pulsar(handle) => {
                let _ = handle.commands.send(PulsarCommand::Disconnect);
            }
        }
    }

    /// Asks the thread to end.
    pub fn shutdown(&self) {
        match self {
            Backend::Sql(handle) => {
                let _ = handle.commands.send(Command::Shutdown);
            }
            Backend::Kv(handle) => {
                let _ = handle.commands.send(KvCommand::Shutdown);
            }
            Backend::Es(handle) => {
                let _ = handle.commands.send(EsCommand::Shutdown);
            }
            Backend::Pulsar(handle) => {
                let _ = handle.commands.send(PulsarCommand::Shutdown);
            }
        }
    }
}

/// Where the health polling of one connection stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealthPoll {
    /// The egui time the last request went out; None until the connection reports itself.
    pub asked_at: Option<f64>,
    /// A request the thread has not answered yet.
    pub pending: bool,
    /// The last request failed: the figures on the link are stale.
    pub failed: bool,
}

/// Everything the app holds for one open connection.
pub struct Link {
    /// The profile the connection was made from, kept without its password. A link exists only
    /// while its profile is open, so the profile it was made from is always known; a profile the
    /// store has no row for yet carries no id.
    pub profile: Profile,
    /// The thread the connection runs on.
    pub backend: Backend,
    /// State of the connection and the query it last started.
    pub session: Session,
    /// The tree of the connected server, of the kind its engine browses in.
    pub tree: Tree,
    /// Starred tables by database, as the store holds them for this server.
    pub favorites: BTreeMap<String, Vec<TableRef>>,
    /// The tables and views opened last by database, newest first, as the store holds them for this
    /// server.
    pub recents: BTreeMap<String, Vec<RecentObject>>,
    /// Marked schemas by database, as the store holds them for this server.
    pub schema_marks: BTreeMap<String, BTreeMap<String, SchemaMark>>,
    /// Confirm-before-write per database of the connected server; unset means off.
    pub confirm_writes: BTreeMap<String, bool>,
    /// The objects of a database, as the server listed them, filled only by `Catalog` events.
    pub catalog: HashMap<DbKey, Vec<CatalogObject>>,
    /// The database whose objects are on their way: asking again before the answer comes back
    /// should not fetch them a second time.
    pub catalog_pending: Option<DbKey>,
    /// What this connection knows of a topic's schema, by topic: a broker holds one definition per
    /// topic, so the page asks once per connection and `Waiting` says that ask is on its way.
    pub topic_schemas: BTreeMap<String, Schema>,
    /// The write override of the editor bar: spent by the run it was asked for.
    pub override_on: bool,
    /// A cancel the DB thread has not answered yet.
    pub cancelling: bool,
    /// The last health the server reported; kept when a later request fails.
    pub health: Option<Health>,
    /// The polling state of `health`.
    pub health_poll: HealthPoll,
    /// The session options the user's scripts left on, which bend what the editor's queries return.
    pub session_set: SessionSet,
}

/// The session options that change what a query returns, as far as the scripts sent on one
/// connection set them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionSet {
    rowcount: Option<String>,
    showplan: Option<String>,
}

impl SessionSet {
    /// Follows every `SET ROWCOUNT n` and `SET SHOWPLAN_… ON|OFF` of `sql`, in order.
    pub fn apply(&mut self, sql: &str) {
        let Ok(tokens) = tokenize(sql) else {
            return;
        };
        for window in tokens.windows(3) {
            let [set, option, value] = window else {
                continue;
            };
            if !set.text.eq_ignore_ascii_case("SET") {
                continue;
            }
            let option = option.text.to_uppercase();
            if option == "ROWCOUNT" && value.kind == TokenKind::Number {
                let off = value.text.parse::<u64>().is_ok_and(|rows| rows == 0);
                self.rowcount = (!off).then(|| value.text.to_owned());
            } else if option.starts_with("SHOWPLAN_") && value.kind == TokenKind::Word {
                let on = value.text.eq_ignore_ascii_case("ON");
                self.showplan = on.then_some(option);
            }
        }
    }

    /// The words of the status-bar chip; `None` while both options are at their defaults.
    pub fn chip(&self) -> Option<String> {
        let parts: Vec<String> = [
            self.rowcount
                .as_ref()
                .map(|rows| format!("ROWCOUNT {rows}")),
            self.showplan.clone(),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

impl Link {
    /// The channel the app reads this connection's events from.
    pub fn events(&self) -> &Receiver<Event> {
        self.backend.events()
    }

    /// The flag the app sets to stop the query this connection is running.
    pub fn cancel_flag(&self) -> &Arc<AtomicBool> {
        self.backend.cancel_flag()
    }

    /// The engine this connection runs on, as its thread says: every feature question is asked of
    /// that engine's caps, every engine-specific command is picked from this.
    pub fn kind(&self) -> Kind {
        self.backend.kind()
    }
}

#[cfg(test)]
mod tests {
    use super::SessionSet;

    // The chip must follow the last SET of each option: one that stays after `ROWCOUNT 0` or
    // `SHOWPLAN_XML OFF` tells the user a limit is on that is not.
    #[test]
    fn the_chip_follows_the_last_set_of_each_option() {
        let mut set = SessionSet::default();
        assert_eq!(set.chip(), None);

        set.apply("select 1; set rowcount 2\nSET SHOWPLAN_XML ON");
        assert_eq!(set.chip().as_deref(), Some("ROWCOUNT 2 · SHOWPLAN_XML"));

        set.apply("SET ROWCOUNT 0");
        assert_eq!(set.chip().as_deref(), Some("SHOWPLAN_XML"));

        set.apply("SET SHOWPLAN_XML OFF");
        assert_eq!(set.chip(), None);
    }

    // SHOWPLAN_TEXT and _ALL bend a read like _XML does; a chip blind to them lets the editor look dead.
    #[test]
    fn every_showplan_flavour_shows() {
        for option in ["SHOWPLAN_TEXT", "SHOWPLAN_ALL"] {
            let mut set = SessionSet::default();
            set.apply(&format!("SET {option} ON"));
            assert_eq!(set.chip().as_deref(), Some(option));
        }
    }

    // A SET in a comment or string, or in a script the lexer refuses, did not run: the chip must not
    // claim it.
    #[test]
    fn a_set_that_did_not_run_leaves_the_chip_alone() {
        let mut set = SessionSet::default();
        set.apply("-- SET ROWCOUNT 2\nSELECT 'SET ROWCOUNT 3'");
        set.apply("SET ROWCOUNT 4 SELECT 'open");
        assert_eq!(set.chip(), None);
    }

    // `SET ROWCOUNT 0` among other statements of one script still lifts the limit.
    #[test]
    fn a_rowcount_reset_inside_a_longer_script_clears_the_chip() {
        let mut set = SessionSet::default();
        set.apply("SET ROWCOUNT 5");
        set.apply("SELECT 1;\nSET ROWCOUNT 0;\nSELECT 2");
        assert_eq!(set.chip(), None);
    }
}
