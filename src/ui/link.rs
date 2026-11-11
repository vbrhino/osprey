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
use crate::store::favorites::TableRef;
use crate::store::profiles::Profile;
use crate::ui::explorer::Explorer;
use crate::ui::index_tree::IndexTree;
use crate::ui::key_tree::KeyTree;
use crate::ui::session::Session;

/// The thread an open connection runs on.
pub enum Backend {
    /// A SQL Server connection, on its DB thread.
    Sql(WorkerHandle),
    /// A Redis connection, on its Redis thread.
    Kv(KvHandle),
    /// An Elasticsearch connection, on its Elasticsearch thread.
    Es(EsHandle),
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
        }
    }

    /// The channel the app reads this thread's events from.
    pub fn events(&self) -> &Receiver<Event> {
        match self {
            Backend::Sql(handle) => &handle.events,
            Backend::Kv(handle) => &handle.events,
            Backend::Es(handle) => &handle.events,
        }
    }

    /// The flag the app sets to stop the query this thread is running.
    pub fn cancel_flag(&self) -> &Arc<AtomicBool> {
        match self {
            Backend::Sql(handle) => &handle.cancel,
            Backend::Kv(handle) => &handle.cancel,
            Backend::Es(handle) => &handle.cancel,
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
        }
    }

    /// Runs `script` as one query under `query_id`; false when the thread has stopped.
    pub fn execute(&self, query_id: u64, script: String, allow_write: bool) -> bool {
        match self {
            Backend::Sql(handle) => handle
                .commands
                .send(Command::Execute {
                    query_id,
                    sql: script,
                    allow_write,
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
        }
    }

    /// Asks the thread for the health of its server; false when the thread has stopped.
    pub fn health(&self) -> bool {
        match self {
            Backend::Sql(handle) => handle.commands.send(Command::Health).is_ok(),
            Backend::Kv(handle) => handle.commands.send(KvCommand::Health).is_ok(),
            Backend::Es(handle) => handle.commands.send(EsCommand::Health).is_ok(),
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
    /// The object tree of the connected server.
    pub explorer: Explorer,
    /// The key tree of the connected Redis server.
    pub keys: KeyTree,
    /// The index tree of the connected Elasticsearch server.
    pub indices: IndexTree,
    /// Starred tables by database, as the store holds them for this server.
    pub favorites: BTreeMap<String, Vec<TableRef>>,
    /// Confirm-before-write per database of the connected server; unset means off.
    pub confirm_writes: BTreeMap<String, bool>,
    /// The objects of a database, as the server listed them, filled only by `Catalog` events.
    pub catalog: HashMap<DbKey, Vec<CatalogObject>>,
    /// The database whose objects are on their way: asking again before the answer comes back
    /// should not fetch them a second time.
    pub catalog_pending: Option<DbKey>,
    /// The write override of the editor bar: spent by the run it was asked for.
    pub override_on: bool,
    /// A cancel the DB thread has not answered yet.
    pub cancelling: bool,
    /// The last health the server reported; kept when a later request fails.
    pub health: Option<Health>,
    /// The polling state of `health`.
    pub health_poll: HealthPoll,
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
