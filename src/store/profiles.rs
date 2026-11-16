//! Saved connection profiles; their passwords live in the keychain.

use std::io;

use rusqlite::types::Type;
use rusqlite::{Row, params};

use crate::conn::config::ConnConfig;
use crate::store::db::{Store, StoreError};

/// The kind of datasource a profile points at: it lives with the other engines in `crate::engine`.
pub use crate::engine::Kind;

/// The environment a profile points at; the UI colours its connection bar by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PartialOrd, Ord, Hash)]
pub enum Environment {
    /// The developer's own machine.
    #[default]
    Local,
    /// A shared development server.
    Dev,
    /// A test server.
    Test,
    /// An acceptance server, fed with production-like data.
    Acceptance,
    /// A live server: the colour the UI treats most carefully.
    Production,
}

impl Environment {
    /// Every environment, from the least to the most dangerous.
    pub const ALL: [Environment; 5] = [
        Environment::Local,
        Environment::Dev,
        Environment::Test,
        Environment::Acceptance,
        Environment::Production,
    ];

    /// The label the environment is stored and shown under.
    pub fn label(self) -> &'static str {
        match self {
            Environment::Local => "local",
            Environment::Dev => "dev",
            Environment::Test => "tst",
            Environment::Acceptance => "acc",
            Environment::Production => "prod",
        }
    }

    /// The environment a label names, None when this build does not know it.
    pub fn parse(label: &str) -> Option<Self> {
        Environment::ALL
            .into_iter()
            .find(|environment| environment.label() == label)
    }
}

/// How a profile proves who it is to its server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Auth {
    /// No credentials: the credential store is never read for this profile.
    None,
    /// A user and a password, the password kept in the credential store.
    #[default]
    Password,
    /// NTLM as DOMAIN\user, SQL Server only.
    Windows,
}

impl Auth {
    /// The label the authentication is stored under.
    pub fn label(self) -> &'static str {
        match self {
            Auth::None => "none",
            Auth::Password => "password",
            Auth::Windows => "windows",
        }
    }

    /// The authentication a label names; an unknown label is the safe `Password`.
    pub fn parse(label: &str) -> Self {
        match label {
            "none" => Auth::None,
            "windows" => Auth::Windows,
            _ => Auth::Password,
        }
    }
}

/// A saved connection: where it sits in the folder tree and how to reach its server.
/// `cfg.password` is never stored; the password belongs to the keychain entry of the profile's id.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Row in the store, None until the profile has been saved.
    pub id: Option<i64>,
    /// Folder the profile lives in, "" for the top level.
    pub folder: String,
    /// Name of the profile within its folder.
    pub name: String,
    /// Environment the profile points at.
    pub environment: Environment,
    /// Only AI providers flagged local may be used with this profile.
    pub ai_local_only: bool,
    /// How to reach the server, without its password.
    pub cfg: ConnConfig,
    /// Which kind of datasource this profile points at.
    pub kind: Kind,
    /// Pill colour of the profile, None for the colour of its environment.
    pub color: Option<[u8; 3]>,
}

impl Store {
    /// The saved profiles by folder, then environment, then name; their passwords are empty.
    pub fn profiles(&self) -> Result<Vec<Profile>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT id, folder, name, environment, host, port, \"database\", \"user\", \
             trust_cert, encrypt, read_only, ai_local_only, kind, color, auth, \
             tenant, \"namespace\", issuer_url, audience FROM profiles",
        )?;
        let mut profiles = statement
            .query_map([], row_to_profile)?
            .collect::<Result<Vec<Profile>, rusqlite::Error>>()?;
        // Sorted on the loaded profile, so an environment this build does not know sorts with the
        // Production it loads as; ordering the labels in SQL would put it by its spelling.
        profiles.sort_by(|a, b| {
            (&a.folder, a.environment, &a.name).cmp(&(&b.folder, b.environment, &b.name))
        });
        Ok(profiles)
    }

    /// Writes a profile: a new row when it has no id, the row of its id otherwise; returns the id.
    /// The password is not among the columns: it never reaches this file.
    pub fn save_profile(&self, profile: &Profile) -> Result<i64, StoreError> {
        self.conn().execute(
            "INSERT INTO profiles \
                 (id, folder, name, environment, host, port, \"database\", \"user\", \
                  trust_cert, encrypt, read_only, ai_local_only, kind, color, auth, \
                  tenant, \"namespace\", issuer_url, audience) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT (id) DO UPDATE SET \
                 folder = excluded.folder, name = excluded.name, \
                 environment = excluded.environment, host = excluded.host, port = excluded.port, \
                 \"database\" = excluded.\"database\", \"user\" = excluded.\"user\", \
                 trust_cert = excluded.trust_cert, encrypt = excluded.encrypt, \
                 read_only = excluded.read_only, ai_local_only = excluded.ai_local_only, \
                 kind = excluded.kind, color = excluded.color, auth = excluded.auth, \
                 tenant = excluded.tenant, \"namespace\" = excluded.\"namespace\", \
                 issuer_url = excluded.issuer_url, audience = excluded.audience",
            params![
                profile.id,
                profile.folder,
                profile.name,
                profile.environment.label(),
                profile.cfg.host,
                profile.cfg.port,
                profile.cfg.database.as_deref(),
                profile.cfg.user,
                profile.cfg.trust_cert,
                profile.cfg.encrypt,
                profile.cfg.read_only,
                profile.ai_local_only,
                profile.kind.label(),
                color_text(profile.color),
                profile.cfg.auth.label(),
                profile.cfg.tenant.as_deref(),
                profile.cfg.namespace.as_deref(),
                profile.cfg.issuer_url.as_deref(),
                profile.cfg.audience.as_deref(),
            ],
        )?;
        Ok(profile
            .id
            .unwrap_or_else(|| self.conn().last_insert_rowid()))
    }

    /// Removes the profile with this id; an id that is not in the store is Ok.
    pub fn delete_profile(&self, id: i64) -> Result<(), StoreError> {
        self.conn()
            .execute("DELETE FROM profiles WHERE id = ?", [id])?;
        Ok(())
    }
}

/// One profile row; an environment this build does not know loads as Production, the safe guess.
fn row_to_profile(row: &Row<'_>) -> rusqlite::Result<Profile> {
    let environment = row.get_ref(3)?.as_str()?;
    let port = row.get::<_, i64>(5)?;
    let kind = row.get_ref(12)?.as_str()?;
    let kind = Kind::parse(kind).ok_or_else(|| unknown_kind(12, kind))?;
    Ok(Profile {
        id: Some(row.get(0)?),
        folder: row.get(1)?,
        name: row.get(2)?,
        environment: Environment::parse(environment).unwrap_or(Environment::Production),
        ai_local_only: row.get(11)?,
        cfg: ConnConfig {
            host: row.get(4)?,
            port: u16::try_from(port).unwrap_or(0),
            database: row.get(6)?,
            user: row.get(7)?,
            password: String::new(),
            trust_cert: row.get(8)?,
            encrypt: row.get(9)?,
            read_only: row.get(10)?,
            auth: Auth::parse(row.get_ref(14)?.as_str()?),
            tenant: row.get(15)?,
            namespace: row.get(16)?,
            issuer_url: row.get(17)?,
            audience: row.get(18)?,
        },
        kind,
        color: row
            .get::<_, Option<String>>(13)?
            .as_deref()
            .and_then(parse_color),
    })
}

/// The colour of a profile as its column holds it; a profile without one follows its environment.
pub(crate) fn color_text(color: Option<[u8; 3]>) -> Option<String> {
    color.map(|[red, green, blue]| format!("#{red:02x}{green:02x}{blue:02x}"))
}

/// The colour a colour column spells out as `#rrggbb`; anything else is no colour.
pub(crate) fn parse_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?.as_bytes();
    if digits.len() != 6 {
        return None;
    }
    let channel = |offset: usize| Some(nibble(digits[offset])? << 4 | nibble(digits[offset + 1])?);
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// The value of one lower-case hexadecimal digit.
fn nibble(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// A kind this build does not know: the row is not a profile, so the whole list fails.
fn unknown_kind(column: usize, label: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column,
        Type::Text,
        Box::new(io::Error::other(format!("unknown profile kind {label:?}"))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(id: Option<i64>, folder: &str, name: &str, environment: Environment) -> Profile {
        Profile {
            id,
            folder: folder.into(),
            name: name.into(),
            environment,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "example.test".into(),
                port: 1433,
                database: Some("master".into()),
                user: "sa".into(),
                password: String::new(),
                trust_cert: false,
                encrypt: true,
                read_only: true,
                auth: Auth::Password,

                ..ConnConfig::default()
            },
            kind: Kind::Mssql,
            color: None,
        }
    }

    /// A row written past `save_profile`, to reach values the form cannot produce.
    fn insert_raw(store: &Store, name: &str, environment: &str, port: i64, kind: &str) {
        store
            .conn()
            .execute(
                "INSERT INTO profiles \
                 (folder, name, environment, host, port, \"database\", \"user\", \
                  trust_cert, encrypt, read_only, kind) \
                 VALUES ('', ?, ?, 'example.test', ?, NULL, 'sa', 0, 1, 1, ?)",
                params![name, environment, port, kind],
            )
            .expect("raw insert");
    }

    /// The `color` column of one profile, exactly as the file holds it.
    fn stored_color(store: &Store, id: i64) -> Option<String> {
        store
            .conn()
            .query_row("SELECT color FROM profiles WHERE id = ?", [id], |row| {
                row.get(0)
            })
            .expect("row")
    }

    /// Every column of one row as text, whatever columns the table happens to have.
    fn stored_columns(store: &Store, id: i64) -> String {
        let mut statement = store
            .conn()
            .prepare("SELECT * FROM profiles WHERE id = ?")
            .expect("statement");
        let columns = statement.column_count();
        statement
            .query_row([id], |row| {
                (0..columns)
                    .map(|column| row.get::<_, rusqlite::types::Value>(column))
                    .collect::<Result<Vec<_>, _>>()
                    .map(|values| {
                        values
                            .iter()
                            .map(|value| format!("{value:?}"))
                            .collect::<String>()
                    })
            })
            .expect("row")
    }

    // An update that inserted a second row, or left a column out of its SET list, keeps an old setting:
    // a profile edited from prod to dev still opens as prod, or stays read-only.
    #[test]
    fn save_profile_inserts_a_new_row_and_updates_every_field_of_its_id() {
        let store = Store::open_in_memory().expect("in memory");

        let first = store
            .save_profile(&profile(None, "", "first", Environment::Production))
            .expect("insert");
        let second = store
            .save_profile(&profile(None, "", "second", Environment::Dev))
            .expect("insert");
        assert_ne!(first, second);

        let edited = Profile {
            id: Some(first),
            folder: "clients/acme".into(),
            name: "renamed".into(),
            environment: Environment::Dev,
            ai_local_only: true,
            cfg: ConnConfig {
                host: "dev.example.test".into(),
                port: 14_330,
                database: None,
                user: "app".into(),
                password: "secret".into(),
                trust_cert: true,
                encrypt: false,
                read_only: false,
                auth: Auth::None,

                ..ConnConfig::default()
            },
            kind: Kind::Redis,
            color: Some([0x12, 0x34, 0x56]),
        };
        assert_eq!(store.save_profile(&edited).expect("update"), first);

        let mut expected = vec![
            profile(Some(second), "", "second", Environment::Dev),
            edited,
        ];
        expected[1].cfg.password.clear();
        assert_eq!(store.profiles().expect("profiles"), expected);
    }

    // A password column in the INSERT, or one read back into the profile, puts credentials in a plain file.
    #[test]
    fn saving_a_profile_never_keeps_its_password() {
        let store = Store::open_in_memory().expect("in memory");
        let mut secret = profile(None, "", "prod", Environment::Production);
        secret.cfg.password = "secret".into();

        let id = store.save_profile(&secret).expect("save");

        let stored = stored_columns(&store, id);
        assert!(!stored.contains("secret"), "{stored}");
        let loaded = &store.profiles().expect("profiles")[0];
        assert!(loaded.cfg.password.is_empty(), "{loaded:?}");
    }

    // A column dropped or swapped in the INSERT or the SELECT silently loses a setting on the next open.
    #[test]
    fn profiles_round_trips_every_field_of_a_profile() {
        let store = Store::open_in_memory().expect("in memory");
        let with_database = Profile {
            id: None,
            folder: "clients/acme".into(),
            name: "acc".into(),
            environment: Environment::Acceptance,
            ai_local_only: true,
            cfg: ConnConfig {
                host: "acc.example.test".into(),
                port: 1433,
                database: Some("WideWorldImporters".into()),
                user: "sa".into(),
                password: "secret".into(),
                trust_cert: true,
                encrypt: false,
                read_only: false,
                auth: Auth::None,

                ..ConnConfig::default()
            },
            kind: Kind::Redis,
            color: Some([0xff, 0x08, 0x00]),
        };
        let without_database = Profile {
            id: None,
            folder: "home".into(),
            name: "local".into(),
            environment: Environment::Local,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "local.example.test".into(),
                port: 14_330,
                database: None,
                user: "sa".into(),
                password: "secret".into(),
                trust_cert: false,
                encrypt: true,
                read_only: true,
                auth: Auth::Password,

                ..ConnConfig::default()
            },
            kind: Kind::Mssql,
            color: None,
        };

        let first = store.save_profile(&with_database).expect("save");
        let second = store.save_profile(&without_database).expect("save");

        let mut expected = vec![with_database, without_database];
        expected[0].id = Some(first);
        expected[1].id = Some(second);
        expected[0].cfg.password.clear();
        expected[1].cfg.password.clear();

        assert_eq!(store.profiles().expect("profiles"), expected);
    }

    // A Pulsar profile's tenant, namespace, issuer and audience are columns of their own: one the
    // INSERT or the SELECT leaves out silently loses the scope or the minting address on the next open.
    #[test]
    fn a_pulsar_profile_round_trips_its_scope_and_never_its_client_secret() {
        let store = Store::open_in_memory().expect("in memory");
        let broker = Profile {
            id: None,
            folder: "".into(),
            name: "tst broker".into(),
            environment: Environment::Test,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "http://pulsar-proxy.tst.example.test".into(),
                port: 80,
                database: None,
                user: "ce-pulsar-dashboard-service".into(),
                password: "hunter2".into(),
                trust_cert: false,
                encrypt: false,
                read_only: true,
                auth: Auth::Password,
                tenant: Some("acerta".into()),
                namespace: Some("ce-calendar".into()),
                issuer_url: Some("https://t-signin.example.test/am/oauth2".into()),
                audience: None,
            },
            kind: Kind::Pulsar,
            color: None,
        };

        let id = store.save_profile(&broker).expect("save");

        let loaded = store.profiles().expect("profiles").remove(0);
        assert_eq!(loaded.id, Some(id));
        assert_eq!(loaded.kind, Kind::Pulsar);
        let mut expected = broker.cfg.clone();
        expected.password.clear();
        assert_eq!(loaded.cfg, expected);
        assert!(loaded.cfg.password.is_empty(), "{:?}", loaded.cfg);
        let stored = stored_columns(&store, id);
        assert!(!stored.contains("hunter2"), "{stored}");
    }

    // Ordered by the columns alone, the labels put acc before dev and prod before tst.
    #[test]
    fn profiles_are_ordered_by_folder_then_environment_then_name() {
        let store = Store::open_in_memory().expect("in memory");
        for (folder, name, environment) in [
            ("b", "1 prod", Environment::Production),
            ("a", "1 local", Environment::Local),
            ("a", "2 prod", Environment::Production),
            ("a", "0 tst", Environment::Test),
            ("a", "3 acc", Environment::Acceptance),
            ("a", "5 dev", Environment::Dev),
            ("a", "4 dev", Environment::Dev),
        ] {
            store
                .save_profile(&profile(None, folder, name, environment))
                .expect("save");
        }

        let profiles = store.profiles().expect("profiles");
        let order = profiles
            .iter()
            .map(|p| (p.folder.as_str(), p.environment, p.name.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            order,
            [
                ("a", Environment::Local, "1 local"),
                ("a", Environment::Dev, "4 dev"),
                ("a", Environment::Dev, "5 dev"),
                ("a", Environment::Test, "0 tst"),
                ("a", Environment::Acceptance, "3 acc"),
                ("a", Environment::Production, "2 prod"),
                ("b", Environment::Production, "1 prod"),
            ]
        );
    }

    // The five labels are the file format: parse must undo label, and the labels must stay as written.
    #[test]
    fn environment_labels_round_trip() {
        assert_eq!(
            Environment::ALL.map(Environment::label),
            ["local", "dev", "tst", "acc", "prod"]
        );
        for environment in Environment::ALL {
            assert_eq!(Environment::parse(environment.label()), Some(environment));
        }
        assert_eq!(Environment::parse("staging"), None);
    }

    // Loading an environment this build does not know as the default would paint a live server as Local.
    #[test]
    fn an_unknown_environment_label_loads_as_production() {
        let store = Store::open_in_memory().expect("in memory");
        insert_raw(&store, "client", "staging", 1433, "mssql");

        let profiles = store.profiles().expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].environment, Environment::Production);
    }

    // A kind written by a newer build, or a typo in the label, would otherwise open a Redis profile
    // as SQL Server and send its commands to a database.
    #[test]
    fn an_unknown_profile_kind_fails_to_load_any_profile() {
        let store = Store::open_in_memory().expect("in memory");
        insert_raw(&store, "oracle", "dev", 1433, "oracle");

        let error = store
            .profiles()
            .expect_err("a kind this build does not know");

        assert!(
            matches!(
                error,
                StoreError::Sql(rusqlite::Error::FromSqlConversionFailure(_, Type::Text, _))
            ),
            "{error}"
        );
    }

    // A colour written in another shape than #rrggbb (upper case, no `#`, the bytes as decimals)
    // is a colour the next open does not recognise: the pill loses the colour the user picked.
    #[test]
    fn a_colour_is_written_as_lowercase_rrggbb() {
        let store = Store::open_in_memory().expect("in memory");
        let tinted = Profile {
            color: Some([0x0f, 0x10, 0xff]),
            ..profile(None, "", "tinted", Environment::Test)
        };

        let id = store.save_profile(&tinted).expect("save");

        assert_eq!(stored_color(&store, id).as_deref(), Some("#0f10ff"));
        assert_eq!(
            store.profiles().expect("profiles")[0].color,
            Some([0x0f, 0x10, 0xff])
        );
    }

    // Reading a colour leniently (ignoring the `#`, taking the first six characters) turns garbage
    // in the column into a colour nobody chose.
    #[test]
    fn a_colour_the_store_cannot_read_loads_as_no_colour() {
        let store = Store::open_in_memory().expect("in memory");
        for color in [
            "red",
            "ff0000",
            "#ff00",
            "#ff0000ff",
            "#FF0000",
            "#gg0000",
            "",
        ] {
            store
                .conn()
                .execute(
                    "INSERT INTO profiles \
                     (folder, name, environment, host, port, \"database\", \"user\", \
                      trust_cert, encrypt, read_only, color) \
                     VALUES ('', ?, 'local', 'example.test', 1433, NULL, 'sa', 0, 1, 1, ?)",
                    params![color, color],
                )
                .expect("raw colour");
        }

        let colors = store
            .profiles()
            .expect("profiles")
            .iter()
            .map(|p| p.color)
            .collect::<Vec<_>>();
        assert_eq!(colors, vec![None; 7]);
    }

    // A port the form cannot produce: `as u16` wraps 70000 and -1 into a port nobody listens on, and
    // reading the column as u16 fails the whole list on one bad row.
    #[test]
    fn a_port_outside_the_u16_range_loads_as_zero() {
        let store = Store::open_in_memory().expect("in memory");
        insert_raw(&store, "high", "dev", 70_000, "mssql");
        insert_raw(&store, "negative", "dev", -1, "mssql");

        let ports = store
            .profiles()
            .expect("profiles")
            .iter()
            .map(|p| p.cfg.port)
            .collect::<Vec<_>>();
        assert_eq!(ports, [0, 0]);
    }

    // A DELETE without its WHERE clears the file when the user removes one profile; a row already gone
    // elsewhere must not fail the action.
    #[test]
    fn delete_profile_removes_its_row_and_a_missing_id_is_ok() {
        let store = Store::open_in_memory().expect("in memory");
        let first = store
            .save_profile(&profile(None, "", "first", Environment::Dev))
            .expect("save");
        let second = store
            .save_profile(&profile(None, "", "second", Environment::Dev))
            .expect("save");

        store.delete_profile(first).expect("delete");
        let profiles = store.profiles().expect("profiles");
        let kept = profiles
            .iter()
            .map(|p| (p.id, p.name.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(kept, [(Some(second), "second")]);

        store.delete_profile(first).expect("missing id");
    }

    // An auth a newer build wrote must not read as None: that profile would skip its password.
    #[test]
    fn an_unknown_auth_reads_as_a_password() {
        let store = Store::open_in_memory().expect("in memory");
        let id = store
            .save_profile(&profile(None, "", "first", Environment::Dev))
            .expect("save");
        store
            .conn()
            .execute("UPDATE profiles SET auth = 'kerberos' WHERE id = ?", [id])
            .expect("raw update");

        let profiles = store.profiles().expect("profiles");
        assert_eq!(profiles[0].cfg.auth, Auth::Password);
    }

    // A Windows profile whose column reads back as a password knocks on the domain account with a
    // SQL login, and a few of those lock the account.
    #[test]
    fn a_windows_profile_reads_back_as_windows() {
        let store = Store::open_in_memory().expect("in memory");
        let mut windows = profile(None, "", "domain", Environment::Dev);
        windows.cfg.user = r"ACME\ada".into();
        windows.cfg.auth = Auth::Windows;
        let id = store.save_profile(&windows).expect("save");

        let profiles = store.profiles().expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].id, Some(id));
        assert_eq!(profiles[0].cfg.auth, Auth::Windows);
        assert_eq!(profiles[0].cfg.user, r"ACME\ada");
    }
}
