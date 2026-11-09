//! Connection settings and their translation into a tiberius configuration.

use tiberius::{AuthMethod, Config, EncryptionLevel};

/// Everything needed to reach one SQL Server with a SQL login.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ConnConfig {
    /// Host name or address of the server.
    pub host: String,
    /// TCP port the server listens on; 1433 is the default.
    pub port: u16,
    /// Database to open the session in; the login's default when `None`.
    pub database: Option<String>,
    /// SQL Server login name.
    pub user: String,
    /// Password of `user`.
    pub password: String,
    /// Accept the server certificate without validating it.
    pub trust_cert: bool,
    /// Encrypt the whole connection with TLS.
    pub encrypt: bool,
}

impl ConnConfig {
    /// Built with tiberius::Config setters (never via an ADO string: no quoting pitfalls). SQL login only.
    pub fn to_tiberius(&self) -> Config {
        let mut config = Config::new();
        config.host(&self.host);
        config.port(self.port);
        if let Some(database) = &self.database {
            config.database(database);
        }
        config.authentication(AuthMethod::sql_server(&self.user, &self.password));
        if self.trust_cert {
            config.trust_cert();
        }
        config.encryption(if self.encrypt {
            EncryptionLevel::Required
        } else {
            EncryptionLevel::Off
        });
        config
    }

    /// "user@host:port/db", or "user@host:port" without a database.
    pub fn display_name(&self) -> String {
        match &self.database {
            Some(database) => format!("{}@{}:{}/{}", self.user, self.host, self.port, database),
            None => format!("{}@{}:{}", self.user, self.host, self.port),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConnConfig;

    fn fixture() -> ConnConfig {
        ConnConfig {
            host: "db.internal".into(),
            port: 14330,
            database: Some("WideWorldImporters".into()),
            user: "sa".into(),
            password: "s3cret".into(),
            trust_cert: true,
            encrypt: true,
        }
    }

    // A dropped host or port setter leaves tiberius on its default localhost:1433.
    #[test]
    fn to_tiberius_addresses_the_configured_host_and_port() {
        assert_eq!(fixture().to_tiberius().get_addr(), "db.internal:14330");
    }

    // The database must follow the address after a slash, not be dropped or prefixed.
    #[test]
    fn display_name_names_the_database() {
        assert_eq!(
            fixture().display_name(),
            "sa@db.internal:14330/WideWorldImporters"
        );
    }

    // Without a database the name must not keep a dangling slash.
    #[test]
    fn display_name_omits_the_database_when_there_is_none() {
        let cfg = ConnConfig {
            database: None,
            ..fixture()
        };
        assert_eq!(cfg.display_name(), "sa@db.internal:14330");
    }
}
