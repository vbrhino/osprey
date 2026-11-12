//! The everywhere search: one `Search` per database, sent in turn, so results stream in database by
//! database and a cancel leaves the rest unasked.

use std::collections::VecDeque;

use super::App;
use crate::db::catalog::SearchHit;
use crate::db::protocol::Command;

/// What the palette says when "All databases" is ticked before the tree listed the databases.
const NOT_LISTED: &str = "databases not listed yet: searching the current database only";

/// A running everywhere search.
pub(super) struct Run {
    /// Identifies the search; the answer of a cancelled one carries an older id.
    request_id: u64,
    /// The connection searched.
    profile_id: i64,
    /// The text looked for.
    term: String,
    /// The databases not asked yet.
    pending: VecDeque<String>,
}

impl App {
    /// Starts searching `term` in the current database, or in every database the tree lists, and
    /// asks for the first now; the others follow as each answers.
    pub(super) fn start_everywhere(&mut self, term: &str, all_databases: bool) {
        let Some(profile_id) = self.sync_active_tab() else {
            return;
        };
        let mut pending: VecDeque<String> = match self.link_mut(profile_id) {
            Some(link) if all_databases => link
                .tree
                .explorer_mut()
                .map_or_else(VecDeque::new, |explorer| explorer.databases().into()),
            _ => VecDeque::new(),
        };
        let listed = !pending.is_empty();
        if !listed {
            pending.extend(self.current_database());
        }
        let Some(first) = pending.pop_front() else {
            return;
        };
        self.search_id += 1;
        self.search_profile = Some(profile_id);
        self.palette.search_started(first.clone());
        if all_databases && !listed {
            self.palette.search_answered(
                Vec::new(),
                Some(NOT_LISTED.to_owned()),
                Some(first.clone()),
            );
        }
        self.everywhere = Some(Run {
            request_id: self.search_id,
            profile_id,
            term: term.to_owned(),
            pending,
        });
        self.ask_search(profile_id, self.search_id, first, term.to_owned());
    }

    /// Stops the running search: the databases it has not asked yet are never asked, and the answer
    /// still on its way is dropped.
    pub(super) fn cancel_everywhere(&mut self) {
        self.everywhere = None;
        self.palette.search_stopped();
    }

    /// Files the answer of `database` and asks the next database, if the search it belongs to
    /// still runs.
    pub(super) fn search_answered(
        &mut self,
        profile_id: i64,
        request_id: u64,
        database: String,
        answer: Result<Vec<SearchHit>, String>,
    ) {
        let Some(run) = self.everywhere.as_mut() else {
            return;
        };
        if run.request_id != request_id || run.profile_id != profile_id {
            return;
        }
        let next = run.pending.pop_front();
        let term = run.term.clone();
        let (hits, failure) = match answer {
            Ok(hits) => (hits, None),
            Err(message) => (Vec::new(), Some(format!("{database}: {message}"))),
        };
        self.palette.search_answered(hits, failure, next.clone());
        match next {
            Some(database) => self.ask_search(profile_id, request_id, database, term),
            None => self.everywhere = None,
        }
    }

    /// Sends the search of one database to the DB thread of `profile_id`.
    fn ask_search(&mut self, profile_id: i64, request_id: u64, database: String, term: String) {
        self.send_to(
            profile_id,
            Command::Search {
                request_id,
                database,
                term,
            },
        );
    }
}
