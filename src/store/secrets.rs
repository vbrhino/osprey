//! Passwords in the OS keychain: service `osprey`, account `profile-<id>`.

use keyring::Entry;

/// The credential store service all profile passwords share.
const SERVICE: &str = "osprey";

/// The service of the product's former name; entries are read from it once and moved to [`SERVICE`].
const LEGACY_SERVICE: &str = "mssql-ui";

/// What went wrong in the OS keychain.
#[derive(Debug, thiserror::Error)]
#[error("keychain: {0}")]
pub struct SecretError(pub String);

/// The credential store as the functions below use it; the OS keychain in the app.
trait Vault {
    /// The password stored under `service` and `account`.
    fn get(&self, service: &str, account: &str) -> keyring::Result<String>;
    /// Stores `password` under `service` and `account`.
    fn set(&self, service: &str, account: &str, password: &str) -> keyring::Result<()>;
    /// Removes the entry under `service` and `account`.
    fn delete(&self, service: &str, account: &str) -> keyring::Result<()>;
}

/// The OS keychain.
struct Keychain;

impl Vault for Keychain {
    fn get(&self, service: &str, account: &str) -> keyring::Result<String> {
        Entry::new(service, account)?.get_password()
    }

    fn set(&self, service: &str, account: &str, password: &str) -> keyring::Result<()> {
        Entry::new(service, account)?.set_password(password)
    }

    fn delete(&self, service: &str, account: &str) -> keyring::Result<()> {
        Entry::new(service, account)?.delete_credential()
    }
}

/// The keychain account of a profile's password.
fn account(profile_id: i64) -> String {
    format!("profile-{profile_id}")
}

/// A keychain failure, as the platform described it.
fn keychain_error(error: keyring::Error) -> SecretError {
    SecretError(error.to_string())
}

/// The password a keychain read returned; a missing entry is None, any other failure is an error.
fn found(read: keyring::Result<String>) -> Result<Option<String>, SecretError> {
    match read {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(keychain_error(error)),
    }
}

/// The result of a keychain delete; an entry that is already gone is no error.
fn gone(deleted: keyring::Result<()>) -> Result<(), SecretError> {
    match deleted {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(keychain_error(error)),
    }
}

/// The keychain account of profile `profile_id`, also its key in the Osprey vault.
pub(crate) fn profile_account(profile_id: i64) -> String {
    account(profile_id)
}

/// Ok when this system has an OS keychain the app can use; why not otherwise.
pub(crate) fn os_status() -> Result<(), SecretError> {
    Entry::store_status()
        .as_ref()
        .map(|_| ())
        .map_err(|error| SecretError(error.to_string()))
}

/// Stores `password` as the password of profile `profile_id`.
pub fn set_password(profile_id: i64, password: &str) -> Result<(), SecretError> {
    Keychain
        .set(SERVICE, &account(profile_id), password)
        .map_err(keychain_error)
}

/// The password of profile `profile_id`; None when it has no entry.
pub fn password(profile_id: i64) -> Result<Option<String>, SecretError> {
    read(&Keychain, &account(profile_id))
}

/// Removes the password of profile `profile_id`; an entry that is already gone is no error.
pub fn delete_password(profile_id: i64) -> Result<(), SecretError> {
    remove(&Keychain, &account(profile_id))
}

/// The password under `account`; one only the legacy service holds is moved to [`SERVICE`] first.
fn read(vault: &impl Vault, account: &str) -> Result<Option<String>, SecretError> {
    if let Some(password) = found(vault.get(SERVICE, account))? {
        return Ok(Some(password));
    }
    let Some(password) = found(vault.get(LEGACY_SERVICE, account))? else {
        return Ok(None);
    };
    vault
        .set(SERVICE, account, &password)
        .map_err(keychain_error)?;
    if let Err(error) = gone(vault.delete(LEGACY_SERVICE, account)) {
        eprintln!("legacy keychain entry {account} not removed: {error}");
    }
    Ok(Some(password))
}

/// Removes `account` under both services; the first failure is the one reported.
fn remove(vault: &impl Vault, account: &str) -> Result<(), SecretError> {
    let current = gone(vault.delete(SERVICE, account));
    let legacy = gone(vault.delete(LEGACY_SERVICE, account));
    current.and(legacy)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::io;

    use super::*;

    /// An in-memory keychain keyed by (service, account).
    #[derive(Default)]
    struct MemoryVault(RefCell<HashMap<(String, String), String>>);

    impl MemoryVault {
        fn key(service: &str, account: &str) -> (String, String) {
            (service.to_owned(), account.to_owned())
        }
    }

    impl Vault for MemoryVault {
        fn get(&self, service: &str, account: &str) -> keyring::Result<String> {
            let entries = self.0.borrow();
            entries
                .get(&Self::key(service, account))
                .cloned()
                .ok_or(keyring::Error::NoEntry)
        }

        fn set(&self, service: &str, account: &str, password: &str) -> keyring::Result<()> {
            self.0
                .borrow_mut()
                .insert(Self::key(service, account), password.to_owned());
            Ok(())
        }

        fn delete(&self, service: &str, account: &str) -> keyring::Result<()> {
            let removed = self.0.borrow_mut().remove(&Self::key(service, account));
            removed.map(|_| ()).ok_or(keyring::Error::NoEntry)
        }
    }

    // A password saved before the rename must still open the profile, and must not linger under the
    // old service where a second install of the old build would keep reading it.
    #[test]
    fn a_password_only_the_legacy_service_holds_moves_to_the_current_service_on_read() {
        let vault = MemoryVault::default();
        vault
            .set(LEGACY_SERVICE, "profile-7", "secret")
            .expect("seed");

        assert_eq!(LEGACY_SERVICE, "mssql-ui"); // the name old builds stored under
        let read_back = read(&vault, "profile-7").expect("read");

        assert_eq!(read_back.as_deref(), Some("secret"));
        assert_eq!(
            vault.get(SERVICE, "profile-7").as_deref().ok(),
            Some("secret")
        );
        assert!(matches!(
            vault.get(LEGACY_SERVICE, "profile-7"),
            Err(keyring::Error::NoEntry)
        ));
    }

    // Preferring the legacy entry, or overwriting the current one with it, would resurrect an old password.
    #[test]
    fn a_current_password_wins_over_a_legacy_one_and_leaves_it_alone() {
        let vault = MemoryVault::default();
        vault.set(SERVICE, "profile-7", "new").expect("seed");
        vault
            .set(LEGACY_SERVICE, "profile-7", "old")
            .expect("seed legacy");

        assert_eq!(
            read(&vault, "profile-7").expect("read").as_deref(),
            Some("new")
        );
        assert_eq!(
            vault.get(LEGACY_SERVICE, "profile-7").as_deref().ok(),
            Some("old")
        );
    }

    // Deleting the legacy entry after a failed write would lose the only copy of the password.
    #[test]
    fn a_failed_write_to_the_current_service_keeps_the_legacy_entry() {
        struct WriteDenied(MemoryVault);
        impl Vault for WriteDenied {
            fn get(&self, service: &str, account: &str) -> keyring::Result<String> {
                self.0.get(service, account)
            }
            fn set(&self, _: &str, _: &str, _: &str) -> keyring::Result<()> {
                Err(keyring::Error::NoStorageAccess(Box::new(io::Error::other(
                    "locked",
                ))))
            }
            fn delete(&self, service: &str, account: &str) -> keyring::Result<()> {
                self.0.delete(service, account)
            }
        }
        let vault = WriteDenied(MemoryVault::default());
        vault
            .0
            .set(LEGACY_SERVICE, "profile-7", "old")
            .expect("seed");

        assert!(read(&vault, "profile-7").is_err());
        assert_eq!(
            vault.0.get(LEGACY_SERVICE, "profile-7").as_deref().ok(),
            Some("old")
        );
    }

    // Deleting a profile whose password still sits under the old service must not leave it behind.
    #[test]
    fn a_delete_removes_the_password_under_both_services() {
        let vault = MemoryVault::default();
        vault.set(SERVICE, "profile-7", "secret").expect("seed");
        vault
            .set(LEGACY_SERVICE, "profile-7", "old")
            .expect("seed legacy");

        remove(&vault, "profile-7").expect("remove");

        assert_eq!(read(&vault, "profile-7").expect("read"), None);
        assert!(vault.0.borrow().is_empty());
    }

    /// A keychain that refuses deletes under one service.
    struct DeleteDenied {
        vault: MemoryVault,
        service: &'static str,
    }

    impl Vault for DeleteDenied {
        fn get(&self, service: &str, account: &str) -> keyring::Result<String> {
            self.vault.get(service, account)
        }
        fn set(&self, service: &str, account: &str, password: &str) -> keyring::Result<()> {
            self.vault.set(service, account, password)
        }
        fn delete(&self, service: &str, account: &str) -> keyring::Result<()> {
            if service == self.service {
                return Err(keyring::Error::NoStorageAccess(Box::new(io::Error::other(
                    "locked",
                ))));
            }
            self.vault.delete(service, account)
        }
    }

    // Stopping at the first failed delete would leave a deleted profile's password under the old service.
    #[test]
    fn a_failed_current_delete_still_removes_the_legacy_entry_and_reports_the_failure() {
        let vault = DeleteDenied {
            vault: MemoryVault::default(),
            service: SERVICE,
        };
        vault.set(SERVICE, "profile-7", "secret").expect("seed");
        vault
            .set(LEGACY_SERVICE, "profile-7", "old")
            .expect("seed legacy");

        assert!(remove(&vault, "profile-7").is_err());
        assert!(matches!(
            vault.get(LEGACY_SERVICE, "profile-7"),
            Err(keyring::Error::NoEntry)
        ));
    }

    // Failing the read because the old copy could not be cleaned up would lock the user out of a
    // password that is already safe under the current service.
    #[test]
    fn a_failed_legacy_delete_after_the_move_still_returns_the_password() {
        let vault = DeleteDenied {
            vault: MemoryVault::default(),
            service: LEGACY_SERVICE,
        };
        vault
            .set(LEGACY_SERVICE, "profile-7", "secret")
            .expect("seed");

        assert_eq!(
            read(&vault, "profile-7").expect("read").as_deref(),
            Some("secret")
        );
        assert_eq!(
            vault.get(SERVICE, "profile-7").as_deref().ok(),
            Some("secret")
        );
    }

    // A read of a locked or denied keychain that reads as "no password saved" makes the app ask the
    // user for a password they already have; a failed delete that reads as success leaves the
    // password behind after the user removed the profile.
    #[test]
    fn a_keychain_failure_that_is_not_a_missing_entry_keeps_its_text() {
        let read =
            keyring::Error::NoStorageAccess(Box::new(io::Error::other("keychain is locked")));
        let text = read.to_string();
        let error = found(Err(read)).expect_err("a locked keychain is an error");
        assert_eq!(error.to_string(), format!("keychain: {text}"));

        let deleted =
            keyring::Error::Invalid("service".to_string(), "contains no account".to_string());
        let text = deleted.to_string();
        let error = gone(Err(deleted)).expect_err("a refused delete is an error");
        assert_eq!(error.to_string(), format!("keychain: {text}"));
    }

    // A profile without a password is the normal state of a freshly saved profile: it must open as
    // "no password", and deleting it twice must not fail the delete action.
    #[test]
    fn a_missing_entry_reads_as_no_password_and_deletes_as_ok() {
        assert_eq!(
            found(Err(keyring::Error::NoEntry)).expect("missing entry"),
            None,
            "a missing entry is not an error"
        );
        assert!(gone(Err(keyring::Error::NoEntry)).is_ok());
    }

    // A set that silently no-ops, a delete that leaves the item behind, or an entry written under a
    // different service or account stays invisible to a test that only reads back through `entry()`.
    #[test]
    #[ignore = "writes to the keychain of this machine"]
    fn a_password_round_trips_through_the_service_and_account_the_app_reads() {
        let profile_id = -1; // never a profile rowid

        set_password(profile_id, "secret").expect("set");
        assert_eq!(
            password(profile_id).expect("get").as_deref(),
            Some("secret")
        );
        // literals: the names the app must still find the password under after an upgrade
        let raw = keyring::Entry::new("osprey", "profile--1").expect("raw entry");
        assert_eq!(raw.get_password().expect("raw get"), "secret");

        delete_password(profile_id).expect("delete");
        assert_eq!(password(profile_id).expect("get after delete"), None);
        delete_password(profile_id).expect("delete of a missing entry");
    }
}
