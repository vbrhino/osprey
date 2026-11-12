//! The configured AI providers.

use std::io;

use rusqlite::{Row, Transaction, params};

use crate::store::db::{Store, StoreError};

/// A configured AI provider: the command the AI panel runs and the arguments it gets.
#[derive(Clone, Debug, PartialEq)]
pub struct AiProvider {
    /// Row id in the store; None for a provider that was never saved.
    pub id: Option<i64>,
    /// Name of the provider as the settings list shows it.
    pub name: String,
    /// The command the AI panel starts.
    pub program: String,
    /// Arguments for the command; the prompt goes to its stdin.
    pub args: Vec<String>,
    /// Whether the command runs on this machine, so the prompt never leaves it.
    pub local: bool,
    /// Whether the prompt names the server the session is on.
    pub share_server: bool,
    /// Whether the prompt carries the text of the last error.
    pub share_error: bool,
    /// Whether the AI panel starts with this provider.
    pub is_default: bool,
}

impl Store {
    /// The configured AI providers, by name.
    pub fn ai_providers(&self) -> Result<Vec<AiProvider>, StoreError> {
        let mut statement = self.conn().prepare(
            "SELECT id, name, program, args, local, is_default, share_server, share_error \
             FROM ai_providers ORDER BY name",
        )?;
        let stored = statement
            .query_map([], row_as_stored)?
            .collect::<Result<Vec<StoredProvider>, rusqlite::Error>>()?;
        stored.iter().map(StoredProvider::provider).collect()
    }

    /// Saves `provider` and returns its row id: a known id is replaced, a missing or unknown id
    /// gets a new row. Saving one as the default clears it on every other provider, in the same
    /// transaction as the save itself.
    pub fn save_ai_provider(&self, provider: &AiProvider) -> Result<i64, StoreError> {
        let args = serde_json::to_string(&provider.args)
            .map_err(|error| StoreError::Io(io::Error::other(error)))?;
        let transaction = self.conn().unchecked_transaction()?;
        let id = match provider.id {
            Some(id) => {
                let updated = transaction.execute(
                    "UPDATE ai_providers \
                     SET name = ?, program = ?, args = ?, local = ?, is_default = ?, \
                     share_server = ?, share_error = ? \
                     WHERE id = ?",
                    params![
                        provider.name,
                        provider.program,
                        args,
                        provider.local,
                        provider.is_default,
                        provider.share_server,
                        provider.share_error,
                        id
                    ],
                )?;
                if updated > 0 {
                    id
                } else {
                    insert_new(&transaction, provider, &args)?
                }
            }
            None => insert_new(&transaction, provider, &args)?,
        };
        if provider.is_default {
            transaction.execute(
                "UPDATE ai_providers SET is_default = 0 WHERE id != ? AND is_default != 0",
                [id],
            )?;
        }
        transaction.commit()?;
        Ok(id)
    }

    /// Removes the provider with this id; an id the store does not have removes nothing.
    pub fn delete_ai_provider(&self, id: i64) -> Result<(), StoreError> {
        self.conn()
            .execute("DELETE FROM ai_providers WHERE id = ?", [id])?;
        Ok(())
    }
}

/// An `ai_providers` row as it is stored, its args still the JSON text.
struct StoredProvider {
    id: i64,
    name: String,
    program: String,
    args: String,
    local: bool,
    is_default: bool,
    share_server: bool,
    share_error: bool,
}

/// One provider row, however it was selected.
fn row_as_stored(row: &Row<'_>) -> rusqlite::Result<StoredProvider> {
    Ok(StoredProvider {
        id: row.get(0)?,
        name: row.get(1)?,
        program: row.get(2)?,
        args: row.get(3)?,
        local: row.get(4)?,
        is_default: row.get(5)?,
        share_server: row.get(6)?,
        share_error: row.get(7)?,
    })
}

impl StoredProvider {
    /// The provider this row describes; an `args` column that is not a JSON array of strings is
    /// reported as an error naming that provider.
    fn provider(&self) -> Result<AiProvider, StoreError> {
        let args = serde_json::from_str::<Vec<String>>(&self.args).map_err(|error| {
            StoreError::Io(io::Error::other(format!(
                "ai_providers row {} ({}): args are no JSON array of strings: {error}",
                self.id, self.name
            )))
        })?;
        Ok(AiProvider {
            id: Some(self.id),
            name: self.name.clone(),
            program: self.program.clone(),
            args,
            local: self.local,
            share_server: self.share_server,
            share_error: self.share_error,
            is_default: self.is_default,
        })
    }
}

/// Adds `provider` as a new row in `transaction` and returns the id it got.
fn insert_new(
    transaction: &Transaction<'_>,
    provider: &AiProvider,
    args: &str,
) -> Result<i64, StoreError> {
    transaction.execute(
        "INSERT INTO ai_providers \
         (name, program, args, local, is_default, share_server, share_error) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        params![
            provider.name,
            provider.program,
            args,
            provider.local,
            provider.is_default,
            provider.share_server,
            provider.share_error
        ],
    )?;
    Ok(transaction.last_insert_rowid())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A provider with nothing but a name; tests set what their bug needs.
    fn provider(name: &str) -> AiProvider {
        AiProvider {
            id: None,
            name: name.into(),
            program: "claude".into(),
            args: Vec::new(),
            local: false,
            share_server: false,
            share_error: false,
            is_default: false,
        }
    }

    /// The ids of the providers the store holds as default, whatever the queries below read.
    fn defaults(store: &Store) -> Vec<i64> {
        let mut statement = store
            .conn()
            .prepare("SELECT id FROM ai_providers WHERE is_default != 0 ORDER BY id")
            .expect("statement");
        statement
            .query_map([], |row| row.get(0))
            .expect("rows")
            .collect::<Result<Vec<i64>, _>>()
            .expect("default providers")
    }

    /// Every stored provider as "name/program/args/local/default", straight from the table.
    fn rows(store: &Store) -> Vec<String> {
        let mut statement = store
            .conn()
            .prepare(
                "SELECT name || '/' || program || '/' || args || '/' || local || '/' || is_default \
                 FROM ai_providers ORDER BY id",
            )
            .expect("statement");
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .expect("rows")
            .collect::<Result<Vec<String>, _>>()
            .expect("stored providers")
    }

    // A flag column read from the wrong index, or left out of the INSERT or the UPDATE, turns a
    // sharing choice into its opposite or loses it.
    #[test]
    fn the_sharing_flags_survive_an_insert_and_an_update() {
        let store = Store::open_in_memory().expect("store");
        let mut saved = AiProvider {
            share_server: true,
            share_error: false,
            ..provider("a")
        };
        saved.id = Some(store.save_ai_provider(&saved).expect("insert"));
        let flags = |store: &Store| {
            let read = store.ai_providers().expect("providers");
            (read[0].share_server, read[0].share_error)
        };
        assert_eq!(flags(&store), (true, false));

        saved.share_server = false;
        saved.share_error = true;
        store.save_ai_provider(&saved).expect("update");
        assert_eq!(flags(&store), (false, true));
    }

    // Args joined into one string, or split on spaces, turn a path with a space or an argument with
    // a quote into several arguments, or into one the command cannot read back.
    #[test]
    fn args_round_trip_as_a_json_array() {
        let store = Store::open_in_memory().expect("in memory");
        let mut wanted = provider("claude");
        wanted.args = [
            "-p",
            "--max tokens=64",
            "say \"héllo\" wörld",
            "--fire=🔥",
            "",
        ]
        .map(String::from)
        .to_vec();

        let id = store.save_ai_provider(&wanted).expect("save");

        let stored: String = store
            .conn()
            .query_row("SELECT args FROM ai_providers WHERE id = ?", [id], |row| {
                row.get(0)
            })
            .expect("stored args");
        assert!(
            stored.starts_with('[') && stored.ends_with(']'),
            "stored as a JSON array: {stored}"
        );
        let mut saved = wanted.clone();
        saved.id = Some(id);
        assert_eq!(store.ai_providers().expect("providers"), [saved]);
    }

    // Always inserting gives one provider two rows: the settings list shows it twice and deleting
    // one of them leaves the other behind.
    #[test]
    fn saving_a_provider_with_a_known_id_replaces_it() {
        let store = Store::open_in_memory().expect("in memory");
        let id = store
            .save_ai_provider(&provider("claude"))
            .expect("first save");

        let mut edited = provider("claude");
        edited.id = Some(id);
        edited.program = "qwen".into();
        edited.args = ["-p".to_owned()].to_vec();
        edited.local = true;
        let again = store.save_ai_provider(&edited).expect("second save");

        assert_eq!(again, id);
        assert_eq!(store.ai_providers().expect("providers"), [edited]);
    }

    // Two providers both flagged default: the AI panel cannot tell which one the user meant, and
    // the flag of the one saved before stays set.
    #[test]
    fn saving_a_provider_as_default_clears_it_on_the_others() {
        let store = Store::open_in_memory().expect("in memory");
        let mut first = provider("alpha");
        first.is_default = true;
        let first_id = store.save_ai_provider(&first).expect("first default");
        store
            .save_ai_provider(&provider("mike"))
            .expect("not a default");

        let mut third = provider("zulu");
        third.is_default = true;
        let third_id = store.save_ai_provider(&third).expect("second default");
        assert_eq!(defaults(&store), [third_id]);

        let mut moved = first.clone();
        moved.id = Some(first_id);
        let back = store.save_ai_provider(&moved).expect("default moved back");
        assert_eq!(back, first_id);
        assert_eq!(defaults(&store), [first_id]);
    }

    // A save that already wrote its row and then fails on the clear leaves two providers default,
    // or none when the clear ran outside the transaction of the save.
    #[test]
    fn a_save_that_fails_leaves_the_stored_providers_as_they_were() {
        let store = Store::open_in_memory().expect("in memory");
        let mut first = provider("alpha");
        first.is_default = true;
        store.save_ai_provider(&first).expect("first default");
        store
            .conn()
            .execute_batch(
                "CREATE TRIGGER refuse_clear BEFORE UPDATE ON ai_providers \
                 WHEN NEW.is_default = 0 \
                 BEGIN SELECT RAISE(ABORT, 'no clearing of defaults'); END;",
            )
            .expect("trigger");

        let mut second = provider("zulu");
        second.is_default = true;
        let error = store
            .save_ai_provider(&second)
            .expect_err("the trigger refuses the clear");

        assert!(
            error.to_string().contains("no clearing of defaults"),
            "{error}"
        );
        assert_eq!(
            rows(&store),
            ["alpha/claude/[]/0/1"],
            "neither the new provider nor the cleared default was written"
        );
    }

    // By id, by insert order, or unsorted, the settings list shows the providers in an order the
    // user cannot scan.
    #[test]
    fn ai_providers_returns_the_providers_by_name() {
        let store = Store::open_in_memory().expect("in memory");
        for name in ["zulu", "alpha", "mike"] {
            store.save_ai_provider(&provider(name)).expect("save");
        }

        assert_eq!(
            store
                .ai_providers()
                .expect("providers")
                .iter()
                .map(|saved| saved.name.as_str())
                .collect::<Vec<&str>>(),
            ["alpha", "mike", "zulu"]
        );
    }

    // Deleting by name, or without a condition at all, takes the wrong provider out of the list,
    // and a provider the user already deleted reports an error back.
    #[test]
    fn delete_ai_provider_removes_only_its_own_row() {
        let store = Store::open_in_memory().expect("in memory");
        let kept = store.save_ai_provider(&provider("alpha")).expect("alpha");
        let removed = store
            .save_ai_provider(&provider("mike"))
            .expect("mike removed later");
        let also_kept = store.save_ai_provider(&provider("zulu")).expect("zulu");

        store.delete_ai_provider(removed).expect("delete");
        store.delete_ai_provider(removed).expect("already gone");

        assert_eq!(
            store
                .ai_providers()
                .expect("providers")
                .iter()
                .map(|saved| saved.id)
                .collect::<Vec<Option<i64>>>(),
            [Some(kept), Some(also_kept)]
        );
    }

    // A row an older build or a hand edit left behind: reading its args with unwrap panics the app
    // on startup, so the user cannot open the settings to fix it.
    #[test]
    fn a_malformed_args_value_loads_as_an_error() {
        let store = Store::open_in_memory().expect("in memory");
        store
            .save_ai_provider(&provider("alpha"))
            .expect("whole row");
        store
            .conn()
            .execute(
                "INSERT INTO ai_providers (name, program, args, local, is_default) \
                 VALUES ('broken', 'claude', '[\"-p\"', 0, 0)",
                [],
            )
            .expect("row with truncated args");

        let error = store.ai_providers().expect_err("truncated args");

        assert!(
            error.to_string().contains("row 2 (broken)"),
            "the error names the provider: {error}"
        );
        assert!(matches!(error, StoreError::Io(_)), "{error}");
    }
}
