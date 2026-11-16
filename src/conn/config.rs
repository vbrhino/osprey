//! Connection settings and their translation into a tiberius configuration.

use tiberius::{AuthMethod, Config, EncryptionLevel};

use crate::store::profiles::Auth;

/// Everything needed to reach one SQL Server, with a SQL login or with Windows (NTLM) credentials.
/// `Debug` is hand-written: a derived one would print the password.
#[derive(Clone, PartialEq, Default)]
pub struct ConnConfig {
    /// Host name or address of the server.
    pub host: String,
    /// TCP port to connect to; SQL Server's usual port is 1433, `Default` gives 0.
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
    /// Refuse anything that would change data; enforced on the DB thread.
    pub read_only: bool,
    /// How the login authenticates: `Password` = SQL login, `Windows` = NTLM.
    pub auth: Auth,
    /// Tenant a Pulsar profile browses; `None` browses every tenant the broker lists.
    pub tenant: Option<String>,
    /// Namespace a Pulsar profile browses; `None` browses every namespace of its tenant.
    pub namespace: Option<String>,
    /// OAuth2 issuer a Pulsar service account mints its token at; `None` sends no token.
    pub issuer_url: Option<String>,
    /// Audience a Pulsar token is minted for; `None` asks for `pulsar`.
    pub audience: Option<String>,
}

impl std::fmt::Debug for ConnConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database", &self.database)
            .field("user", &self.user)
            .field(
                "password",
                &if self.password.is_empty() { "" } else { "***" },
            )
            .field("trust_cert", &self.trust_cert)
            .field("encrypt", &self.encrypt)
            .field("read_only", &self.read_only)
            .field("auth", &self.auth)
            .field("tenant", &self.tenant)
            .field("namespace", &self.namespace)
            .field("issuer_url", &self.issuer_url)
            .field("audience", &self.audience)
            .finish()
    }
}

/// A database as the server names it: the key of history and favorite tables.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DbKey {
    /// The server the database belongs to, as the profile names it.
    pub server_name: String,
    /// Database name as the server names it.
    pub database: String,
}

impl ConnConfig {
    /// Built with tiberius::Config setters (never via an ADO string: no quoting pitfalls). A Windows
    /// user is passed as typed (`DOMAIN\user`); tiberius splits the domain off it.
    pub fn to_tiberius(&self) -> Config {
        let mut config = Config::new();
        // A query runs until it ends or the user cancels it: the driver's own deadline would leave
        // the connection out of step with the server mid-result.
        config.command_timeout(None);
        config.host(&self.host);
        config.port(self.port);
        if let Some(database) = &self.database {
            config.database(database);
        }
        config.authentication(match self.auth {
            Auth::Windows => AuthMethod::windows(&self.user, &self.password),
            Auth::None | Auth::Password => AuthMethod::sql_server(&self.user, &self.password),
        });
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
    use super::{Auth, ConnConfig};
    use tiberius::AuthMethod;

    fn fixture() -> ConnConfig {
        ConnConfig {
            host: "db.internal".into(),
            port: 14330,
            database: Some("WideWorldImporters".into()),
            user: "app".into(),
            password: "pw".into(),
            trust_cert: true,
            encrypt: true,
            read_only: false,
            auth: Auth::Password,
            ..ConnConfig::default()
        }
    }

    /// `Config` has no getters for auth, database, trust or encryption, so its `Debug` text is the only
    /// way to observe them; the pinned `=0.13.0` keeps that text stable. The password is redacted there,
    /// so a wrong password cannot be caught from outside tiberius.
    fn tiberius_debug(cfg: &ConnConfig) -> String {
        format!("{:?}", cfg.to_tiberius())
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
            "app@db.internal:14330/WideWorldImporters"
        );
    }

    // Without a database the name must not keep a dangling slash.
    #[test]
    fn display_name_omits_the_database_when_there_is_none() {
        let cfg = ConnConfig {
            database: None,
            ..fixture()
        };
        assert_eq!(cfg.display_name(), "app@db.internal:14330");
    }

    // Every setting asked for must reach the Config: tiberius defaults to no database, no trust
    // bypass and Required encryption, so only the bypass and the database prove the setters ran.
    #[test]
    fn to_tiberius_applies_every_setting_the_config_asks_for() {
        let debug = tiberius_debug(&fixture());
        assert!(
            debug.contains(&format!("auth: {:?}", AuthMethod::sql_server("app", "pw"))),
            "{debug}"
        );
        assert!(
            debug.contains(r#"database: Some("WideWorldImporters")"#),
            "{debug}"
        );
        assert!(debug.contains("bypass: true"), "{debug}");
        assert!(debug.contains("encryption: Required"), "{debug}");
    }

    // A SQL Server profile that arrives on None, from an older file, still needs a login: an
    // authentication the driver does not know leaves the Config with `AuthMethod::None`, which no
    // server accepts.
    #[test]
    fn to_tiberius_logs_in_with_a_sql_login_for_a_profile_on_no_authentication() {
        let cfg = ConnConfig {
            auth: Auth::None,
            ..fixture()
        };
        let debug = tiberius_debug(&cfg);
        assert!(
            debug.contains(&format!("auth: {:?}", AuthMethod::sql_server("app", "pw"))),
            "{debug}"
        );
    }

    // Settings not asked for must stay off: tiberius already defaults to `encryption: Required`,
    // so a dropped or hard-coded encryption call and an unconditional trust_cert() both show here.
    #[test]
    fn to_tiberius_leaves_the_settings_the_config_does_not_ask_for() {
        let cfg = ConnConfig {
            database: None,
            trust_cert: false,
            encrypt: false,
            ..fixture()
        };
        let debug = tiberius_debug(&cfg);
        assert!(debug.contains("database: None"), "{debug}");
        assert!(debug.contains("bypass: false"), "{debug}");
        assert!(debug.contains("encryption: Off"), "{debug}");
    }

    // tiberius gives up on a result after 30 s by default, so a long report query would fail halfway
    // and leave its connection unusable.
    #[test]
    fn to_tiberius_sets_no_command_timeout() {
        assert_eq!(fixture().to_tiberius().get_command_timeout(), None);
    }

    // A Windows profile that still gets `AuthMethod::sql_server` is told the login does not exist,
    // and a domain left glued to the user name is a login name no domain account has.
    #[test]
    fn to_tiberius_logs_in_with_ntlm_for_a_windows_profile() {
        let cfg = ConnConfig {
            user: r"ACME\ada".into(),
            auth: Auth::Windows,
            ..fixture()
        };
        let debug = tiberius_debug(&cfg);
        assert!(
            debug.contains(&format!(
                "auth: {:?}",
                AuthMethod::windows(r"ACME\ada", "pw")
            )),
            "{debug}"
        );
    }

    // A hand-written Debug can drop a field, print the password, or list fields in the wrong
    // order; the exact string pins the whole shape at once.
    #[test]
    fn debug_lists_every_field_in_declaration_order_with_the_password_redacted() {
        let cfg = ConnConfig {
            read_only: true,
            ..fixture()
        };
        assert_eq!(
            format!("{cfg:?}"),
            r#"ConnConfig { host: "db.internal", port: 14330, database: Some("WideWorldImporters"), user: "app", password: "***", trust_cert: true, encrypt: true, read_only: true, auth: Password, tenant: None, namespace: None, issuer_url: None, audience: None }"#
        );
    }

    // Redacting an empty password to "***" would hide that no password was given at all.
    #[test]
    fn debug_prints_an_empty_password_as_empty() {
        let cfg = ConnConfig {
            password: String::new(),
            ..fixture()
        };
        let debug = format!("{cfg:?}");
        assert!(debug.contains(r#"password: """#), "{debug}");
    }
}
