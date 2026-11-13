//! The Osprey vault: profile passwords in one file, sealed with a key derived from a master password.
//!
//! Layout: magic `OSV1`, Argon2id memory (KiB), passes and lanes as little-endian `u32`, a 16-byte
//! salt, then a 24-byte nonce and the XChaCha20-Poly1305 seal of a JSON map account → password,
//! with everything before the nonce as associated data.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::common::Generate;
use chacha20poly1305::{AeadInOut, Key, KeyInit, XChaCha20Poly1305, XNonce};
use zeroize::{Zeroize, Zeroizing};

/// The file name of the vault in the data dir.
pub(crate) const VAULT_FILE: &str = "vault.osv";

/// The first bytes of every vault file.
const MAGIC: &[u8; 4] = b"OSV1";

/// Bytes of the salt.
const SALT_LEN: usize = 16;

/// Bytes of the header: magic, three costs, salt.
const HEADER_LEN: usize = MAGIC.len() + 3 * 4 + SALT_LEN;

/// Bytes of the nonce after the header.
const NONCE_LEN: usize = 24;

/// The most memory a vault file may ask the key derivation for, in KiB (1 GiB).
const MAX_MEMORY_KIB: u32 = 1 << 20;

/// The most passes or lanes a vault file may ask the key derivation for.
const MAX_PASSES: u32 = 16;

/// What went wrong opening or writing the vault. No variant carries a password or a key.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum VaultError {
    /// The seal did not open: the master password is not the one the vault was written with.
    #[error("wrong master password")]
    WrongMasterPassword,
    /// The file is not a vault this build can read.
    #[error("vault: not an Osprey vault file")]
    NotAVault,
    /// The file could not be read or written, or the system gave no randomness.
    #[error("vault: {0}")]
    Io(String),
}

impl From<io::Error> for VaultError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// The Argon2id cost of deriving the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cost {
    /// Memory in KiB.
    pub(crate) memory_kib: u32,
    /// Passes over the memory.
    pub(crate) passes: u32,
    /// Lanes.
    pub(crate) lanes: u32,
}

impl Cost {
    /// The cost every vault the app writes uses: 64 MiB, 3 passes, 1 lane.
    pub(crate) const STANDARD: Cost = Cost {
        memory_kib: 64 * 1024,
        passes: 3,
        lanes: 1,
    };
}

/// The plain part of a vault file, also the associated data of its seal.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Header {
    cost: Cost,
    salt: [u8; SALT_LEN],
}

impl Header {
    /// The header bytes as the file holds them.
    fn bytes(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[..4].copy_from_slice(MAGIC);
        out[4..8].copy_from_slice(&self.cost.memory_kib.to_le_bytes());
        out[8..12].copy_from_slice(&self.cost.passes.to_le_bytes());
        out[12..16].copy_from_slice(&self.cost.lanes.to_le_bytes());
        out[16..].copy_from_slice(&self.salt);
        out
    }

    /// The header at the start of `file`; a file that is not a vault, or asks for a cost out of
    /// bounds, is [`VaultError::NotAVault`].
    fn parse(file: &[u8]) -> Result<Self, VaultError> {
        let head = file.get(..HEADER_LEN).ok_or(VaultError::NotAVault)?;
        if &head[..4] != MAGIC {
            return Err(VaultError::NotAVault);
        }
        let word = |at: usize| {
            let mut bytes = [0u8; 4];
            bytes.copy_from_slice(&head[at..at + 4]);
            u32::from_le_bytes(bytes)
        };
        let cost = Cost {
            memory_kib: word(4),
            passes: word(8),
            lanes: word(12),
        };
        if cost.memory_kib > MAX_MEMORY_KIB
            || !(1..=MAX_PASSES).contains(&cost.passes)
            || !(1..=MAX_PASSES).contains(&cost.lanes)
        {
            return Err(VaultError::NotAVault);
        }
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&head[16..]);
        Ok(Self { cost, salt })
    }
}

/// The derived key; wiped when dropped.
struct SecretKey(Zeroizing<[u8; 32]>);

impl SecretKey {
    /// The key `master` and `header` derive.
    fn derive(master: &str, header: &Header) -> Result<Self, VaultError> {
        let params = Params::new(
            header.cost.memory_kib,
            header.cost.passes,
            header.cost.lanes,
            Some(32),
        )
        .map_err(|_| VaultError::NotAVault)?;
        let mut key = Zeroizing::new([0u8; 32]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(master.as_bytes(), &header.salt, key.as_mut())
            .map_err(|_| VaultError::NotAVault)?;
        Ok(Self(key))
    }

    /// The cipher on this key.
    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&Key::from(*self.0))
    }
}

/// The passwords of an open vault by account; wiped when dropped.
#[derive(Default)]
pub(crate) struct Entries(pub(crate) BTreeMap<String, String>);

impl Drop for Entries {
    fn drop(&mut self) {
        for password in self.0.values_mut() {
            password.zeroize();
        }
    }
}

impl fmt::Debug for Entries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

/// An unlocked vault: its file and the key derived from its master password. The master password
/// itself is not kept.
pub(crate) struct Vault {
    path: PathBuf,
    header: Header,
    key: SecretKey,
}

impl fmt::Debug for Vault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vault")
            .field("path", &self.path)
            .field("cost", &self.header.cost)
            .finish_non_exhaustive()
    }
}

impl Vault {
    /// A new, empty vault at `path` sealed with `master`, replacing any vault there.
    pub(crate) fn create(path: &Path, master: &str, cost: Cost) -> Result<Self, VaultError> {
        let vault = Self::sealed_with(path, master, cost)?;
        vault.write(&Entries::default())?;
        Ok(vault)
    }

    /// The vault at `path` opened with `master`; any other password is
    /// [`VaultError::WrongMasterPassword`].
    pub(crate) fn unlock(path: &Path, master: &str) -> Result<Self, VaultError> {
        let file = fs::read(path)?;
        let header = Header::parse(&file)?;
        let vault = Self {
            path: path.to_owned(),
            header,
            key: SecretKey::derive(master, &header)?,
        };
        vault.open(&file)?;
        Ok(vault)
    }

    /// Every password the vault holds, by account.
    pub(crate) fn entries(&self) -> Result<Entries, VaultError> {
        self.open(&fs::read(&self.path)?)
    }

    /// The password under `account`; None when the vault holds none.
    pub(crate) fn password(&self, account: &str) -> Result<Option<String>, VaultError> {
        Ok(self.entries()?.0.remove(account))
    }

    /// Stores every `(account, password)` of `passwords` in one write: all of them or none.
    pub(crate) fn store(&self, passwords: &[(&str, &str)]) -> Result<(), VaultError> {
        let mut entries = self.entries()?;
        for (account, password) in passwords {
            if let Some(mut old) = entries
                .0
                .insert((*account).to_owned(), (*password).to_owned())
            {
                old.zeroize();
            }
        }
        self.write(&entries)
    }

    /// Removes every account of `accounts` in one write; accounts the vault does not hold are no error.
    pub(crate) fn remove(&self, accounts: &[String]) -> Result<(), VaultError> {
        let mut entries = self.entries()?;
        for account in accounts {
            if let Some(mut old) = entries.0.remove(account) {
                old.zeroize();
            }
        }
        self.write(&entries)
    }

    /// Seals the same passwords with `master` and a new salt.
    pub(crate) fn change_master(&mut self, master: &str) -> Result<(), VaultError> {
        let entries = self.entries()?;
        let next = Self::sealed_with(&self.path, master, self.header.cost)?;
        next.write(&entries)?;
        *self = next;
        Ok(())
    }

    /// A vault on `path` with a fresh salt and the key `master` derives, nothing written yet.
    fn sealed_with(path: &Path, master: &str, cost: Cost) -> Result<Self, VaultError> {
        let salt = <[u8; SALT_LEN]>::try_generate().map_err(random_failed)?;
        let header = Header { cost, salt };
        Ok(Self {
            path: path.to_owned(),
            header,
            key: SecretKey::derive(master, &header)?,
        })
    }

    /// The passwords sealed in `file`.
    fn open(&self, file: &[u8]) -> Result<Entries, VaultError> {
        let plain = open_with(&self.key, file, &[])?;
        let map: BTreeMap<String, String> =
            serde_json::from_slice(&plain).map_err(|_| VaultError::NotAVault)?;
        Ok(Entries(map))
    }

    /// Seals `entries` under a fresh nonce and replaces the file with it in one rename.
    fn write(&self, entries: &Entries) -> Result<(), VaultError> {
        let plain = Zeroizing::new(
            serde_json::to_vec(&entries.0).map_err(|error| VaultError::Io(error.to_string()))?,
        );
        let file = seal_with(&self.key, &self.header, &[], &plain)?;
        write_atomic(&self.path, &file)?;
        Ok(())
    }
}

/// `plain` sealed with the key `password` derives at `cost` under a fresh salt and nonce, bound to
/// `context`: laid out as a vault file.
pub(crate) fn seal(
    password: &str,
    cost: Cost,
    context: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, VaultError> {
    let salt = <[u8; SALT_LEN]>::try_generate().map_err(random_failed)?;
    let header = Header { cost, salt };
    seal_with(
        &SecretKey::derive(password, &header)?,
        &header,
        context,
        plain,
    )
}

/// The plain bytes [`seal`] put in `sealed`; another password, another `context` or a changed byte
/// is [`VaultError::WrongMasterPassword`].
pub(crate) fn unseal(
    password: &str,
    context: &[u8],
    sealed: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let header = Header::parse(sealed)?;
    open_with(&SecretKey::derive(password, &header)?, sealed, context)
}

/// The header and `context`, the associated data of a seal.
fn associated(header: &[u8; HEADER_LEN], context: &[u8]) -> Vec<u8> {
    let mut data = Vec::with_capacity(HEADER_LEN + context.len());
    data.extend_from_slice(header);
    data.extend_from_slice(context);
    data
}

/// `plain` sealed under `key` and a fresh nonce: the header, the nonce, then the seal.
fn seal_with(
    key: &SecretKey,
    header: &Header,
    context: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, VaultError> {
    let mut sealed = Zeroizing::new(plain.to_vec());
    let nonce = XNonce::try_generate().map_err(random_failed)?;
    let header = header.bytes();
    key.cipher()
        .encrypt_in_place(&nonce, &associated(&header, context), &mut *sealed)
        .map_err(|_| VaultError::Io("the passwords could not be sealed".to_owned()))?;
    let mut file = Vec::with_capacity(HEADER_LEN + NONCE_LEN + sealed.len());
    file.extend_from_slice(&header);
    file.extend_from_slice(&nonce);
    file.extend_from_slice(&sealed);
    Ok(file)
}

/// The plain bytes [`seal_with`] sealed in `file` under `key` and `context`.
fn open_with(
    key: &SecretKey,
    file: &[u8],
    context: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let header = Header::parse(file)?;
    let nonce_end = HEADER_LEN + NONCE_LEN;
    let nonce = file
        .get(HEADER_LEN..nonce_end)
        .ok_or(VaultError::NotAVault)?;
    let nonce = XNonce::try_from(nonce).map_err(|_| VaultError::NotAVault)?;
    let mut plain = Zeroizing::new(file[nonce_end..].to_vec());
    key.cipher()
        .decrypt_in_place(&nonce, &associated(&header.bytes(), context), &mut *plain)
        .map_err(|_| VaultError::WrongMasterPassword)?;
    Ok(plain)
}

/// Whether a vault file exists at `path`.
pub(crate) fn exists(path: &Path) -> bool {
    path.is_file()
}

/// Deletes the vault at `path`; a vault that is already gone is no error.
pub(crate) fn reset(path: &Path) -> Result<(), VaultError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// A system without randomness, as a vault error.
fn random_failed(error: impl fmt::Display) -> VaultError {
    VaultError::Io(format!("no system randomness: {error}"))
}

/// Writes `bytes` to a temp file next to `path`, owner-only on unix, then renames it over `path`;
/// a failure leaves `path` as it was and no temp file behind.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let _ = fs::remove_file(&tmp);
    let written = (|| {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The cheapest cost Argon2id takes, so tests derive keys in milliseconds.
    pub(crate) const CHEAP: Cost = Cost {
        memory_kib: 8,
        passes: 1,
        lanes: 1,
    };

    /// A directory in the temp dir, unique per test, removed with everything in it on drop.
    pub(crate) struct TempDir(pub(crate) PathBuf);

    impl TempDir {
        /// A fresh directory named after `name`.
        pub(crate) fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "osprey-vault-{name}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }

        /// The vault file in this directory.
        pub(crate) fn vault(&self) -> PathBuf {
            self.0.join(VAULT_FILE)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // A vault that opens with any password, or reports a bad one as a broken file, or rewrites the
    // file on a failed unlock, would either leak or lose every password.
    #[test]
    fn the_master_password_opens_the_vault_and_another_one_fails_without_touching_the_file() {
        let dir = TempDir::new("master");
        let vault = Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        vault
            .store(&[("profile-1", "secret"), ("profile-2", "other")])
            .expect("store");
        let before = fs::read(dir.vault()).expect("file");

        let opened = Vault::unlock(&dir.vault(), "master-a").expect("unlock with A");
        let entries = opened.entries().expect("entries");
        assert_eq!(
            entries.0.get("profile-1").map(String::as_str),
            Some("secret")
        );
        assert_eq!(
            entries.0.get("profile-2").map(String::as_str),
            Some("other")
        );

        let refused = Vault::unlock(&dir.vault(), "master-b").expect_err("B is refused");
        assert_eq!(refused, VaultError::WrongMasterPassword);
        assert_eq!(refused.to_string(), "wrong master password");
        assert_eq!(fs::read(dir.vault()).expect("file"), before);
    }

    // A reused nonce under one key breaks XChaCha20-Poly1305; a password stored beside the seal
    // instead of in it is readable by anyone with the file.
    #[test]
    fn every_write_seals_under_a_fresh_nonce_and_no_password_is_in_the_file() {
        let dir = TempDir::new("nonce");
        let vault = Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        vault.store(&[("profile-1", "secret")]).expect("store");
        let first = fs::read(dir.vault()).expect("first");
        vault
            .store(&[("profile-1", "secret")])
            .expect("store again");
        let second = fs::read(dir.vault()).expect("second");

        assert_eq!(first[..HEADER_LEN], second[..HEADER_LEN]);
        assert_ne!(first[HEADER_LEN..], second[HEADER_LEN..]);
        for bytes in [&first, &second] {
            let found = bytes.windows(b"secret".len()).any(|w| w == b"secret");
            assert!(!found, "the password is in the file in plain text");
            let master = bytes.windows(b"master-a".len()).any(|w| w == b"master-a");
            assert!(!master, "the master password is in the file");
        }
    }

    // A write straight into the vault file that fails halfway leaves a torn file and every password
    // lost; the temp file must never replace the vault until it is complete.
    #[cfg(unix)]
    #[test]
    fn a_write_that_cannot_finish_leaves_the_previous_vault_readable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new("torn");
        let vault = Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        vault.store(&[("profile-1", "secret")]).expect("store");

        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o500)).expect("read-only dir");
        let failed = vault.store(&[("profile-1", "changed")]);
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).expect("writable dir");

        assert!(matches!(failed, Err(VaultError::Io(_))));
        let opened = Vault::unlock(&dir.vault(), "master-a").expect("still opens");
        assert_eq!(
            opened.password("profile-1").expect("read").as_deref(),
            Some("secret")
        );
        let names: Vec<_> = fs::read_dir(&dir.0)
            .expect("dir")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from(VAULT_FILE)]);
    }

    // A vault readable by other users of the machine leaks its salt and seal for offline guessing.
    #[cfg(unix)]
    #[test]
    fn the_vault_file_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new("mode");
        Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        let mode = fs::metadata(dir.vault())
            .expect("meta")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    // A new master password that only replaces the key in memory, or keeps the old salt, leaves the
    // file opening with the old password.
    #[test]
    fn a_changed_master_password_opens_the_same_passwords_and_the_old_one_no_longer_does() {
        let dir = TempDir::new("change");
        let mut vault = Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        vault.store(&[("profile-1", "secret")]).expect("store");
        let old_salt = fs::read(dir.vault()).expect("file")[16..HEADER_LEN].to_vec();

        vault.change_master("master-b").expect("change");

        let file = fs::read(dir.vault()).expect("file");
        assert_ne!(file[16..HEADER_LEN], old_salt[..]);
        assert_eq!(
            Vault::unlock(&dir.vault(), "master-a").expect_err("old refused"),
            VaultError::WrongMasterPassword
        );
        let opened = Vault::unlock(&dir.vault(), "master-b").expect("new opens");
        assert_eq!(
            opened.password("profile-1").expect("read").as_deref(),
            Some("secret")
        );
    }

    // A tampered header asking for terabytes of memory would hang or kill the app on unlock.
    #[test]
    fn a_file_asking_for_an_unbounded_cost_is_not_a_vault() {
        let dir = TempDir::new("cost");
        Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        let good = fs::read(dir.vault()).expect("file");
        // memory, passes, lanes: too much memory, and passes or lanes of 0 or above the bound
        for (at, value) in [(4, u32::MAX), (8, 0), (8, 17), (12, 0), (12, 17)] {
            let mut file = good.clone();
            file[at..at + 4].copy_from_slice(&value.to_le_bytes());
            fs::write(dir.vault(), &file).expect("tamper");

            assert_eq!(
                Vault::unlock(&dir.vault(), "master-a").expect_err("refused"),
                VaultError::NotAVault,
                "byte {at} = {value}"
            );
        }
    }

    // A `{:?}` in a log or panic message must not print the key or a stored password.
    #[test]
    fn the_debug_of_a_vault_and_its_entries_shows_no_secret() {
        let dir = TempDir::new("debug");
        let vault = Vault::create(&dir.vault(), "master-a", CHEAP).expect("create");
        vault.store(&[("profile-1", "secret")]).expect("store");
        let key_bytes = format!("{:?}", &vault.key.0[..4]);

        let shown = format!("{vault:?} {:?}", vault.entries().expect("entries"));

        assert!(shown.contains("profile-1"), "{shown}");
        assert!(!shown.contains("secret"), "{shown}");
        assert!(!shown.contains("master-a"), "{shown}");
        assert!(
            !shown.contains(&key_bytes[1..key_bytes.len() - 1]),
            "{shown}"
        );
    }
}
