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

/// Stores `password` as the password of profile `profile_id`.
pub fn set_password(profile_id: i64, password: &str) -> Result<(), SecretError> {
    entry(profile_id)?
        .set_password(password)
        .map_err(keychain_error)
}

/// The password of profile `profile_id`; None when it has no entry.
pub fn password(profile_id: i64) -> Result<Option<String>, SecretError> {
    match entry(profile_id)?.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(keychain_error(error)),
    }
}

/// Removes the password of profile `profile_id`; an entry that is already gone is no error.
pub fn delete_password(profile_id: i64) -> Result<(), SecretError> {
    match entry(profile_id)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(keychain_error(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A set that silently no-ops, or a delete that leaves the item behind, stays invisible to a test
    // that only ever reads the entry back once.
    #[test]
    #[ignore = "writes to the keychain of this machine"]
    fn a_password_round_trips_and_a_missing_entry_is_none() {
        let profile_id = -1; // never a profile rowid

        set_password(profile_id, "secret").expect("set");
        assert_eq!(
            password(profile_id).expect("get").as_deref(),
            Some("secret")
        );

        delete_password(profile_id).expect("delete");
        assert_eq!(password(profile_id).expect("get after delete"), None);
        delete_password(profile_id).expect("delete of a missing entry");
    }
}
