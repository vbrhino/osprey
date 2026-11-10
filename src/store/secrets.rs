//! Passwords in the OS keychain: service `mssql-ui`, account `profile-<id>`.

use keyring::Entry;

/// The credential store service all profile passwords share.
const SERVICE: &str = "mssql-ui";

/// What went wrong in the OS keychain.
#[derive(Debug, thiserror::Error)]
#[error("keychain: {0}")]
pub struct SecretError(pub String);

/// The keychain entry of a profile's password.
fn entry(profile_id: i64) -> Result<Entry, SecretError> {
    Entry::new(SERVICE, &format!("profile-{profile_id}")).map_err(keychain_error)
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

/// Stores `password` as the password of profile `profile_id`.
pub fn set_password(profile_id: i64, password: &str) -> Result<(), SecretError> {
    entry(profile_id)?
        .set_password(password)
        .map_err(keychain_error)
}

/// The password of profile `profile_id`; None when it has no entry.
pub fn password(profile_id: i64) -> Result<Option<String>, SecretError> {
    found(entry(profile_id)?.get_password())
}

/// Removes the password of profile `profile_id`; an entry that is already gone is no error.
pub fn delete_password(profile_id: i64) -> Result<(), SecretError> {
    gone(entry(profile_id)?.delete_credential())
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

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
        let raw = keyring::Entry::new("mssql-ui", "profile--1").expect("raw entry");
        assert_eq!(raw.get_password().expect("raw get"), "secret");

        delete_password(profile_id).expect("delete");
        assert_eq!(password(profile_id).expect("get after delete"), None);
        delete_password(profile_id).expect("delete of a missing entry");
    }
}
