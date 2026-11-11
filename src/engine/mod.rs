//! The engines: every difference the app asks about an engine is a method on its kind.

use crate::kv::command::parse_line;
use crate::kv::readonly::check_read_only as check_kv_command;
use crate::sql::readonly::{Refused, check_read_only as check_sql_script};

/// The kind of datasource a profile points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Kind {
    /// A SQL Server database.
    #[default]
    Mssql,
    /// A Redis server.
    Redis,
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
    pub const ALL: [Kind; 2] = [Kind::Mssql, Kind::Redis];

    /// The label the kind is stored and shown under.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Mssql => "mssql",
            Kind::Redis => "redis",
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
            Kind::Redis => Caps {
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

    /// The port a profile of this kind starts on.
    pub fn default_port(self) -> u16 {
        match self {
            Kind::Mssql => 1433,
            Kind::Redis => 6379,
        }
    }

    /// Ok when every statement / command of `script` only reads (the run gate's classifier).
    pub fn check_read_only(self, script: &str) -> Result<(), Refused> {
        match self {
            Kind::Mssql => check_sql_script(script),
            Kind::Redis => check_kv_script(script),
        }
    }
}

/// Ok when every non-empty line of `script` only reads; a line that is not a command counts as a
/// write, because the Redis gate has no backstop to fall back on.
fn check_kv_script(script: &str) -> Result<(), Refused> {
    for line in script.lines().map(str::trim) {
        if line.is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(args) => check_kv_command(&args)?,
            Err(message) => return Err(Refused(message)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // A cap is the app's only question of whether an engine can do something: Redis answering true
    // for Explain would send a plan request its server cannot answer, and a false cap on SQL
    // Server silently drops a feature the user expects.
    #[test]
    fn caps_are_on_for_sql_server_and_off_for_redis() {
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
            (
                Kind::Redis,
                Caps {
                    explain: false,
                    ai: false,
                    completion: false,
                    palette: false,
                    databases: false,
                    catalog: false,
                    table_tabs: false,
                },
            ),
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
    }

    // The form seeds the port field from this: a Redis profile seeded with 1433 knocks on the SQL
    // Server port and the user blames the network.
    #[test]
    fn each_kind_starts_on_its_own_port() {
        assert_eq!(Kind::Mssql.default_port(), 1433);
        assert_eq!(Kind::Redis.default_port(), 6379);
    }
}
