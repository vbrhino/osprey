//! Saved connection profiles; their passwords live in the keychain.

use rusqlite::{Row, params};

use crate::conn::config::ConnConfig;
use crate::store::db::{Store, StoreError};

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
    /// How to reach the server, without its password.
    pub cfg: ConnConfig,
}

impl Store {
    /// The saved profiles by folder, then environment, then name; their passwords are empty.
    pub fn profiles(&self) -> Result<Vec<Profile>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT id, folder, name, environment, host, port, \"database\", \"user\", \
             trust_cert, encrypt, read_only FROM profiles",
        )?;
        let mut profiles = statement
            .query_map([], row_to_profile)?
            .collect::<Result<Vec<Profile>, rusqlite::Error>>()?;
        // Labels sort differently from environments ("acc" < "dev" < "local" < "prod" < "tst"),
        // so the environment order cannot come from SQL.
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
                  trust_cert, encrypt, read_only) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT (id) DO UPDATE SET \
                 folder = excluded.folder, name = excluded.name, \
                 environment = excluded.environment, host = excluded.host, port = excluded.port, \
                 \"database\" = excluded.\"database\", \"user\" = excluded.\"user\", \
                 trust_cert = excluded.trust_cert, encrypt = excluded.encrypt, \
                 read_only = excluded.read_only",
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
    let environment = row.get::<_, String>(3)?;
    let port = row.get::<_, i64>(5)?;
    Ok(Profile {
        id: Some(row.get(0)?),
        folder: row.get(1)?,
        name: row.get(2)?,
        environment: Environment::parse(&environment).unwrap_or(Environment::Production),
        cfg: ConnConfig {
            host: row.get(4)?,
            port: u16::try_from(port).unwrap_or(0),
            database: row.get(6)?,
            user: row.get(7)?,
            password: String::new(),
            trust_cert: row.get(8)?,
            encrypt: row.get(9)?,
            read_only: row.get(10)?,
        },
    })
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
            cfg: ConnConfig {
                host: "example.test".into(),
                port: 1433,
                database: Some("master".into()),
                user: "sa".into(),
                password: String::new(),
                trust_cert: false,
                encrypt: true,
                read_only: true,
            },
        }
    }

    /// A row written past `save_profile`, to reach values the form cannot produce.
    fn insert_raw(store: &Store, name: &str, environment: &str, port: i64) {
        store
            .conn()
            .execute(
                "INSERT INTO profiles \
                 (folder, name, environment, host, port, \"database\", \"user\", \
                  trust_cert, encrypt, read_only) \
                 VALUES ('', ?, ?, 'example.test', ?, NULL, 'sa', 0, 1, 1)",
                params![name, environment, port],
            )
            .expect("raw insert");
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

    // An update that inserted a second row, or returned a fresh id, leaves the profile twice in the manager.
    #[test]
    fn save_profile_inserts_a_new_row_and_updates_the_row_of_its_id() {
        let store = Store::open_in_memory().expect("in memory");

        let first = store
            .save_profile(&profile(None, "", "first", Environment::Dev))
            .expect("insert");
        let second = store
            .save_profile(&profile(None, "", "second", Environment::Dev))
            .expect("insert");
        assert_ne!(first, second);

        let mut edited = profile(Some(first), "", "renamed", Environment::Dev);
        edited.cfg.host = "other.example.test".into();
        assert_eq!(store.save_profile(&edited).expect("update"), first);

        let saved = store.profiles().expect("profiles");
        assert_eq!(
            saved
                .iter()
                .map(|p| (p.id, p.name.as_str(), p.cfg.host.as_str()))
                .collect::<Vec<_>>(),
            [
                (Some(first), "renamed", "other.example.test"),
                (Some(second), "second", "example.test"),
            ]
        );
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
            cfg: ConnConfig {
                host: "acc.example.test".into(),
                port: 1433,
                database: Some("WideWorldImporters".into()),
                user: "sa".into(),
                password: "secret".into(),
                trust_cert: true,
                encrypt: false,
                read_only: false,
            },
        };
        let without_database = Profile {
            id: None,
            folder: "home".into(),
            name: "local".into(),
            environment: Environment::Local,
            cfg: ConnConfig {
                host: "local.example.test".into(),
                port: 14_330,
                database: None,
                user: "sa".into(),
                password: "secret".into(),
                trust_cert: false,
                encrypt: true,
                read_only: true,
            },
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
        insert_raw(&store, "client", "staging", 1433);

        let profiles = store.profiles().expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].environment, Environment::Production);
    }

    // A port outside u16: `as u16` wraps 70000 into a port nobody listens on and panics on -1.
    #[test]
    fn a_port_outside_the_u16_range_loads_as_zero() {
        let store = Store::open_in_memory().expect("in memory");
        insert_raw(&store, "high", "dev", 70_000);
        insert_raw(&store, "negative", "dev", -1);

        let ports = store
            .profiles()
            .expect("profiles")
            .iter()
            .map(|p| p.cfg.port)
            .collect::<Vec<_>>();
        assert_eq!(ports, [0, 0]);
    }

    // The manager deletes what the user removed; a row already gone elsewhere must not fail the action.
    #[test]
    fn delete_profile_removes_its_row_and_a_missing_id_is_ok() {
        let store = Store::open_in_memory().expect("in memory");
        let id = store
            .save_profile(&profile(None, "", "one", Environment::Dev))
            .expect("save");

        store.delete_profile(id).expect("delete");
        assert!(store.profiles().expect("profiles").is_empty());
        store.delete_profile(id).expect("missing id");
    }
}
