//! Connection profiles in a `.osprey-profiles` file, to move or share them between machines.
//!
//! The file is JSON: `{"format": "osprey-profiles", "version": 1, "profiles": [...], "secrets": ...}`.
//! An entry of `profiles` holds every field of a [`Profile`] but its id, and the confirm-before-write
//! settings of its databases. `secrets` is null, or `{"sealed": "<hex>"}`: the passwords by entry
//! index sealed by [`vault::seal`] with an export password, bound to `profiles`, so a changed
//! profile opens no password.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use serde_json::{Map, Value, json};
use zeroize::Zeroizing;

use crate::conn::config::ConnConfig;
use crate::store::db::{Store, StoreError};
use crate::store::profiles::{Auth, Environment, Kind, Profile, color_text, parse_color};
use crate::store::vault::{self, Cost, VaultError};

/// The extension of a profiles file.
pub(crate) const EXTENSION: &str = "osprey-profiles";

/// The `format` every profiles file names.
const FORMAT: &str = "osprey-profiles";

/// The `version` of the files this build writes and reads.
const VERSION: u64 = 1;

/// What went wrong reading or writing a profiles file. No variant carries a password.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum TransferError {
    /// The bytes are not a profiles file, or an entry misses a field.
    #[error("not an Osprey profiles file")]
    NotAProfilesFile,
    /// A profiles file of a version this build cannot read.
    #[error("profiles file version {0}: this build reads version 1")]
    UnknownVersion(u64),
    /// The sealed passwords did not open: another export password, or a changed file.
    #[error("wrong export password, or the file was changed")]
    WrongPassword,
    /// The passwords could not be sealed.
    #[error("{0}")]
    Seal(String),
}

/// One profile as it travels: every field but its id, the confirm-before-write setting of each of
/// its databases, and its password when it travels with one.
pub(crate) struct Entry {
    /// The profile; its id is None.
    pub(crate) profile: Profile,
    /// Whether writes are confirmed, by database.
    pub(crate) confirm_writes: BTreeMap<String, bool>,
    /// The password, sealed in the file; None when it travels without one.
    pub(crate) password: Option<Zeroizing<String>>,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("profile", &self.profile)
            .field("confirm_writes", &self.confirm_writes)
            .field("password", &self.password.is_some())
            .finish()
    }
}

impl Entry {
    /// Saved `profile` as it travels, with its confirm-before-write settings from `store`.
    pub(crate) fn of(
        store: &Store,
        profile: &Profile,
        password: Option<Zeroizing<String>>,
    ) -> Result<Self, StoreError> {
        let confirm_writes = match profile.id {
            Some(id) => store.confirm_writes_of(id)?,
            None => BTreeMap::new(),
        };
        let mut profile = profile.clone();
        profile.id = None;
        profile.cfg.password.clear();
        Ok(Self {
            profile,
            confirm_writes,
            password,
        })
    }
}

/// The bytes of a profiles file holding `entries`; with `seal`, their passwords sealed with that
/// export password at that cost, else no password at all.
pub(crate) fn write(
    entries: &[Entry],
    seal: Option<(&str, Cost)>,
) -> Result<Vec<u8>, TransferError> {
    let profiles = Value::Array(entries.iter().map(entry_json).collect());
    let secrets = match seal {
        None => Value::Null,
        Some((password, cost)) => {
            let context = serde_json::to_vec(&profiles).map_err(seal_failed)?;
            let passwords: BTreeMap<String, &str> = entries
                .iter()
                .enumerate()
                .filter_map(|(index, entry)| {
                    let password = entry.password.as_deref()?;
                    Some((index.to_string(), password.as_str()))
                })
                .collect();
            let plain = Zeroizing::new(serde_json::to_vec(&passwords).map_err(seal_failed)?);
            let sealed = vault::seal(password, cost, &context, &plain).map_err(seal_failed)?;
            json!({ "sealed": hex(&sealed) })
        }
    };
    let file = json!({
        "format": FORMAT,
        "version": VERSION,
        "profiles": profiles,
        "secrets": secrets,
    });
    serde_json::to_vec_pretty(&file).map_err(seal_failed)
}

/// The profiles of a file, and its passwords while they are still sealed.
#[derive(Debug, Default)]
pub(crate) struct Bundle {
    /// The profiles in file order; their passwords are None until [`Bundle::unseal`].
    pub(crate) entries: Vec<Entry>,
    /// The sealed passwords, until they are opened.
    sealed: Option<Vec<u8>>,
    /// The `profiles` of the file as the seal is bound to them.
    context: Vec<u8>,
}

impl Bundle {
    /// Whether the file holds passwords that wait for the export password.
    pub(crate) fn sealed(&self) -> bool {
        self.sealed.is_some()
    }

    /// Opens the sealed passwords with `password` and gives each to its entry; on any failure the
    /// bundle stays as it was.
    pub(crate) fn unseal(&mut self, password: &str) -> Result<(), TransferError> {
        let Some(sealed) = &self.sealed else {
            return Ok(());
        };
        let plain =
            vault::unseal(password, &self.context, sealed).map_err(|error| match error {
                VaultError::WrongMasterPassword | VaultError::NotAVault => {
                    TransferError::WrongPassword
                }
                VaultError::Io(message) => TransferError::Seal(message),
            })?;
        let passwords: BTreeMap<String, String> =
            serde_json::from_slice(&plain).map_err(|_| TransferError::NotAProfilesFile)?;
        let mut found = Vec::with_capacity(passwords.len());
        for (index, password) in passwords {
            let password = Zeroizing::new(password);
            let index = index
                .parse::<usize>()
                .ok()
                .filter(|index| *index < self.entries.len())
                .ok_or(TransferError::NotAProfilesFile)?;
            found.push((index, password));
        }
        for (index, password) in found {
            self.entries[index].password = Some(password);
        }
        self.sealed = None;
        Ok(())
    }
}

/// The profiles file in `bytes`; another format or version is an error.
pub(crate) fn read(bytes: &[u8]) -> Result<Bundle, TransferError> {
    let file: Value = serde_json::from_slice(bytes).map_err(|_| TransferError::NotAProfilesFile)?;
    if file.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(TransferError::NotAProfilesFile);
    }
    match file.get("version").and_then(Value::as_u64) {
        Some(VERSION) => {}
        Some(version) => return Err(TransferError::UnknownVersion(version)),
        None => return Err(TransferError::NotAProfilesFile),
    }
    let profiles = file
        .get("profiles")
        .ok_or(TransferError::NotAProfilesFile)?;
    let entries = profiles
        .as_array()
        .ok_or(TransferError::NotAProfilesFile)?
        .iter()
        .map(parse_entry)
        .collect::<Option<Vec<Entry>>>()
        .ok_or(TransferError::NotAProfilesFile)?;
    let sealed = match file.get("secrets") {
        None | Some(Value::Null) => None,
        Some(secrets) => Some(
            secrets
                .get("sealed")
                .and_then(Value::as_str)
                .and_then(unhex)
                .ok_or(TransferError::NotAProfilesFile)?,
        ),
    };
    let context = serde_json::to_vec(profiles).map_err(|_| TransferError::NotAProfilesFile)?;
    Ok(Bundle {
        entries,
        sealed,
        context,
    })
}

/// Whether an imported profile is new here or shares its folder and name with a saved one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// No saved profile has its folder and name.
    New,
    /// A saved profile has its folder and name.
    Exists,
}

/// What an import does with a profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    /// Leave it out; a saved profile of the same name stays as it is.
    Skip,
    /// Overwrite the saved profile of the same name.
    Replace,
    /// Add it beside the saved one, named `<name> (2)`; a new profile is simply added.
    KeepBoth,
}

impl Choice {
    /// The choices for a profile whose name exists, as the import offers them.
    pub(crate) const ALL: [Choice; 3] = [Choice::Skip, Choice::Replace, Choice::KeepBoth];

    /// What the import dialog calls the choice.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Choice::Skip => "skip",
            Choice::Replace => "replace",
            Choice::KeepBoth => "keep both",
        }
    }

    /// The choice an import starts with: an existing profile is skipped, a new one added.
    pub(crate) fn default_for(status: Status) -> Self {
        match status {
            Status::New => Choice::KeepBoth,
            Status::Exists => Choice::Skip,
        }
    }
}

/// Whether each of `entries` is new in `store` or shares its folder and name with a saved profile.
pub(crate) fn preview(store: &Store, entries: &[Entry]) -> Result<Vec<Status>, StoreError> {
    let saved = store.profiles()?;
    Ok(entries
        .iter()
        .map(|entry| match same_name(&saved, &entry.profile) {
            Some(_) => Status::Exists,
            None => Status::New,
        })
        .collect())
}

/// What becomes of the stored password of an imported profile.
pub(crate) enum PasswordChange {
    /// Store this password from the file.
    Write(Zeroizing<String>),
    /// Leave whatever is stored.
    Keep,
    /// Remove the stored one: it belongs to another server, or to no profile of this file.
    Erase,
}

/// One profile an import wrote: its id here, its name, and what becomes of its password.
pub(crate) struct Applied {
    /// The id of the saved profile.
    pub(crate) id: i64,
    /// The name it was saved under.
    pub(crate) name: String,
    /// What becomes of its password.
    pub(crate) password: PasswordChange,
}

/// Saves `entries` in `store` by `choices`, one per entry, in one transaction: all of them or none.
/// A replaced profile takes every field and confirm-before-write setting from the file; its stored
/// password stays only while it points at the same server as the user.
pub(crate) fn apply(
    store: &Store,
    entries: Vec<Entry>,
    choices: &[Choice],
) -> Result<Vec<Applied>, StoreError> {
    let transaction = store.conn().unchecked_transaction()?;
    let mut saved = store.profiles()?;
    let mut applied = Vec::new();
    for (entry, choice) in entries.into_iter().zip(choices) {
        let Entry {
            mut profile,
            confirm_writes,
            password,
        } = entry;
        let same = same_name(&saved, &profile).map(|old| (old.id, same_server(old, &profile)));
        // A stored password stays only for a replaced profile that still reaches the same server;
        // a new profile owns no entry yet, so whatever sits under its account is a stranger's.
        let keeps = match (same, choice) {
            (_, Choice::Skip) => continue,
            (Some((id, same_server)), Choice::Replace) => {
                profile.id = id;
                same_server
            }
            (Some(_), Choice::KeepBoth) => {
                profile.id = None;
                profile.name = free_name(&saved, &profile);
                false
            }
            (None, _) => {
                profile.id = None;
                false
            }
        };
        let password = match password {
            _ if profile.cfg.auth == Auth::None => PasswordChange::Erase,
            Some(password) => PasswordChange::Write(password),
            None if keeps => PasswordChange::Keep,
            None => PasswordChange::Erase,
        };
        let id = store.save_profile(&profile)?;
        store.clear_confirm_writes(id)?;
        for (database, on) in &confirm_writes {
            store.set_confirm_writes(id, database, *on)?;
        }
        applied.push(Applied {
            id,
            name: profile.name.clone(),
            password,
        });
        profile.id = Some(id);
        saved.retain(|other| other.id != Some(id));
        saved.push(profile);
    }
    transaction.commit()?;
    Ok(applied)
}

/// The saved profile in the folder of `profile` under its name.
fn same_name<'a>(saved: &'a [Profile], profile: &Profile) -> Option<&'a Profile> {
    saved
        .iter()
        .find(|other| other.folder == profile.folder && other.name == profile.name)
}

/// Whether `new` reaches the server of `old` as the same user, so its password still applies.
fn same_server(old: &Profile, new: &Profile) -> bool {
    old.kind == new.kind
        && old.cfg.auth == new.cfg.auth
        && old.cfg.host == new.cfg.host
        && old.cfg.port == new.cfg.port
        && old.cfg.user == new.cfg.user
}

/// `<name> (2)`, or the first of ` (3)`, ` (4)`, … no profile in the folder of `profile` has.
fn free_name(saved: &[Profile], profile: &Profile) -> String {
    let mut number = 2u32;
    loop {
        let name = format!("{} ({number})", profile.name);
        let taken = saved
            .iter()
            .any(|other| other.folder == profile.folder && other.name == name);
        if !taken {
            return name;
        }
        number += 1;
    }
}

/// One entry of `profiles` as the file holds it.
fn entry_json(entry: &Entry) -> Value {
    let profile = &entry.profile;
    let confirm_writes: Map<String, Value> = entry
        .confirm_writes
        .iter()
        .map(|(database, on)| (database.clone(), Value::Bool(*on)))
        .collect();
    json!({
        "folder": profile.folder,
        "name": profile.name,
        "environment": profile.environment.label(),
        "kind": profile.kind.label(),
        "cfg": {
            "host": profile.cfg.host,
            "port": profile.cfg.port,
            "database": profile.cfg.database,
            "user": profile.cfg.user,
            "trust_cert": profile.cfg.trust_cert,
            "encrypt": profile.cfg.encrypt,
            "read_only": profile.cfg.read_only,
            "tenant": profile.cfg.tenant.clone(),
            "namespace": profile.cfg.namespace.clone(),
            "issuer_url": profile.cfg.issuer_url.clone(),
            "audience": profile.cfg.audience.clone(),
        },
        "ai_local_only": profile.ai_local_only,
        "color": color_text(profile.color),
        "auth": profile.cfg.auth.label(),
        "confirm_writes": confirm_writes,
    })
}

/// The entry `value` holds; None when a field is missing or of the wrong type. An environment this
/// build does not know is Production and an unknown authentication is a password, the safe guesses.
fn parse_entry(value: &Value) -> Option<Entry> {
    let entry = value.as_object()?;
    let cfg = entry.get("cfg")?.as_object()?;
    let text = |map: &Map<String, Value>, key: &str| map.get(key)?.as_str().map(str::to_owned);
    let flag = |map: &Map<String, Value>, key: &str| map.get(key)?.as_bool();
    let optional = |map: &Map<String, Value>, key: &str| -> Option<Option<String>> {
        match map.get(key) {
            // a file written before these fields existed simply leaves them out
            None | Some(Value::Null) => Some(None),
            Some(value) => Some(Some(value.as_str()?.to_owned())),
        }
    };
    let database = match cfg.get("database")? {
        Value::Null => None,
        Value::String(database) => Some(database.clone()),
        _ => return None,
    };
    let color = match entry.get("color") {
        None | Some(Value::Null) => None,
        Some(color) => Some(parse_color(color.as_str()?)?),
    };
    let confirm_writes = match entry.get("confirm_writes") {
        None | Some(Value::Null) => BTreeMap::new(),
        Some(settings) => settings
            .as_object()?
            .iter()
            .map(|(database, on)| Some((database.clone(), on.as_bool()?)))
            .collect::<Option<BTreeMap<String, bool>>>()?,
    };
    let environment = text(entry, "environment")?;
    let profile = Profile {
        id: None,
        folder: text(entry, "folder")?,
        name: text(entry, "name")?,
        environment: Environment::parse(&environment).unwrap_or(Environment::Production),
        ai_local_only: flag(entry, "ai_local_only")?,
        cfg: ConnConfig {
            host: text(cfg, "host")?,
            port: u16::try_from(cfg.get("port")?.as_u64()?).ok()?,
            database,
            user: text(cfg, "user")?,
            password: String::new(),
            trust_cert: flag(cfg, "trust_cert")?,
            encrypt: flag(cfg, "encrypt")?,
            read_only: flag(cfg, "read_only")?,
            auth: Auth::parse(&text(entry, "auth")?),
            tenant: optional(cfg, "tenant")?,
            namespace: optional(cfg, "namespace")?,
            issuer_url: optional(cfg, "issuer_url")?,
            audience: optional(cfg, "audience")?,
        },
        kind: Kind::parse(&text(entry, "kind")?)?,
        color,
    };
    Some(Entry {
        profile,
        confirm_writes,
        password: None,
    })
}

/// A seal or a serialisation that failed, as a transfer error.
fn seal_failed(error: impl fmt::Display) -> TransferError {
    TransferError::Seal(error.to_string())
}

/// `bytes` as lower-case hexadecimal.
fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The bytes hexadecimal `text` spells; None for an odd length or another character.
fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::vault::tests::CHEAP;

    /// The export password of the sealed test files.
    const EXPORT_PASSWORD: &str = "export-secret";

    /// The password the test profiles travel with.
    const PASSWORD: &str = "secret-of-the-server";

    fn profile(name: &str, host: &str, read_only: bool) -> Profile {
        Profile {
            id: None,
            folder: "clients/acme".into(),
            name: name.into(),
            environment: Environment::Production,
            ai_local_only: true,
            cfg: ConnConfig {
                host: host.into(),
                port: 14330,
                database: Some("shop".into()),
                user: "sa".into(),
                password: String::new(),
                trust_cert: true,
                encrypt: false,
                read_only,
                auth: Auth::Password,

                ..ConnConfig::default()
            },
            kind: Kind::Mssql,
            color: Some([0x12, 0xab, 0xef]),
        }
    }

    /// Saves `profile` with `confirm` as its confirm-before-write settings; returns its id.
    fn save(store: &Store, profile: &Profile, confirm: &[(&str, bool)]) -> i64 {
        let id = store.save_profile(profile).expect("saved");
        for (database, on) in confirm {
            store
                .set_confirm_writes(id, database, *on)
                .expect("setting");
        }
        id
    }

    /// The file of every profile `store` holds, each with [`PASSWORD`]; sealed with `export`.
    fn file_of(store: &Store, export: Option<&str>) -> Vec<u8> {
        let entries: Vec<Entry> = store
            .profiles()
            .expect("profiles")
            .iter()
            .map(|profile| {
                let password = Some(Zeroizing::new(PASSWORD.to_owned()));
                Entry::of(store, profile, password).expect("entry")
            })
            .collect();
        write(&entries, export.map(|password| (password, CHEAP))).expect("file")
    }

    /// The profiles of `store` without their ids.
    fn without_ids(store: &Store) -> Vec<Profile> {
        let mut profiles = store.profiles().expect("profiles");
        for profile in &mut profiles {
            profile.id = None;
        }
        profiles
    }

    /// `file` with `change` applied to its JSON.
    fn changed(file: &[u8], change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut value: Value = serde_json::from_slice(file).expect("json");
        change(&mut value);
        serde_json::to_vec(&value).expect("bytes")
    }

    /// Imports the one profile of `file` into `store` with `choice`.
    fn import(store: &Store, file: &[u8], choice: Choice) -> Vec<Applied> {
        let bundle = read(file).expect("read");
        apply(store, bundle.entries, &[choice]).expect("applied")
    }

    // A Pulsar profile's tenant, namespace, issuer and audience travel with it, its client secret
    // only inside the seal, and a file written before those fields existed still imports the profile.
    #[test]
    fn a_pulsar_profile_travels_its_scope_and_its_sealed_client_secret() {
        let source = Store::open_in_memory().expect("store");
        let broker = Profile {
            id: None,
            folder: String::new(),
            name: "tst broker".into(),
            environment: Environment::Test,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "http://pulsar-proxy.tst.example.test".into(),
                port: 80,
                database: None,
                user: "ce-pulsar-dashboard-service".into(),
                password: String::new(),
                trust_cert: false,
                encrypt: false,
                read_only: true,
                auth: Auth::Password,
                tenant: Some("acerta".into()),
                namespace: Some("ce-calendar".into()),
                issuer_url: Some("https://t-signin.example.test/am/oauth2".into()),
                audience: Some("pulsar".into()),
            },
            kind: Kind::Pulsar,
            color: None,
        };
        save(&source, &broker, &[]);

        let file = file_of(&source, Some(EXPORT_PASSWORD));
        assert!(
            !String::from_utf8_lossy(&file).contains(PASSWORD),
            "the file holds no client secret"
        );

        let target = Store::open_in_memory().expect("store");
        let mut bundle = read(&file).expect("read");
        bundle.unseal(EXPORT_PASSWORD).expect("opens");
        assert_eq!(
            bundle.entries[0].password.as_deref().map(String::as_str),
            Some(PASSWORD),
            "the seal holds the client secret"
        );
        apply(&target, bundle.entries, &[Choice::KeepBoth]).expect("applied");

        assert_eq!(without_ids(&target), without_ids(&source));
        let imported = &without_ids(&target)[0];
        assert_eq!(imported.cfg.tenant.as_deref(), Some("acerta"));
        assert_eq!(imported.cfg.namespace.as_deref(), Some("ce-calendar"));
        assert_eq!(
            imported.cfg.issuer_url.as_deref(),
            Some("https://t-signin.example.test/am/oauth2")
        );
        assert_eq!(imported.cfg.audience.as_deref(), Some("pulsar"));

        // A file of an older build names none of those fields; the profile still arrives, only
        // without the scope they would have carried.
        let older = changed(&file, |value| {
            let cfg = value["profiles"][0]["cfg"].as_object_mut().expect("cfg");
            for field in ["tenant", "namespace", "issuer_url", "audience"] {
                cfg.remove(field);
            }
        });
        let before = Store::open_in_memory().expect("store");
        assert_eq!(import(&before, &older, Choice::KeepBoth).len(), 1);
        let older = &without_ids(&before)[0];
        assert_eq!(older.cfg.host, "http://pulsar-proxy.tst.example.test");
        assert_eq!(older.cfg.tenant, None);
        assert_eq!(older.cfg.issuer_url, None);
    }

    // A field left out of the file, or read back into another field, arrives on the other PC as a
    // profile that points elsewhere, writes where it was read-only, or loses its confirm setting.
    #[test]
    fn export_then_import_into_an_empty_store_gives_every_field_back() {
        let source = Store::open_in_memory().expect("store");
        save(
            &source,
            &profile("orders", "example.test", true),
            &[("shop", true), ("archive", false)],
        );
        let redis = Profile {
            folder: String::new(),
            environment: Environment::Dev,
            ai_local_only: false,
            cfg: ConnConfig {
                host: "cache.example.test".into(),
                port: 16379,
                database: None,
                user: String::new(),
                password: String::new(),
                trust_cert: false,
                encrypt: true,
                read_only: false,
                auth: Auth::None,

                ..ConnConfig::default()
            },
            kind: Kind::Redis,
            color: None,
            ..profile("cache", "", false)
        };
        save(&source, &redis, &[]);

        let target = Store::open_in_memory().expect("store");
        let bundle = read(&file_of(&source, None)).expect("read");
        let choices = vec![Choice::KeepBoth; bundle.entries.len()];
        let applied = apply(&target, bundle.entries, &choices).expect("applied");

        assert_eq!(without_ids(&target), without_ids(&source));
        let orders = applied
            .iter()
            .find(|applied| applied.name == "orders")
            .expect("orders");
        assert_eq!(
            target.confirm_writes(orders.id, "shop").expect("read"),
            Some(true)
        );
        assert_eq!(
            target.confirm_writes(orders.id, "archive").expect("read"),
            Some(false)
        );
    }

    // A Windows profile whose file spells its authentication as anything else comes back as a SQL
    // login, which on the other machine locks the domain account.
    #[test]
    fn a_windows_profile_keeps_its_authentication_through_a_file() {
        let source = Store::open_in_memory().expect("store");
        let mut windows = profile("domain", "example.test", true);
        windows.cfg.user = r"ACME\ada".into();
        windows.cfg.auth = Auth::Windows;
        save(&source, &windows, &[]);

        let target = Store::open_in_memory().expect("store");
        import(&target, &file_of(&source, None), Choice::KeepBoth);

        let imported = without_ids(&target);
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].cfg.auth, Auth::Windows);
        assert_eq!(imported[0].cfg.user, r"ACME\ada");
    }

    // A password in the plain file, or a seal any password opens, hands every server to whoever
    // finds the file.
    #[test]
    fn a_file_holds_no_plain_password_and_only_the_export_password_opens_the_sealed_ones() {
        let store = Store::open_in_memory().expect("store");
        save(&store, &profile("orders", "example.test", false), &[]);

        let plain = file_of(&store, None);
        assert!(!String::from_utf8_lossy(&plain).contains(PASSWORD));
        let bundle = read(&plain).expect("read");
        assert!(!bundle.sealed());
        assert!(bundle.entries[0].password.is_none());

        let sealed = file_of(&store, Some(EXPORT_PASSWORD));
        assert!(!String::from_utf8_lossy(&sealed).contains(PASSWORD));
        let mut bundle = read(&sealed).expect("read");
        assert_eq!(
            bundle.unseal("wrong-password"),
            Err(TransferError::WrongPassword)
        );
        assert!(bundle.sealed());
        assert!(bundle.entries[0].password.is_none());

        bundle.unseal(EXPORT_PASSWORD).expect("opens");
        assert_eq!(
            bundle.entries[0].password.as_deref().map(String::as_str),
            Some(PASSWORD)
        );
    }

    // A seal that opens after a byte of it changed, or after the profile it belongs to was pointed
    // at another host, sends the password wherever the changed file says.
    #[test]
    fn a_changed_seal_or_a_changed_profile_opens_no_password() {
        let store = Store::open_in_memory().expect("store");
        save(&store, &profile("orders", "example.test", false), &[]);
        let file = file_of(&store, Some(EXPORT_PASSWORD));

        let flipped = changed(&file, |value| {
            let sealed = value["secrets"]["sealed"].as_str().expect("hex").to_owned();
            let last = if sealed.ends_with('0') { "1" } else { "0" };
            value["secrets"]["sealed"] =
                Value::from(format!("{}{last}", &sealed[..sealed.len() - 1]));
        });
        let moved = changed(&file, |value| {
            value["profiles"][0]["cfg"]["host"] = Value::from("elsewhere.example.test");
        });

        for tampered in [flipped, moved] {
            let mut bundle = read(&tampered).expect("read");
            assert_eq!(
                bundle.unseal(EXPORT_PASSWORD),
                Err(TransferError::WrongPassword)
            );
            assert!(bundle.sealed());
            assert!(bundle.entries.iter().all(|entry| entry.password.is_none()));
        }
    }

    // A file of a later build read as this one drops fields it does not know, and a stray JSON file
    // imports as empty profiles.
    #[test]
    fn another_format_or_version_is_refused() {
        let store = Store::open_in_memory().expect("store");
        save(&store, &profile("orders", "example.test", false), &[]);
        let file = file_of(&store, None);

        let later = changed(&file, |value| value["version"] = Value::from(2));
        assert_eq!(read(&later).err(), Some(TransferError::UnknownVersion(2)));
        let other = changed(&file, |value| value["format"] = Value::from("other"));
        assert_eq!(read(&other).err(), Some(TransferError::NotAProfilesFile));
        let missing = changed(&file, |value| {
            value["profiles"][0]["cfg"]
                .as_object_mut()
                .expect("cfg")
                .remove("read_only");
        });
        assert_eq!(read(&missing).err(), Some(TransferError::NotAProfilesFile));
    }

    // A skip that still writes, a replace that adds a second row, or a keep both that reuses a
    // taken name each leave the user with profiles they did not choose.
    #[test]
    fn skip_keeps_replace_overwrites_and_keep_both_adds_a_numbered_copy() {
        let source = Store::open_in_memory().expect("store");
        save(&source, &profile("orders", "example.test", false), &[]);
        let file = file_of(&source, None);
        let local = profile("orders", "old.example.test", false);

        let skipped = Store::open_in_memory().expect("store");
        save(&skipped, &local, &[]);
        assert!(import(&skipped, &file, Choice::Skip).is_empty());
        assert_eq!(without_ids(&skipped), vec![local.clone()]);

        let replaced = Store::open_in_memory().expect("store");
        let id = save(&replaced, &local, &[]);
        let applied = import(&replaced, &file, Choice::Replace);
        assert_eq!(applied[0].id, id);
        let profiles = replaced.profiles().expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].cfg.host, "example.test");

        let both = Store::open_in_memory().expect("store");
        save(&both, &local, &[]);
        import(&both, &file, Choice::KeepBoth);
        import(&both, &file, Choice::KeepBoth);
        let names: Vec<(String, String)> = both
            .profiles()
            .expect("profiles")
            .into_iter()
            .map(|profile| (profile.name, profile.cfg.host))
            .collect();
        assert_eq!(
            names,
            vec![
                ("orders".to_owned(), "old.example.test".to_owned()),
                ("orders (2)".to_owned(), "example.test".to_owned()),
                ("orders (3)".to_owned(), "example.test".to_owned()),
            ]
        );
    }

    // An existing profile that defaults to replace is overwritten by one click on Import.
    #[test]
    fn an_import_starts_by_skipping_existing_names_and_adding_new_ones() {
        assert_eq!(Choice::default_for(Status::Exists), Choice::Skip);
        assert_eq!(Choice::default_for(Status::New), Choice::KeepBoth);
    }

    // An import that commits per profile leaves half a file behind when one of them fails.
    #[test]
    fn an_import_that_fails_on_one_profile_saves_none_of_them() {
        let source = Store::open_in_memory().expect("store");
        save(&source, &profile("first", "example.test", false), &[]);
        save(&source, &profile("refused", "example.test", false), &[]);
        let bundle = read(&file_of(&source, None)).expect("read");

        let target = Store::open_in_memory().expect("store");
        target
            .conn()
            .execute_batch(
                "CREATE TEMP TRIGGER refuse BEFORE INSERT ON profiles \
                 WHEN NEW.name = 'refused' BEGIN SELECT RAISE(ABORT, 'refused'); END",
            )
            .expect("trigger");
        let choices = vec![Choice::KeepBoth; bundle.entries.len()];

        assert!(apply(&target, bundle.entries, &choices).is_err());
        assert!(target.profiles().expect("profiles").is_empty());
    }

    // An import that keeps the local writable flag or the local unconfirmed writes makes a
    // read-only production profile writable on the other PC.
    #[test]
    fn a_read_only_profile_imports_read_only_also_over_a_writable_one() {
        let source = Store::open_in_memory().expect("store");
        save(
            &source,
            &profile("orders", "example.test", true),
            &[("shop", true)],
        );
        let file = file_of(&source, None);

        let fresh = Store::open_in_memory().expect("store");
        import(&fresh, &file, Choice::KeepBoth);
        assert!(fresh.profiles().expect("profiles")[0].cfg.read_only);

        let target = Store::open_in_memory().expect("store");
        let id = save(
            &target,
            &profile("orders", "example.test", false),
            &[("shop", false)],
        );
        import(&target, &file, Choice::Replace);
        assert!(target.profiles().expect("profiles")[0].cfg.read_only);
        assert_eq!(target.confirm_writes(id, "shop").expect("read"), Some(true));
    }

    // A replace that keeps the stored password while the file points the profile at another host
    // sends this PC's password to that host on the next connect; a new profile that keeps whatever
    // sits under its account connects with a stranger's password.
    #[test]
    fn a_profile_without_a_password_keeps_a_stored_one_only_when_replaced_on_the_same_server() {
        let source = Store::open_in_memory().expect("store");
        save(&source, &profile("orders", "example.test", false), &[]);
        let file = file_of(&source, None);

        let same = Store::open_in_memory().expect("store");
        save(&same, &profile("orders", "example.test", true), &[]);
        let kept = import(&same, &file, Choice::Replace);
        assert!(matches!(kept[0].password, PasswordChange::Keep));

        let moved = Store::open_in_memory().expect("store");
        save(&moved, &profile("orders", "old.example.test", false), &[]);
        let erased = import(&moved, &file, Choice::Replace);
        assert!(matches!(erased[0].password, PasswordChange::Erase));

        let added = import(&same, &file, Choice::KeepBoth);
        assert!(matches!(added[0].password, PasswordChange::Erase));
    }

    // A replaced profile that reaches the same host and user under another authentication gets a
    // different secret: the SQL login's password is not the domain account's.
    #[test]
    fn replacing_a_profile_with_a_windows_one_drops_the_stored_password() {
        let source = Store::open_in_memory().expect("store");
        let mut windows = profile("orders", "example.test", true);
        windows.cfg.user = r"ACME\ada".into();
        windows.cfg.auth = Auth::Windows;
        save(&source, &windows, &[]);
        let file = file_of(&source, None);

        let target = Store::open_in_memory().expect("store");
        let mut sql_login = profile("orders", "example.test", true);
        sql_login.cfg.user = r"ACME\ada".into();
        save(&target, &sql_login, &[]);

        let applied = import(&target, &file, Choice::Replace);
        assert_eq!(applied.len(), 1);
        assert!(matches!(applied[0].password, PasswordChange::Erase));
    }
}
