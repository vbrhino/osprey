//! The check a connection configuration has to pass before it is tried.

use crate::conn::config::ConnConfig;

/// The first thing that stops this configuration from connecting, `Ok` when it can be tried.
pub fn validate(cfg: &ConnConfig) -> Result<(), String> {
    if cfg.host.trim().is_empty() {
        return Err("Enter a host name or address.".into());
    }
    if cfg.port == 0 {
        return Err("Enter a port between 1 and 65535.".into());
    }
    if cfg.user.trim().is_empty() {
        return Err("Enter a user name.".into());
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
            ..ConnConfig::default()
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
                validate(&cfg).err().as_deref(),
                Some("Enter a host name or address."),
                "host {host:?}"
            );
        }
    }

    // Port 0 is not a port; the other three fields being fine must not excuse it.
    #[test]
    fn port_zero_is_rejected() {
        let cfg = ConnConfig {
            port: 0,
            ..fixture()
        };
        assert_eq!(
            validate(&cfg).err().as_deref(),
            Some("Enter a port between 1 and 65535.")
        );
    }

    // An empty user names no SQL Server login.
    #[test]
    fn a_blank_user_is_rejected() {
        for user in ["", "  "] {
            let cfg = ConnConfig {
                user: user.into(),
                ..fixture()
            };
            assert_eq!(
                validate(&cfg).err().as_deref(),
                Some("Enter a user name."),
                "user {user:?}"
            );
        }
    }

    // A server may accept an empty password; rejecting it would lock out that login.
    #[test]
    fn an_empty_password_is_accepted() {
        let cfg = ConnConfig {
            password: String::new(),
            ..fixture()
        };
        assert_eq!(validate(&cfg), Ok(()));
    }
}
