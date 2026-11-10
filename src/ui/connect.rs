//! The check a connection configuration has to pass before it is tried.

use crate::conn::config::ConnConfig;
use crate::store::profiles::Kind;

/// The highest database index a Redis server numbers its databases up to.
const LAST_DATABASE_INDEX: u8 = 15;

/// The message a Redis database that is no index gets.
const NO_INDEX: &str = "Enter a database index between 0 and 15.";

/// The first thing that stops this configuration from connecting, `Ok` when it can be tried.
pub fn validate(kind: Kind, cfg: &ConnConfig) -> Result<(), String> {
    if cfg.host.trim().is_empty() {
        return Err("Enter a host name or address.".into());
    }
    if cfg.port == 0 {
        return Err("Enter a port between 1 and 65535.".into());
    }
    if kind == Kind::Redis {
        return validate_index(cfg.database.as_deref());
    }
    if cfg.user.trim().is_empty() {
        return Err("Enter a user name.".into());
    }
    Ok(())
}

/// A Redis database: empty for the server's first one, otherwise an index it has.
fn validate_index(database: Option<&str>) -> Result<(), String> {
    let Some(database) = database
        .map(str::trim)
        .filter(|database| !database.is_empty())
    else {
        return Ok(());
    };
    let index = database.parse::<u8>().map_err(|_| NO_INDEX.to_owned())?;
    if index > LAST_DATABASE_INDEX {
        return Err(NO_INDEX.to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A configuration `validate` accepts: what a saved profile fills in.
    fn fixture() -> ConnConfig {
        ConnConfig {
            host: "example.test".into(),
            port: 1433,
            database: None,
            user: "sa".into(),
            password: String::new(),
            trust_cert: true,
            encrypt: true,
            read_only: true,
        }
    }

    // A blank host leaves nothing to resolve: the address would reach the driver as an empty name.
    #[test]
    fn a_blank_host_is_rejected() {
        for host in ["", " ", "\t\n"] {
            let cfg = ConnConfig {
                host: host.into(),
                ..fixture()
            };
            assert_eq!(
                validate(Kind::Mssql, &cfg).err().as_deref(),
                Some("Enter a host name or address."),
                "host {host:?}"
            );
        }
    }

    // Port 0 is not a port; the other fields being fine must not excuse it.
    #[test]
    fn port_zero_is_rejected() {
        for kind in [Kind::Mssql, Kind::Redis] {
            let cfg = ConnConfig {
                port: 0,
                ..fixture()
            };
            assert_eq!(
                validate(kind, &cfg).err().as_deref(),
                Some("Enter a port between 1 and 65535."),
                "{kind:?}"
            );
        }
    }

    // An empty user names no SQL Server login.
    #[test]
    fn a_blank_user_is_rejected_for_sql_server() {
        for user in ["", "  "] {
            let cfg = ConnConfig {
                user: user.into(),
                ..fixture()
            };
            assert_eq!(
                validate(Kind::Mssql, &cfg).err().as_deref(),
                Some("Enter a user name."),
                "user {user:?}"
            );
        }
    }

    // The default Redis ACL user is the empty name: requiring a user locks out the only login a
    // server without ACLs has.
    #[test]
    fn a_redis_profile_needs_no_user() {
        let cfg = ConnConfig {
            user: String::new(),
            port: 6379,
            ..fixture()
        };
        assert_eq!(validate(Kind::Redis, &cfg), Ok(()));
    }

    // A database the server has no index for connects to database 0, or fails on the first command;
    // the same rule applied to SQL Server would refuse the name of every real database.
    #[test]
    fn a_redis_database_is_an_index_and_a_sql_server_database_a_name() {
        for database in ["", "  ", "0", "15"] {
            let cfg = ConnConfig {
                database: Some(database.into()),
                port: 6379,
                ..fixture()
            };
            assert_eq!(validate(Kind::Redis, &cfg), Ok(()), "index {database:?}");
        }
        for database in ["16", "-1", "cache", "1e3"] {
            let cfg = ConnConfig {
                database: Some(database.into()),
                port: 6379,
                ..fixture()
            };
            assert_eq!(
                validate(Kind::Redis, &cfg).err().as_deref(),
                Some("Enter a database index between 0 and 15."),
                "index {database:?}"
            );
        }

        let cfg = ConnConfig {
            database: Some("master".into()),
            ..fixture()
        };
        assert_eq!(validate(Kind::Mssql, &cfg), Ok(()));
    }

    // A server may accept an empty password; rejecting it would lock out that login.
    #[test]
    fn an_empty_password_is_accepted() {
        let cfg = ConnConfig {
            password: String::new(),
            ..fixture()
        };
        assert_eq!(validate(Kind::Mssql, &cfg), Ok(()));
    }
}
