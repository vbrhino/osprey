//! The vocabulary every engine shares: what a worker sends the UI, one child of a tree node, and a refused script.

use std::time::Duration;

use crate::conn::config::DbKey;
use crate::db::catalog::{CatalogObject, DbObject, Node, SchemaObject, SearchHit, TableDetails};
use crate::engine::health::Health;
use crate::kv::protocol::{KeyCursor, KeyHeader, StreamConsumer};
use crate::model::result::{ColumnMeta, ResultSet};
use crate::pulsar::messages::Message;
use crate::pulsar::schema::TopicSchema;
use crate::pulsar::tree::{TopicAnswer, TopicNode, TopicStats};
use crate::sql::script_as::ScriptSubject;
use crate::sql::slow::TableFacts;

/// Something that happened on the DB thread.
#[derive(Debug)]
pub enum Event {
    /// Connected to a server.
    Connected {
        /// Server version line.
        server: String,
    },
    /// Connecting failed.
    ConnectFailed {
        /// Message to show the user.
        message: String,
    },
    /// The connection was closed.
    Disconnected,
    /// The server and database queries now run in.
    ContextChanged(DbKey),
    /// A result set is starting; its columns are known before its first row.
    ResultStarted {
        /// Query this set belongs to.
        query_id: u64,
        /// Index of this set within the query, counting from 0.
        set_index: usize,
        /// Columns of the set.
        columns: Vec<ColumnMeta>,
    },
    /// A chunk of rows of one result set.
    Rows {
        /// Query these rows belong to.
        query_id: u64,
        /// Index of the result set they belong to.
        set_index: usize,
        /// The chunk.
        rows: ResultSet,
    },
    /// Every batch of the query ran.
    QueryDone {
        /// Query that finished.
        query_id: u64,
        /// Time it took.
        elapsed: Duration,
        /// Rows of all its result sets.
        total_rows: u64,
    },
    /// One page of a key's value has been shipped: what the tab pages on from here.
    KeyPage {
        /// Query the page belongs to.
        query_id: u64,
        /// Entries of the key this page holds; for a string, the bytes of its value on screen.
        entries: u64,
        /// Entries the key holds, from its count command; None when the server would not say.
        total: Option<u64>,
        /// Where the next page starts; None when the value is read to its end.
        next: Option<KeyCursor>,
    },
    /// What the server says about a key, read with the page that opened it: the row above its value.
    KeyHeader {
        /// Query the header belongs to.
        query_id: u64,
        /// The figures that row shows.
        header: KeyHeader,
    },
    /// The consumers of one group of a stream key.
    KeyConsumers {
        /// Request this answers.
        request_id: u64,
        /// The group these consumers read.
        group: String,
        /// Its consumers, in the order the server listed them.
        consumers: Vec<StreamConsumer>,
    },
    /// Asking for the consumers of one group of a stream key failed.
    KeyConsumersFailed {
        /// Request this answers.
        request_id: u64,
        /// The group whose consumers could not be read.
        group: String,
        /// Message to show the user.
        message: String,
    },
    /// The query reached its row allowance and stops reading until the allowance grows or it is cancelled.
    Paused {
        /// Query that paused.
        query_id: u64,
        /// Rows of all its result sets so far.
        rows: u64,
    },
    /// A message the server sent besides rows: PRINT, RAISERROR below severity 11, statistics lines.
    Info {
        /// Query the message belongs to.
        query_id: u64,
        /// The message text.
        message: String,
    },
    /// A statement of the query finished and reported how many rows it touched.
    StatementDone {
        /// Query the statement belongs to.
        query_id: u64,
        /// Rows the statement touched.
        rows: u64,
    },
    /// The server reported an error in a batch; the first one also fails the query.
    BatchError {
        /// Query the error belongs to.
        query_id: u64,
        /// The error as the user reads it.
        message: String,
    },
    /// The query failed.
    QueryFailed {
        /// Query that failed.
        query_id: u64,
        /// Message to show the user.
        message: String,
    },
    /// The children of one catalog node.
    Explored {
        /// Request this answers.
        request_id: u64,
        /// The node these are the children of.
        node: Node,
        /// Its children, in the order the server listed them.
        items: Vec<Item>,
    },
    /// Listing the children of one catalog node failed.
    ExploreFailed {
        /// Request this answers.
        request_id: u64,
        /// The node whose children could not be listed.
        node: Node,
        /// Message to show the user.
        message: String,
    },
    /// Every object of one database, with its schema, kind and row count: the answer to a
    /// [`Node::Contents`].
    Contents {
        /// Request this answers.
        request_id: u64,
        /// The database these objects live in.
        database: String,
        /// Its objects, in the order the server listed them.
        objects: Vec<DbObject>,
    },
    /// The health of the server.
    Health(Health),
    /// Reading the server health failed.
    HealthFailed(String),
    /// Switching database failed.
    UseFailed {
        /// The database that was asked for.
        database: String,
        /// Message to show the user.
        message: String,
    },
    /// The execution plans of a query.
    Plan {
        /// Query these plans belong to.
        query_id: u64,
        /// One showplan XML per statement of the query.
        xml: Vec<String>,
    },
    /// The info messages a query received, such as `PRINT` output and `STATISTICS` lines.
    Messages {
        /// Query these messages belong to.
        query_id: u64,
        /// One entry per message, in the order the server sent them.
        lines: Vec<String>,
    },
    /// The source of one object.
    Definition {
        /// Request this answers.
        request_id: u64,
        /// Its source text.
        text: String,
    },
    /// Asking for the source of one object failed.
    DefinitionFailed {
        /// Request this answers.
        request_id: u64,
        /// Message to show the user.
        message: String,
    },
    /// The details of one table.
    TableDetails {
        /// Request this answers.
        request_id: u64,
        /// What the server knows of the table.
        details: Box<TableDetails>,
    },
    /// Asking for the details of one table failed.
    TableDetailsFailed {
        /// Request this answers.
        request_id: u64,
        /// Message to show the user.
        message: String,
    },
    /// What one table holds and how it is indexed: the answer to the guard's facts request.
    SlowFacts {
        /// Request this answers.
        request_id: u64,
        /// Its rows and its index-leading columns.
        facts: Box<TableFacts>,
    },
    /// Asking what one table holds and how it is indexed failed: the slow query guard asks nothing
    /// of that table, and says nothing of it either — a table the user is browsing is not an error.
    SlowFactsFailed {
        /// Request this answers.
        request_id: u64,
    },
    /// What a script of one object is generated from.
    ScriptSubject {
        /// Request this answers.
        request_id: u64,
        /// The columns and keys of the object, or its parameters.
        subject: Box<ScriptSubject>,
    },
    /// Asking for what a script is generated from failed.
    ScriptSubjectFailed {
        /// Request this answers.
        request_id: u64,
        /// Message to show the user.
        message: String,
    },
    /// Every object of one database, for schema compare.
    Schema {
        /// Request this answers.
        request_id: u64,
        /// The objects, ordered by schema and name.
        objects: Vec<SchemaObject>,
    },
    /// Reading the objects of one database for schema compare failed.
    SchemaFailed {
        /// Request this answers.
        request_id: u64,
        /// Message to show the user.
        message: String,
    },
    /// Where a term occurs in one database.
    SearchHits {
        /// Request this answers.
        request_id: u64,
        /// The database that was searched.
        database: String,
        /// The places the term was found, by schema and object.
        hits: Vec<SearchHit>,
    },
    /// Searching one database failed.
    SearchFailed {
        /// Request this answers.
        request_id: u64,
        /// The database that could not be searched.
        database: String,
        /// Message to show the user.
        message: String,
    },
    /// Every object of a database with its columns.
    Catalog {
        /// The database these objects belong to.
        database: String,
        /// Its objects, in the order the server listed them.
        objects: Vec<CatalogObject>,
    },
    /// The keys under one prefix of a key-value store.
    KeysScanned {
        /// Request this answers.
        request_id: u64,
        /// The prefix these keys share.
        prefix: String,
        /// The keys, sorted by name; `detail` is the type of the key.
        keys: Vec<Item>,
        /// Whether the scan walked the whole keyspace to get here.
        complete: bool,
    },
    /// Listing the keys under one prefix failed.
    ScanFailed {
        /// Request this answers.
        request_id: u64,
        /// The prefix that could not be listed.
        prefix: String,
        /// Message to show the user.
        message: String,
    },
    /// The indices and aliases of a search cluster, or the fields of one of them.
    EsListed {
        /// Request this answers.
        request_id: u64,
        /// `None` for the indices and aliases, the index or alias for its fields.
        index: Option<String>,
        /// Indices and aliases with what they are, or fields by dotted path with their mapping type.
        items: Vec<Item>,
    },
    /// Listing the indices of a search cluster, or the fields of one of them, failed.
    EsListFailed {
        /// Request this answers.
        request_id: u64,
        /// `None` for the indices and aliases, the index or alias for its fields.
        index: Option<String>,
        /// Message to show the user.
        message: String,
    },
    /// The children of one node of the topic tree.
    PulsarListed {
        /// Request this answers.
        request_id: u64,
        /// The node these are the children of.
        node: TopicNode,
        /// Its children, or what one topic's metadata and stats say of it.
        answer: TopicAnswer,
    },
    /// Listing the children of one topic-tree node failed.
    PulsarListFailed {
        /// Request this answers.
        request_id: u64,
        /// The node whose children could not be listed.
        node: TopicNode,
        /// Message to show the user.
        message: String,
    },
    /// What a broker says of one topic, read for its page.
    PulsarStats {
        /// Query this read belongs to.
        query_id: u64,
        /// The figures the page shows.
        stats: TopicStats,
    },
    /// One message of a topic walk, streamed back as the walk reads it.
    PulsarMessage {
        /// The read this message belongs to.
        query_id: u64,
        /// The message the page lists.
        message: Message,
    },
    /// What a broker says of one topic's schema: None when it holds none for the topic.
    PulsarSchema {
        /// The topic the schema was read for.
        topic: String,
        /// The schema the broker answered, or nothing when it holds none.
        schema: Option<TopicSchema>,
    },
    /// Reading one topic's schema failed.
    PulsarSchemaFailed {
        /// The topic whose schema could not be read.
        topic: String,
        /// Message to show the user.
        message: String,
    },
}

/// One child of a node: its name and what the server says about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Name of the database, schema, object or column.
    pub name: String,
    /// Column type or database state; empty where there is nothing to show.
    pub detail: String,
}

/// A script the read-only gate will not send.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("read-only connection: {0}")]
pub struct Refused(pub String);
