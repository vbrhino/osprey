//! UI state of a connection and its latest query, reduced from worker events.

use std::time::Duration;

use crate::conn::config::DbKey;
use crate::db::protocol::Event;

/// What the latest query is doing.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    /// No query has been started yet.
    #[default]
    Idle,
    /// A query is running and streaming rows.
    Running {
        /// Rows received so far.
        rows: u64,
    },
    /// The query ran every batch.
    Done {
        /// Rows of all its result sets, as the worker counted them.
        rows: u64,
        /// Time it took, as the worker measured it.
        elapsed: Duration,
    },
    /// Why the query, or the connection under it, failed.
    Failed(String),
}

/// Everything the UI shows about one connection and the query it last started. It holds no rows:
/// they live in the tab that ran the query.
#[derive(Default)]
pub struct Session {
    /// Server version line, while connected.
    pub server: Option<String>,
    /// The database queries run in, while connected.
    pub context: Option<DbKey>,
    /// Id of the latest query; events of older queries are ignored.
    pub query_id: u64,
    /// State of the latest query.
    pub status: Status,
    /// Why the last connect attempt failed.
    pub connect_error: Option<String>,
}

impl Session {
    /// Starts a query: `Running` without rows, and a new id to send with `Execute`.
    pub fn start_query(&mut self) -> u64 {
        self.query_id += 1;
        self.status = Status::Running { rows: 0 };
        self.query_id
    }

    /// True while a query is in flight.
    pub fn is_running(&self) -> bool {
        matches!(self.status, Status::Running { .. })
    }

    /// Applies one worker event; events of a replaced query, or of one that already ended in
    /// `Failed`, change nothing.
    pub fn apply(&mut self, ev: Event) {
        match ev {
            Event::Connected { server } => {
                self.server = Some(server);
                self.connect_error = None;
            }
            Event::ConnectFailed { message } => self.connect_error = Some(message),
            Event::ContextChanged(key) => self.context = Some(key),
            Event::Disconnected => {
                self.server = None;
                self.context = None;
                if self.is_running() {
                    self.status = Status::Failed("disconnected".to_owned());
                }
            }
            Event::Rows { query_id, rows, .. } if self.accepts(query_id) => {
                if let Status::Running { rows: seen } = &mut self.status {
                    *seen += rows.row_count() as u64;
                }
            }
            Event::QueryDone {
                query_id,
                elapsed,
                total_rows,
            } if self.accepts(query_id) => {
                self.status = Status::Done {
                    rows: total_rows,
                    elapsed,
                };
            }
            Event::QueryFailed { query_id, message } if self.accepts(query_id) => {
                self.status = Status::Failed(message);
            }
            // The app routes these: the explorer, the database switch, the definitions, the plans,
            // the completion catalog and the key tree are not part of the session, and a result set
            // is not: the tab that ran the query is where its sets appear.
            Event::ResultStarted { .. }
            | Event::KeyPage { .. }
            | Event::KeyHeader { .. }
            | Event::KeyConsumers { .. }
            | Event::KeyConsumersFailed { .. }
            | Event::Paused { .. }
            | Event::Explored { .. }
            | Event::ExploreFailed { .. }
            | Event::Contents { .. }
            | Event::UseFailed { .. }
            | Event::Plan { .. }
            | Event::Info { .. }
            | Event::StatementDone { .. }
            | Event::BatchError { .. }
            | Event::Messages { .. }
            | Event::Definition { .. }
            | Event::DefinitionFailed { .. }
            | Event::TableDetails { .. }
            | Event::TableDetailsFailed { .. }
            | Event::SlowFacts { .. }
            | Event::SlowFactsFailed { .. }
            | Event::ScriptSubject { .. }
            | Event::ScriptSubjectFailed { .. }
            | Event::Schema { .. }
            | Event::SchemaFailed { .. }
            | Event::SearchHits { .. }
            | Event::SearchFailed { .. }
            | Event::Catalog { .. }
            | Event::KeysScanned { .. }
            | Event::ScanFailed { .. }
            | Event::EsListed { .. }
            | Event::EsListFailed { .. }
            | Event::PulsarListed { .. }
            | Event::PulsarListFailed { .. }
            | Event::PulsarStats { .. }
            | Event::PulsarMessage { .. }
            | Event::PulsarSchema { .. }
            | Event::PulsarSchemaFailed { .. }
            | Event::Health(_)
            | Event::HealthFailed(_) => {}
            // The worker keeps streaming to a query the UI replaced, and to one it gave up on —
            // it cannot know the UI stopped listening. Those events end here.
            Event::Rows { .. } | Event::QueryDone { .. } | Event::QueryFailed { .. } => {}
        }
    }

    /// Whether an event of `query_id` still counts: it belongs to the latest query and that query
    /// is still running. A query that ended in `Failed` stays failed — its rows are known to be
    /// incomplete, and a later `QueryDone` would present them as a complete result.
    fn accepts(&self, query_id: u64) -> bool {
        query_id == self.query_id && self.is_running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::catalog::{CatalogObject, Item, Node, ObjectKind};
    use crate::model::result::{ColumnMeta, ResultSet};

    fn columns(count: usize) -> Vec<ColumnMeta> {
        (0..count)
            .map(|i| ColumnMeta {
                name: format!("c{i}"),
                type_name: "int".to_owned(),
            })
            .collect()
    }

    /// A chunk of `rows` complete rows of `columns(count)` columns, every cell holding `value`.
    fn chunk(count: usize, rows: usize, value: &str) -> ResultSet {
        let mut set = ResultSet::new(columns(count));
        for _ in 0..rows * count {
            set.push_cell(|text| {
                text.push_str(value);
                true
            })
            .unwrap();
        }
        set
    }

    // a second query must not inherit the id or the row count of the one it replaces: a reused id
    // lets the old query's events back in.
    #[test]
    fn start_query_returns_a_new_id_and_starts_the_row_count_over() {
        let mut session = Session::default();
        assert_eq!(session.status, Status::Idle);

        let first = session.start_query();
        assert_eq!(first, 1);
        session.apply(Event::Rows {
            query_id: first,
            set_index: 0,
            rows: chunk(2, 3, "old"),
        });
        assert_eq!(session.status, Status::Running { rows: 3 });

        let second = session.start_query();
        assert_eq!(second, 2);
        assert_eq!(session.status, Status::Running { rows: 0 });
    }

    // the worker streams a query for as long as its batches run: without the id guard its late
    // rows, totals and failure land on top of the query the user started instead.
    #[test]
    fn events_of_an_older_query_change_nothing() {
        let mut session = Session::default();
        let stale = session.start_query();
        session.apply(Event::Rows {
            query_id: stale,
            set_index: 0,
            rows: chunk(1, 4, "stale"),
        });

        let current = session.start_query();
        for event in [
            Event::ResultStarted {
                query_id: stale,
                set_index: 3,
                columns: columns(1),
            },
            Event::Rows {
                query_id: stale,
                set_index: 0,
                rows: chunk(1, 9, "stale"),
            },
            Event::QueryDone {
                query_id: stale,
                elapsed: Duration::from_millis(5),
                total_rows: 9,
            },
            Event::QueryFailed {
                query_id: stale,
                message: "old query died".to_owned(),
            },
        ] {
            session.apply(event);
            assert_eq!(session.status, Status::Running { rows: 0 });
        }

        session.apply(Event::QueryDone {
            query_id: current,
            elapsed: Duration::from_millis(5),
            total_rows: 0,
        });
        assert_eq!(
            session.status,
            Status::Done {
                rows: 0,
                elapsed: Duration::from_millis(5)
            }
        );
    }

    // every chunk of the running query counts, whichever result set it belongs to: counting
    // chunks instead of rows, or only the rows of the first set, misreads the status line.
    #[test]
    fn rows_count_towards_the_running_query_whatever_their_set() {
        let mut session = Session::default();
        let id = session.start_query();
        for (set_index, rows) in [(0, 2), (1, 1), (0, 3)] {
            session.apply(Event::Rows {
                query_id: id,
                set_index,
                rows: chunk(2, rows, "x"),
            });
        }

        assert_eq!(session.status, Status::Running { rows: 6 });
        assert!(session.is_running());
    }

    // the status line shows the worker's totals and its clock: rebuilding Done from the rows the
    // UI happened to receive, or dropping elapsed, shows a query that never ended.
    #[test]
    fn query_done_reports_the_totals_of_the_worker() {
        let mut session = Session::default();
        let id = session.start_query();
        session.apply(Event::Rows {
            query_id: id,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        });
        session.apply(Event::QueryDone {
            query_id: id,
            elapsed: Duration::from_millis(1_234),
            total_rows: 41,
        });

        assert_eq!(
            session.status,
            Status::Done {
                rows: 41,
                elapsed: Duration::from_millis(1_234)
            }
        );
        assert!(!session.is_running());
    }

    // a query that dies halfway still streamed rows the user can read: reporting the failure as
    // Done, or losing its message, hides that the result on screen is incomplete.
    #[test]
    fn query_failed_reports_why_the_query_died() {
        let mut session = Session::default();
        let id = session.start_query();
        session.apply(Event::Rows {
            query_id: id,
            set_index: 0,
            rows: chunk(1, 7, "partial"),
        });

        session.apply(Event::QueryFailed {
            query_id: id,
            message: "Incorrect syntax near 'SELCT'.".to_owned(),
        });

        assert_eq!(
            session.status,
            Status::Failed("Incorrect syntax near 'SELCT'.".to_owned())
        );
        assert!(!session.is_running());
    }

    // a query the UI gave up on is still being streamed by the worker, which cannot know the UI
    // stopped: without a terminal Failed, its late rows keep counting and its QueryDone relabels
    // a half-read result as a complete one.
    #[test]
    fn a_failed_query_ignores_the_rest_of_its_stream() {
        let mut session = Session::default();
        let id = session.start_query();
        session.apply(Event::Rows {
            query_id: id,
            set_index: 0,
            rows: chunk(1, 2, "kept"),
        });
        session.apply(Event::QueryFailed {
            query_id: id,
            message: "server died".to_owned(),
        });

        for event in [
            Event::Rows {
                query_id: id,
                set_index: 0,
                rows: chunk(1, 3, "late"),
            },
            Event::ResultStarted {
                query_id: id,
                set_index: 1,
                columns: columns(1),
            },
            Event::QueryDone {
                query_id: id,
                elapsed: Duration::from_secs(9),
                total_rows: 5,
            },
        ] {
            session.apply(event);
        }

        assert_eq!(session.status, Status::Failed("server died".to_owned()));
    }

    // the connection banner and its error have to follow each other, and a connection lost
    // mid-query has to end the query instead of leaving it Running forever.
    #[test]
    fn connection_events_track_the_server_and_end_a_running_query() {
        let mut session = Session::default();
        session.apply(Event::ConnectFailed {
            message: "tcp connect failed".to_owned(),
        });
        assert_eq!(session.server, None);
        assert_eq!(session.connect_error.as_deref(), Some("tcp connect failed"));

        session.apply(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        });
        assert_eq!(session.server.as_deref(), Some("Microsoft SQL Server 2022"));
        assert_eq!(session.connect_error, None);

        session.start_query();
        session.apply(Event::Disconnected);
        assert_eq!(session.server, None);
        assert_eq!(session.status, Status::Failed("disconnected".to_owned()));

        session.start_query();
        session.apply(Event::QueryDone {
            query_id: session.query_id,
            elapsed: Duration::from_secs(1),
            total_rows: 3,
        });
        session.apply(Event::Disconnected);
        assert_eq!(
            session.status,
            Status::Done {
                rows: 3,
                elapsed: Duration::from_secs(1)
            }
        );
    }

    // history and favorite tables are keyed on this database: one the session never picked up, or
    // kept after the connection that owned it closed, files them under another server.
    #[test]
    fn context_follows_the_worker_until_the_connection_ends() {
        let mut session = Session::default();
        session.apply(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        });
        assert_eq!(session.context, None);

        session.apply(Event::ContextChanged(DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        }));
        assert_eq!(
            session.context,
            Some(DbKey {
                server_name: "example.test".to_owned(),
                database: "master".to_owned(),
            })
        );

        session.apply(Event::Connected {
            server: "Microsoft SQL Server 2019".to_owned(),
        });
        assert_eq!(
            session.context.as_ref().map(|key| key.database.as_str()),
            Some("master")
        );
        session.apply(Event::ContextChanged(DbKey {
            server_name: "example.test".to_owned(),
            database: "tempdb".to_owned(),
        }));
        assert_eq!(
            session.context.as_ref().map(|key| key.database.as_str()),
            Some("tempdb")
        );

        session.apply(Event::Disconnected);
        assert_eq!(session.context, None);
    }

    // the app answers the explorer, a failed `USE`, plans, definitions and the completion catalog
    // itself, and opens the result sets in the tab that ran the query: if the reducer touched the
    // session for any of them, one of those answers would rewrite the status of the query on
    // screen — a `Plan` and a `ResultStarted` carry the id of the running query.
    #[test]
    fn events_the_app_routes_leave_the_session_unchanged() {
        let mut session = Session::default();
        session.apply(Event::Connected {
            server: "Microsoft SQL Server 2022".to_owned(),
        });
        session.apply(Event::ContextChanged(DbKey {
            server_name: "example.test".to_owned(),
            database: "master".to_owned(),
        }));
        let id = session.start_query();
        session.apply(Event::Rows {
            query_id: id,
            set_index: 0,
            rows: chunk(1, 2, "x"),
        });

        let before = snapshot(&session);
        for event in [
            Event::ResultStarted {
                query_id: id,
                set_index: 0,
                columns: columns(1),
            },
            Event::Explored {
                request_id: 7,
                node: Node::Databases,
                items: vec![Item {
                    name: "master".to_owned(),
                    detail: "ONLINE".to_owned(),
                }],
            },
            Event::ExploreFailed {
                request_id: 7,
                node: Node::Databases,
                message: "catalog query failed".to_owned(),
            },
            Event::UseFailed {
                database: "ontbrekend".to_owned(),
                message: "Cannot open database".to_owned(),
            },
            Event::Plan {
                query_id: id,
                xml: vec!["<ShowPlanXML />".to_owned()],
            },
            Event::Definition {
                request_id: 8,
                text: "CREATE VIEW dbo.orders AS SELECT 1".to_owned(),
            },
            Event::DefinitionFailed {
                request_id: 8,
                message: "not implemented".to_owned(),
            },
            Event::Catalog {
                database: "master".to_owned(),
                objects: vec![CatalogObject {
                    schema: "dbo".to_owned(),
                    name: "orders".to_owned(),
                    kind: ObjectKind::Table,
                    columns: vec![Item {
                        name: "id".to_owned(),
                        detail: "int".to_owned(),
                    }],
                }],
            },
        ] {
            session.apply(event);
            assert_eq!(snapshot(&session), before);
        }
    }

    /// The fields an event the app routes could disturb.
    fn snapshot(session: &Session) -> (Option<String>, Option<DbKey>, u64, Status, Option<String>) {
        (
            session.server.clone(),
            session.context.clone(),
            session.query_id,
            session.status.clone(),
            session.connect_error.clone(),
        )
    }
}
