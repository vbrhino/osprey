//! The engines: every difference the app asks about an engine is a method on its kind.

pub mod event;
pub mod health;
pub mod http;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender};

use crate::es::console::parse_console;
use crate::es::readonly::check_read_only as check_es_request;
use crate::kv::command::{is_comment, parse_line, words};
use crate::kv::readonly::check_read_only as check_kv_command;
use crate::pulsar::console::parse_console as parse_pulsar_console;
use crate::pulsar::readonly::check as check_pulsar_request;
use crate::sql::readonly::{Refused, check_read_only as check_sql_script};

/// The channels to an engine's thread; dropping `commands` ends it, dropping `events` at its next event.
pub struct Handle<C> {
    /// Send requests to the engine thread here.
    pub commands: Sender<C>,
    /// Read what happened on the engine thread from here.
    pub events: Receiver<event::Event>,
    /// Set by the UI to ask the engine thread to cancel the query it is running.
    pub cancel: Arc<AtomicBool>,
}

/// The way back to the UI, and the flag it raises to stop the query the engine thread is running.
#[derive(Clone, Copy)]
pub(crate) struct Uplink<'a> {
    pub(crate) events: &'a Sender<event::Event>,
    pub(crate) notify: &'a dyn Fn(),
    pub(crate) cancel: &'a AtomicBool,
}

impl Uplink<'_> {
    /// Sends one event, then wakes the UI; false when the UI dropped its receiver.
    pub(crate) fn send(&self, event: event::Event) -> bool {
        if self.events.send(event).is_err() {
            return false;
        }
        (self.notify)();
        true
    }
}

/// The kind of datasource a profile points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Kind {
    /// A SQL Server database.
    #[default]
    Mssql,
    /// A Redis server.
    Redis,
    /// An Elasticsearch cluster.
    Elastic,
    /// A Pulsar broker.
    Pulsar,
}

/// The tree an engine browses its data in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    /// Databases, schemas and objects.
    Objects,
    /// Keys grouped into folders.
    Keys,
    /// Indices and aliases with their fields.
    Indices,
    /// Tenants, namespaces and topics.
    Topics,
}

/// What an engine answers yes to: a cap that is off is a question the app never asks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// The engine can show an execution plan.
    pub explain: bool,
    /// AI may be asked about this engine's data.
    pub ai: bool,
    /// The editor completes this engine's scripts.
    pub completion: bool,
    /// The quick object search covers this engine.
    pub palette: bool,
    /// The engine groups its work by database.
    pub databases: bool,
    /// The engine lists its objects for the tree and the palette.
    pub catalog: bool,
    /// Clicking an object opens a tab of its rows.
    pub table_tabs: bool,
}

impl Kind {
    /// Every kind this build knows.
    pub const ALL: [Kind; 4] = [Kind::Mssql, Kind::Redis, Kind::Elastic, Kind::Pulsar];

    /// The label the kind is stored and shown under.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Mssql => "mssql",
            Kind::Redis => "redis",
            Kind::Elastic => "elasticsearch",
            Kind::Pulsar => "pulsar",
        }
    }

    /// The kind a label names, None when this build does not know it.
    pub fn parse(label: &str) -> Option<Self> {
        Kind::ALL.into_iter().find(|kind| kind.label() == label)
    }

    /// The name the profile form shows for the kind.
    pub fn display(self) -> &'static str {
        match self {
            Kind::Mssql => "SQL Server",
            Kind::Redis => "Redis",
            Kind::Elastic => "Elasticsearch",
            Kind::Pulsar => "Pulsar",
        }
    }

    /// The features this engine offers.
    pub fn caps(self) -> Caps {
        match self {
            Kind::Mssql => Caps {
                explain: true,
                ai: true,
                completion: true,
                palette: true,
                databases: true,
                catalog: true,
                table_tabs: true,
            },
            Kind::Redis | Kind::Elastic | Kind::Pulsar => Caps {
                explain: false,
                ai: false,
                completion: false,
                palette: false,
                databases: false,
                catalog: false,
                table_tabs: false,
            },
        }
    }

    /// The tree this engine browses its data in.
    pub fn tree(self) -> TreeKind {
        match self {
            Kind::Mssql => TreeKind::Objects,
            Kind::Redis => TreeKind::Keys,
            Kind::Elastic => TreeKind::Indices,
            Kind::Pulsar => TreeKind::Topics,
        }
    }

    /// The port a profile of this kind starts on.
    pub fn default_port(self) -> u16 {
        match self {
            Kind::Mssql => 1433,
            Kind::Redis => 6379,
            Kind::Elastic => 9200,
            Kind::Pulsar => 8080,
        }
    }

    /// Ok when every statement / command / request of `script` only reads (the run gate's classifier).
    pub fn check_read_only(self, script: &str) -> Result<(), Refused> {
        match self {
            Kind::Mssql => check_sql_script(script),
            Kind::Redis => check_kv_script(script),
            Kind::Elastic => check_es_script(script),
            Kind::Pulsar => check_pulsar_script(script),
        }
    }
}

/// Ok when every line of `script` that is not blank or a `#` comment only reads; a line that is
/// not a command counts as a write, because the Redis gate has no backstop to fall back on.
fn check_kv_script(script: &str) -> Result<(), Refused> {
    for line in script.lines().map(str::trim) {
        if line.is_empty() || is_comment(line) {
            continue;
        }
        match parse_line(line) {
            Ok(args) => check_kv_command(&words(&args))?,
            Err(message) => return Err(Refused(message)),
        }
    }
    Ok(())
}

/// Ok when every console request of `script` only reads; text that does not parse counts as a
/// write, as the Elasticsearch thread would refuse to run it.
fn check_es_script(script: &str) -> Result<(), Refused> {
    parse_console(script)
        .map_err(Refused)?
        .iter()
        .try_for_each(check_es_request)
}

/// Ok when every request of `script` is on the Pulsar read-only list; text that does not parse
/// counts as a write, as the Pulsar thread would refuse to run it.
fn check_pulsar_script(script: &str) -> Result<(), Refused> {
    parse_pulsar_console(script)
        .map_err(Refused)?
        .iter()
        .try_for_each(check_pulsar_request)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The Redis gate skips comment lines and reads a non-UTF-8 argument: a `#` line taken as a
    // command refuses PING on a read-only profile, and a refused `\xff` blocks GET of a binary key.
    #[test]
    fn the_redis_gate_skips_comments_and_reads_binary_arguments() {
        assert_eq!(check_kv_script("# c\nPING"), Ok(()));
        assert_eq!(check_kv_script("GET \"\\xff\""), Ok(()));
        assert!(check_kv_script("# c\nSET a b").is_err());
    }

    // A cap is the app's only question of whether an engine can do something: Redis or
    // Elasticsearch answering true for Explain would send a plan request its server cannot answer, and a false cap on SQL
    // Server silently drops a feature the user expects.
    #[test]
    fn caps_are_on_for_sql_server_and_off_for_the_others() {
        const NONE: Caps = Caps {
            explain: false,
            ai: false,
            completion: false,
            palette: false,
            databases: false,
            catalog: false,
            table_tabs: false,
        };
        let table = [
            (
                Kind::Mssql,
                Caps {
                    explain: true,
                    ai: true,
                    completion: true,
                    palette: true,
                    databases: true,
                    catalog: true,
                    table_tabs: true,
                },
            ),
            (Kind::Redis, NONE),
            (Kind::Elastic, NONE),
            (Kind::Pulsar, NONE),
        ];
        for (kind, expected) in table {
            assert_eq!(kind.caps(), expected, "{kind:?}");
        }
    }

    // The label is what the store writes and reads back: a kind whose label does not round-trip
    // makes every saved profile of that kind fail to load.
    #[test]
    fn every_known_kind_round_trips_through_its_label() {
        for kind in Kind::ALL {
            assert_eq!(Kind::parse(kind.label()), Some(kind), "{kind:?}");
        }
        assert_eq!(Kind::parse("mysql"), None);
        assert_eq!(
            Kind::ALL.map(Kind::label),
            ["mssql", "redis", "elasticsearch", "pulsar"],
            "the labels are the store's file format"
        );
    }

    // The form seeds the port field from this: a Redis profile seeded with 1433 knocks on the SQL
    // Server port and the user blames the network.
    #[test]
    fn each_kind_starts_on_its_own_port() {
        assert_eq!(Kind::Mssql.default_port(), 1433);
        assert_eq!(Kind::Redis.default_port(), 6379);
        assert_eq!(Kind::Elastic.default_port(), 9200);
        assert_eq!(Kind::Pulsar.default_port(), 8080);
    }

    // The run gate trusts this method to answer in the engine's own language: with two arms
    // swapped, `SET a 1` is read as a T-SQL statement and `GET /orders/_search` as a Redis command.
    #[test]
    fn each_kind_classifies_in_its_own_language() {
        assert!(Kind::Mssql.check_read_only("SELECT 1").is_ok());
        assert_eq!(
            Kind::Mssql.check_read_only("DELETE FROM t"),
            Err(Refused("DELETE is not allowed".to_owned()))
        );
        assert!(Kind::Redis.check_read_only("GET a").is_ok());
        assert_eq!(
            Kind::Redis.check_read_only("SET a 1"),
            Err(Refused(
                "SET can change data or block the server".to_owned()
            ))
        );
        assert!(Kind::Elastic.check_read_only("GET /orders/_search").is_ok());
        assert!(Kind::Elastic.check_read_only("DELETE /orders").is_err());
        assert!(
            Kind::Pulsar
                .check_read_only("GET /admin/v2/tenants")
                .is_ok()
        );
        assert!(
            Kind::Pulsar
                .check_read_only("DELETE /admin/v2/persistent/a/b/c")
                .is_err()
        );
    }

    // Every request of a console script is classified: a gate that kept the first request's verdict
    // lets the delete after a search through unasked.
    #[test]
    fn an_es_script_is_classified_request_by_request() {
        assert!(
            Kind::Elastic
                .check_read_only("GET /orders/_search\n{}\nGET /_cat/indices")
                .is_ok()
        );
        assert!(
            Kind::Elastic
                .check_read_only("GET /orders/_search\n{}\nDELETE /orders")
                .is_err()
        );
    }

    // Every request of a Pulsar script is classified too: a gate that stopped at the first line lets
    // the delete after a tenant list through unasked.
    #[test]
    fn a_pulsar_script_is_classified_request_by_request() {
        assert!(
            Kind::Pulsar
                .check_read_only("GET /admin/v2/tenants\nGET /admin/v2/namespaces/public")
                .is_ok()
        );
        assert!(
            Kind::Pulsar
                .check_read_only("GET /admin/v2/tenants\nDELETE /admin/v2/persistent/a/b/c")
                .is_err()
        );
        assert!(
            Kind::Pulsar.check_read_only("tenants").is_err(),
            "text that is no request is no read"
        );
    }

    // Text the console cannot parse is a request the gate cannot read: passed as a read, it reaches
    // the worker unclassified on a read-only connection.
    #[test]
    fn an_es_script_that_does_not_parse_counts_as_a_write() {
        assert!(
            Kind::Elastic
                .check_read_only("SELECT * FROM orders")
                .is_err()
        );
    }

    // A Redis script is classified line by line: a classifier that stopped at the first line, or
    // kept only its verdict, would let the write on a later line through the gate unasked.
    #[test]
    fn a_redis_script_is_classified_line_by_line_to_its_last_line() {
        assert!(
            Kind::Redis
                .check_read_only("GET a\nTTL a\nHGETALL h")
                .is_ok()
        );
        assert_eq!(
            Kind::Redis.check_read_only("GET a\nTTL a\nSET a 1"),
            Err(Refused(
                "SET can change data or block the server".to_owned()
            ))
        );
    }

    // Typed scripts carry blank lines and a trailing newline: counted as commands they would make
    // the Redis gate refuse a script that only reads, on every run of a read-only connection.
    #[test]
    fn blank_lines_are_not_redis_commands() {
        assert!(Kind::Redis.check_read_only("GET a\n\n  \nGET b\n").is_ok());
        assert!(Kind::Redis.check_read_only("").is_ok());
    }

    // A diagnostic's `#` header is comment text: read as a command it would be refused, and every
    // bundled Redis script would ask for the override.
    #[test]
    fn hash_lines_are_not_redis_commands() {
        assert!(
            Kind::Redis
                .check_read_only("# title: Slow log\nGET a\n")
                .is_ok()
        );
        assert!(Kind::Redis.check_read_only("# note\nSET a 1").is_err());
    }
}
